//! The rules for block maps and lists.
use super::keys::{is_repeated, spans_lines};
use super::props::{Place, Props};
use super::Composer;
use crate::yaml::fault::Fault;
use crate::yaml::node::{Content, Node};
use crate::yaml::parser::tree::{Item, Part};
use crate::yaml::token::{Kind, Token};
use std::collections::HashSet;

const START_COLUMN: &str = "All mapping items must start at the same column";
const LIST_AS_KEY: &str = "A block sequence may not be used as an implicit map key";
const KEY_IN_LINES: &str = "Implicit keys need to be on a single line";
const KEY_ALONE: &str = "Implicit map keys need to be followed by map values";
const MAP_IN_LINE: &str = "Nested mappings are not allowed in compact mappings";
const KEY_TOO_LONG: &str =
    "The : indicator must be at most 1024 chars after the start of an implicit block mapping key";

/// What stands before a key. Without a `?` the key itself has more rules.
fn key_props<'t>(map: &Part<'t>, item: &Item<'t>, offset: usize) -> Result<Props<'t>, Fault> {
    let indent = map.token.indent;
    let key = item.key.as_deref();
    let next = key.map(|key| key.token).or(item.sep.iter().flatten().next().copied());
    let place = Place { flow: None, mark: Kind::ExplicitKey, next, offset, indent, at_line_start: true };
    let props = place.read(&item.start)?;
    let column = props.mark.or(key.map(|key| key.token)).map_or(indent, |token| token.indent);
    if props.mark.is_none() && key.is_some_and(|key| key.kind() == Kind::BlockSeq) {
        return Err(Fault::at(offset, LIST_AS_KEY));
    }
    if column != indent {
        return Err(Fault::at(offset, START_COLUMN));
    }
    if props.mark.is_none() && (props.newline_after.is_some() || key.is_some_and(spans_lines)) {
        let token = key.map(|key| key.token).or(item.start.last().copied());
        return Err(token.map_or(Fault::new(KEY_IN_LINES), |token| token.fault(KEY_IN_LINES)));
    }
    Ok(props)
}

impl<'t> Composer<'t> {
    pub fn collection(&mut self, part: &Part<'t>, props: &Props<'t>) -> Result<Node, Fault> {
        let is_map = part.kind() == Kind::BlockMap || part.token.source == "{";
        self.tags.name(props.tag, if is_map { &["set"] } else { &["omap", "pairs"] })?;
        match part.kind() {
            Kind::BlockMap => self.block_map(part),
            Kind::BlockSeq => {
                let last = [props.anchor, props.tag].into_iter().flatten().max_by_key(|token| token.offset);
                let is_same_line = |last: &Token| props.newline_after.is_none_or(|newline| newline < last.offset);
                match last.filter(is_same_line) {
                    Some(last) => Err(last.fault("Missing newline after block sequence props")),
                    None => self.block_seq(part),
                }
            }
            _ => self.flow_collection(part),
        }
    }

    fn block_map(&mut self, map: &Part<'t>) -> Result<Node, Fault> {
        self.at_root = false;
        let mut offset = map.token.offset;
        let mut comment_end = None;
        let mut seen = HashSet::new();
        let mut pairs = Vec::new();
        for item in &map.items {
            let props = key_props(map, item, offset)?;
            if props.is_empty() && item.sep.is_none() {
                comment_end = Some(props.end);
                continue;
            }
            let key = self.value(item.key.as_deref(), &item.start, &props)?;
            if is_repeated(&mut seen, &key) {
                return Err(Fault::at(props.end, "Map keys must be unique"));
            }
            let props = self.value_props(map, item, &key, &props)?;
            let value = match props.mark {
                Some(_) => Some(self.value(item.value.as_deref(), item.sep.as_deref().unwrap_or_default(), &props)?),
                None => None,
            };
            offset = value.as_ref().map_or(props.end, |value| value.after);
            pairs.push((key, value));
        }
        if let Some(end) = comment_end.filter(|end| *end < offset) {
            return Err(Fault::at(end, "Map comment with trailing content"));
        }
        Ok(Node::new(Content::Map(pairs), map.token.offset, offset, comment_end.unwrap_or(offset)))
    }

    /// What stands between a key and its value. Without a `?` there must be a `:`.
    fn value_props(
        &self, map: &Part<'t>, item: &Item<'t>, key: &Node, before: &Props<'t>,
    ) -> Result<Props<'t>, Fault> {
        let next = item.value.as_ref().map(|value| value.token);
        let at_line_start = item.key.as_ref().is_none_or(|key| key.kind() == Kind::BlockScalar);
        let indent = map.token.indent;
        let place = Place { flow: None, mark: Kind::MapValue, next, offset: key.after, indent, at_line_start };
        let props = place.read(item.sep.as_deref().unwrap_or_default())?;
        if before.mark.is_some() {
            return Ok(props);
        }
        let Some(colon) = props.mark else { return Err(Fault::span(key.start, key.end, KEY_ALONE)) };
        if next.is_some_and(|value| value.kind == Kind::BlockMap) && !props.has_newline {
            return Err(Fault::at(props.end, MAP_IN_LINE));
        }
        if self.is_far(before.start, colon.offset) {
            return Err(Fault::span(key.start, key.end, KEY_TOO_LONG));
        }
        Ok(props)
    }

    fn block_seq(&mut self, seq: &Part<'t>) -> Result<Node, Fault> {
        self.at_root = false;
        let indent = seq.token.indent;
        let mut offset = seq.token.offset;
        let mut comment_end = None;
        let mut nodes = Vec::new();
        for item in &seq.items {
            let next = item.value.as_ref().map(|value| value.token);
            let place = Place { flow: None, mark: Kind::SeqItem, next, offset, indent, at_line_start: true };
            let props = place.read(&item.start)?;
            if props.is_empty() && next.is_none() {
                comment_end = Some(props.end);
                continue;
            }
            if props.mark.is_none() {
                let is_list = next.is_some_and(|value| value.kind == Kind::BlockSeq);
                let list = Fault::at(props.end, "All sequence items must start at the same column");
                return Err(if is_list { list } else { Fault::at(offset, "Sequence item without - indicator") });
            }
            let node = self.value(item.value.as_deref(), &item.start, &props)?;
            offset = node.after;
            nodes.push(node);
        }
        Ok(Node::new(Content::Seq(nodes), seq.token.offset, offset, comment_end.unwrap_or(offset)))
    }
}
