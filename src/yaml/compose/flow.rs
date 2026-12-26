//! The rules for flow maps and lists.
use super::keys::{is_repeated, spans_lines};
use super::props::{Place, Props};
use super::{node_end, Composer};
use crate::yaml::fault::Fault;
use crate::yaml::node::{Content, Node};
use crate::yaml::parser::tree::{Item, Part};
use crate::yaml::token::{Kind, Token};
use std::collections::HashSet;

const MAP: &str = "flow map";
const LIST: &str = "flow sequence";
const BLOCK_IN_FLOW: &str = "Block collections are not allowed within flow collections";
const KEY_IN_LINES: &str = "Implicit keys of flow sequence pairs need to be on a single line";
const KEY_TOO_LONG: &str =
    "The : indicator must be at most 1024 chars after the start of an implicit flow sequence key";

fn name(flow: &Part) -> &'static str {
    if flow.token.source == "{" { MAP } else { LIST }
}

/// What stands before an entry: the comma after the last one and the start of its key.
fn entry_props<'t>(flow: &Part<'t>, index: usize, item: &Item<'t>, offset: usize) -> Result<Props<'t>, Fault> {
    let name = name(flow);
    let key = item.key.as_deref();
    let next = key.map(|key| key.token).or(item.sep.iter().flatten().next().copied());
    let indent = flow.token.indent;
    let place = Place { flow: Some(name), mark: Kind::ExplicitKey, next, offset, indent, at_line_start: false };
    let props = place.read(&item.start)?;
    if let Some(key) = key.filter(|key| name == LIST && props.mark.is_none() && spans_lines(key)) {
        return Err(key.token.fault(KEY_IN_LINES));
    }
    let is_empty = is_empty(&props, item);
    match props.comma {
        Some(comma) if index == 0 => Err(comma.fault(format!("Unexpected , in {name}"))),
        _ if is_empty && index + 1 < flow.items.len() => {
            Err(Fault::at(props.start, format!("Unexpected empty item in {name}")))
        }
        None if index > 0 && !is_empty => {
            Err(Fault::at(props.start, format!("Missing , between {name} items")))
        }
        _ => Ok(props),
    }
}

fn is_empty(props: &Props, item: &Item) -> bool {
    props.is_empty() && item.sep.is_none() && item.value.is_none()
}

/// Where the closing bracket ends, and the end of what follows it.
fn closing(flow: &Part, offset: usize, at_root: bool) -> Result<(usize, usize), Fault> {
    let (title, bracket) = if name(flow) == MAP { ("Flow map", "}") } else { ("Flow sequence", "]") };
    match flow.end.split_first() {
        Some((closing, rest)) if closing.source == bracket => {
            Ok((closing.end(), node_end(rest, closing.end(), true)?))
        }
        _ => {
            let place = if at_root { "must" } else { "in block collection must be sufficiently indented and" };
            Err(Fault::at(offset, format!("{title} {place} end with a {bracket}")))
        }
    }
}

impl<'t> Composer<'t> {
    pub fn flow_collection(&mut self, flow: &Part<'t>) -> Result<Node, Fault> {
        let at_root = std::mem::take(&mut self.at_root);
        let mut offset = flow.token.end();
        let mut seen = HashSet::new();
        let mut pairs = Vec::new();
        let mut nodes = Vec::new();
        for (index, item) in flow.items.iter().enumerate() {
            let props = entry_props(flow, index, item, offset)?;
            if is_empty(&props, item) {
                offset = props.end;
                continue;
            }
            if name(flow) == LIST && item.sep.is_none() && props.mark.is_none() {
                let node = self.flow_value(item.value.as_deref(), &[], &props)?;
                offset = node.after;
                nodes.push(node);
                continue;
            }
            let key = self.flow_value(item.key.as_deref(), &item.start, &props)?;
            let colon = self.colon_props(flow, item, key.after, &props)?;
            let value = match colon.mark {
                Some(_) => {
                    Some(self.flow_value(item.value.as_deref(), item.sep.as_deref().unwrap_or_default(), &colon)?)
                }
                None => None,
            };
            offset = value.as_ref().map_or(colon.end, |value| value.after);
            if name(flow) == LIST {
                let last = value.as_ref().unwrap_or(&key);
                let (start, end, after) = (key.start, last.end, last.after);
                nodes.push(Node::new(Content::Map(vec![(key, value)]), start, end, after));
            } else if is_repeated(&mut seen, &key) {
                return Err(Fault::at(props.end, "Map keys must be unique"));
            } else {
                pairs.push((key, value));
            }
        }
        let (end, after) = closing(flow, offset, at_root)?;
        let content = if name(flow) == MAP { Content::Map(pairs) } else { Content::Seq(nodes) };
        Ok(Node::new(content, flow.token.offset, end, after))
    }

    fn flow_value(&mut self, part: Option<&Part<'t>>, before: &[Token], props: &Props<'t>) -> Result<Node, Fault> {
        let node = self.value(part, before, props)?;
        match part.is_some_and(|part| part.kind().is_block()) {
            true => Err(Fault::span(node.start, node.end, BLOCK_IN_FLOW)),
            false => Ok(node),
        }
    }

    /// What stands between a key and its value.
    fn colon_props(
        &self, flow: &Part<'t>, item: &Item<'t>, offset: usize, before: &Props<'t>,
    ) -> Result<Props<'t>, Fault> {
        let name = name(flow);
        let sep = item.sep.as_deref().unwrap_or_default();
        let next = item.value.as_ref().map(|value| value.token);
        let indent = flow.token.indent;
        let place = Place { flow: Some(name), mark: Kind::MapValue, next, offset, indent, at_line_start: false };
        let props = place.read(sep)?;
        match (props.mark, next) {
            (Some(colon), _) if name == LIST && before.mark.is_none() => {
                let mut tokens = sep.iter().take_while(|token| token.offset != colon.offset);
                if let Some(newline) = tokens.find(|token| token.kind == Kind::Newline) {
                    return Err(newline.fault(KEY_IN_LINES));
                }
                if self.is_far(before.start, colon.offset) {
                    return Err(colon.fault(KEY_TOO_LONG));
                }
            }
            (None, Some(value)) if value.source.starts_with(':') => {
                return Err(value.fault(format!("Missing space after : in {name}")));
            }
            (None, Some(_)) => {
                return Err(Fault::at(props.start, format!("Missing , or : between {name} items")));
            }
            _ => {}
        }
        Ok(props)
    }
}
