//! Builds the tree of each document from tokens. It does not judge: a token that fits nowhere stays
//! in the tree, and the composer reports it.
mod block;
mod document;
mod flow;
pub mod tree;

use super::fault::Fault;
use super::token::{Kind, Token};
use crate::js::quote;
use tree::{Item, Part};

/// Deeper nesting is refused, because the next steps are recursive.
const MAX_DEPTH: usize = 100;

/// A part of a stream of documents.
pub enum Piece<'t> {
    Directive(Token<'t>),
    /// The start with its value, and what follows the value.
    Document(Token<'t>, Item<'t>, Vec<Token<'t>>),
    /// A `...` with the rest of its line.
    DocEnd(Part<'t>),
    Fault(Fault),
}

struct Parser<'t> {
    done: Vec<Piece<'t>>,
    /// The parts that are not complete, from the document inwards.
    stack: Vec<Part<'t>>,
    token: Token<'t>,
    indent: usize,
    /// Whether spaces and `- `, `? `, `: ` still count as indentation.
    at_new_line: bool,
    /// Whether the current line has a key of a block map.
    on_key_line: bool,
}

pub fn parse(tokens: Vec<Token<'_>>) -> Result<Vec<Piece<'_>>, Fault> {
    let token = Token { kind: Kind::DocMode, offset: 0, indent: 0, source: "" };
    let mut parser =
        Parser { done: Vec::new(), stack: Vec::new(), token, indent: 0, at_new_line: true, on_key_line: false };
    for token in tokens {
        parser.next(token);
        if parser.stack.len() > MAX_DEPTH {
            return Err(token.fault(format!("Nesting of more than {MAX_DEPTH} levels is not supported")));
        }
    }
    while parser.pop() {}
    Ok(parser.done)
}

impl<'t> Parser<'t> {
    fn next(&mut self, token: Token<'t>) {
        self.token = Token { indent: self.indent, ..token };
        if token.kind == Kind::Unknown {
            return self.attach(Part::new(self.token));
        }
        if token.kind == Kind::Plain {
            self.at_new_line = false;
        }
        while !self.take_token() {
            self.pop();
        }
        match token.kind {
            Kind::Newline => {
                self.at_new_line = true;
                self.indent = 0;
            }
            Kind::Space if self.at_new_line && token.source.starts_with(' ') => self.indent += token.source.len(),
            Kind::ExplicitKey | Kind::MapValue | Kind::SeqItem if self.at_new_line => self.indent += 1,
            Kind::Space | Kind::DocMode | Kind::FlowBreak | Kind::Plain => {}
            _ => self.at_new_line = false,
        }
    }

    /// Gives the current token to the part on top of the stack. A part that does not take it is complete.
    fn take_token(&mut self) -> bool {
        let top = self.stack.last().map(Part::kind);
        if self.token.kind == Kind::DocEnd && top != Some(Kind::DocEnd) {
            while self.pop() {}
            self.stack.push(Part::new(self.token));
            return true;
        }
        match top {
            None => self.stream(),
            Some(Kind::Document) => self.document(),
            Some(Kind::DocEnd) => self.document_end(),
            Some(Kind::BlockScalar) => self.block_scalar(),
            Some(Kind::BlockMap) => self.block_map(),
            Some(Kind::BlockSeq) => self.block_seq(),
            Some(Kind::Flow) => self.flow(),
            Some(_) if self.token.kind == Kind::MapValue => self.turn_into_map(),
            Some(_) => self.line_end(),
        }
    }

    fn pop(&mut self) -> bool {
        let Some(part) = self.stack.pop() else { return false };
        self.attach(part);
        true
    }

    /// Puts a complete part into the one that is now on top of the stack.
    fn attach(&mut self, mut part: Part<'t>) {
        let Some(top) = self.stack.last_mut() else { return self.finish(part) };
        let kind = top.kind();
        if part.kind() == Kind::BlockScalar || part.kind() == Kind::Flow && kind == Kind::Document {
            part.token.indent = top.token.indent;
        }
        part.turn_keys_into_values();
        let has_keys = matches!(kind, Kind::BlockMap | Kind::Flow);
        match kind {
            Kind::BlockScalar => top.add(part.token),
            Kind::Document => {
                top.end.append(&mut part.split_trailing_lines());
                top.items.iter_mut().for_each(|item| item.value = None);
                top.add_value(part);
            }
            _ if has_keys && top.open_item().is_none_or(|item| item.sep.is_none()) => {
                if kind == Kind::BlockMap {
                    self.on_key_line = !top.open_item().is_some_and(|item| item.has_explicit_key);
                }
                top.add_key(part);
            }
            Kind::Flow => top.add_value(part),
            Kind::BlockMap | Kind::BlockSeq => {
                let trailing = part.split_trailing_lines();
                top.add_value(part);
                if !trailing.is_empty() {
                    top.items.push(Item::starting(trailing));
                }
            }
            _ => {
                self.pop();
                self.attach(part);
            }
        }
    }

    fn finish(&mut self, mut part: Part<'t>) {
        self.done.push(match part.kind() {
            Kind::Document => Piece::Document(part.token, part.items.pop().unwrap_or_default(), part.end),
            Kind::DocEnd => Piece::DocEnd(part),
            _ => {
                let source = part.token.source;
                Piece::Fault(part.token.fault(format!("Not a YAML token: {source}: {}", quote(source))))
            }
        });
    }
}
