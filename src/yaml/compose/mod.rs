//! Turns the tree of a document into values. The first problem ends the work.
mod block;
mod block_text;
mod flow;
mod flow_text;
mod keys;
mod props;
mod tags;
mod types;

use super::fault::Fault;
use super::node::{Content, Node};
use super::parser::tree::{has, Item, Part};
use super::parser::Piece;
use super::token::{Kind, Token};
use crate::js::Json;
use flow_text::flow_text;
use props::{Place, Props};
use std::collections::HashMap;
use tags::Tags;
use types::typed;

const COMMENT_WITHOUT_SPACE: &str = "Comments must be separated from other tokens by white space characters";
const SECOND_DOCUMENT: &str = "Source contains multiple documents; please use YAML.parseAllDocuments()";

struct Composer<'t> {
    text: &'t str,
    tags: Tags<'t>,
    /// Whether no collection has started yet.
    at_root: bool,
    /// The number of the last anchor with each name.
    anchors: HashMap<&'t str, usize>,
    anchor_count: usize,
}

/// The content of the only document. `None` when there is no document.
pub fn compose<'t>(text: &'t str, pieces: &[Piece<'t>]) -> Result<Option<Node>, Fault> {
    let mut composer =
        Composer { text, tags: Tags::new(), at_root: true, anchors: HashMap::new(), anchor_count: 0 };
    let mut root = None;
    let mut has_directives = false;
    // A problem of the next document. A next document is itself a problem, and that one comes first.
    let mut pending = None;
    for piece in pieces {
        let result = match piece {
            Piece::Directive(token) => {
                has_directives = true;
                composer.tags.add(*token)
            }
            Piece::Document(start, item, end) if root.is_some() => {
                let end = composer.document(*start, item, end).map_or(start.offset, |node| node.after);
                return Err(Fault::span(start.offset, end, SECOND_DOCUMENT));
            }
            Piece::Document(start, item, end) => {
                root = Some(composer.document(*start, item, end)?);
                if has_directives && !has(&item.start, Kind::DocStart) {
                    return Err(Fault::at(start.offset, "Missing directives-end/doc-start indicator line"));
                }
                has_directives = false;
                Ok(())
            }
            Piece::DocEnd(part) => node_end(&part.end, part.token.end(), true).map(|_| ()),
            Piece::Fault(fault) => Err(fault.clone()),
        };
        if let Err(fault) = result {
            if root.is_none() || !has_directives {
                return Err(fault);
            }
            pending = pending.or(Some(fault));
        }
    }
    if root.is_none() && has_directives {
        return Err(Fault::at(text.len(), "Missing directives-end indicator line"));
    }
    pending.map_or(Ok(root), Err)
}

/// The end of the white space and the comments after a value.
fn node_end(tokens: &[Token], from: usize, needs_space: bool) -> Result<usize, Fault> {
    let mut has_space = false;
    let mut end = from;
    for token in tokens {
        match token.kind {
            Kind::Space | Kind::Newline => has_space = true,
            Kind::Comment if has_space || !needs_space => {}
            Kind::Comment => return Err(token.fault(COMMENT_WITHOUT_SPACE)),
            _ => return Err(token.fault(format!("Unexpected {} at node end", token.name()))),
        }
        end += token.source.len();
    }
    Ok(end)
}

impl<'t> Composer<'t> {
    fn document(&mut self, start: Token<'t>, item: &Item<'t>, end: &[Token<'t>]) -> Result<Node, Fault> {
        let value = item.value.as_deref();
        let next = value.map(|value| value.token).or(end.first().copied());
        let mark = Kind::DocStart;
        let place = Place { flow: None, mark, next, offset: start.offset, indent: 0, at_line_start: true };
        let props = place.read(&item.start)?;
        let is_same_line = props.mark.is_some() && !props.has_newline;
        if is_same_line && value.is_some_and(|value| value.kind().is_block()) {
            let message = "Block collection cannot start on same line with directives-end marker";
            return Err(Fault::at(props.end, message));
        }
        let node = self.value(value, &item.start, &props)?;
        node_end(end, node.after, false)?;
        Ok(node)
    }

    /// The node of a part, or an empty one after the tokens `before`.
    fn value(&mut self, part: Option<&Part<'t>>, before: &[Token], props: &Props<'t>) -> Result<Node, Fault> {
        let anchor = props.anchor.map(|anchor| {
            self.anchor_count += 1;
            self.anchors.insert(anchor.source.trim_start_matches('&'), self.anchor_count);
            self.anchor_count
        });
        let node = match part {
            Some(part) if part.kind() == Kind::Alias => self.alias(part, props)?,
            Some(part) if part.kind().is_block() || part.kind() == Kind::Flow => {
                self.collection(part, props).map_err(|fault| fault.or_at(part.token.offset))?
            }
            Some(part) => self.scalar(part, props)?,
            None => {
                let place = props.empty_place(before);
                let content = Content::Scalar(self.typed(String::new(), props.tag, true)?);
                Node::new(content, place, place, if props.has_comment { props.end } else { place })
            }
        };
        match props.anchor {
            Some(token) if token.source == "&" => Err(token.fault("Anchor cannot be an empty string")),
            _ => Ok(Node { anchor, ..node }),
        }
    }

    fn alias(&self, part: &Part<'t>, props: &Props<'t>) -> Result<Node, Fault> {
        let token = part.token;
        let name = token.source.get(1..).unwrap_or("");
        if name.is_empty() {
            return Err(Fault::at(token.offset, "Alias cannot be an empty string"));
        }
        let after = node_end(&part.end, token.end(), true)?;
        if props.anchor.is_some() || props.tag.is_some() {
            return Err(token.fault("An alias node must not specify any properties"));
        }
        let content = Content::Alias(name.into(), self.anchors.get(name).copied());
        Ok(Node::new(content, token.offset, token.end(), after))
    }

    fn scalar(&self, part: &Part<'t>, props: &Props<'t>) -> Result<Node, Fault> {
        let token = part.token;
        let (text, end, after) = match token.kind {
            Kind::BlockScalar => {
                let (text, end) = self.block_text(part)?;
                (text, end, end)
            }
            kind if kind.is_scalar() => {
                let text = flow_text(token)?;
                (text, token.end(), node_end(&part.end, token.end(), true)?)
            }
            Kind::SeqItem => return Err(token.fault("Unexpected block-seq-ind on same line with key")),
            _ => return Err(token.fault(format!("Not a YAML token: {}", token.source))),
        };
        let content = Content::Scalar(self.typed(text, props.tag, token.kind == Kind::Plain)?);
        Ok(Node::new(content, token.offset, end, after))
    }

    fn typed(&self, text: String, tag: Option<Token>, is_plain: bool) -> Result<Json, Fault> {
        Ok(typed(text, &self.tags.name(tag, &["binary", "merge", "timestamp"])?, is_plain))
    }
}
