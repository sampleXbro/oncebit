//! Changes to a YAML text that leave the rest as the user wrote it. Each change is made in the text
//! and in the tree, and both must be equal at the end.
mod places;
mod write;

use super::node::{Content, Node};
use super::{parse, value_of};
use crate::js::Json;

/// The keys of a map and their texts.
pub type Fields<'f> = [(&'f str, &'f str)];

pub struct Editor {
    /// The text with a line break at its end.
    text: String,
    line_break: &'static str,
    /// The column of the first map, which holds the events.
    indent: usize,
    /// Whether keys stand in quotes, as in JSON.
    is_json: bool,
    /// What is written in the place of the bytes from the first number to the second one.
    changes: Vec<(usize, usize, String)>,
}

/// A node that is not in the text yet. It ends where the part before it ends.
fn new_node(content: Content, at: usize) -> Node {
    Node::new(content, at, at, at)
}

fn text_node(text: &str, at: usize) -> Node {
    new_node(Content::Scalar(Json::from(text)), at)
}

fn map_node(fields: &Fields, at: usize) -> Node {
    let pairs = fields.iter().map(|(key, text)| (text_node(key, at), Some(text_node(text, at))));
    new_node(Content::Map(pairs.collect()), at)
}

fn list_node(fields: &Fields, at: usize) -> Node {
    new_node(Content::Seq(vec![map_node(fields, at)]), at)
}

impl Editor {
    pub fn new(text: &str, root: &Node) -> Self {
        let is_crlf = text.split_once('\n').is_some_and(|(line, _)| line.ends_with('\r'));
        let line_break = if is_crlf { "\r\n" } else { "\n" };
        let end = if text.is_empty() || text.ends_with('\n') { "" } else { line_break };
        let mut editor = Self { text: format!("{text}{end}"), line_break, indent: 0, is_json: false, changes: Vec::new() };
        editor.indent = editor.column(root.start);
        let first = editor.spans(root).first().map_or("", |(start, _)| editor.rest(*start));
        editor.is_json = editor.is_flow(root) && first.starts_with('"');
        editor
    }

    /// The new text, or `None` when nothing changed. Fails when it does not read like the tree.
    pub fn finish(mut self, root: &Node) -> Result<Option<String>, String> {
        if self.changes.is_empty() {
            return Ok(None);
        }
        self.changes.sort_by_key(|(from, to, _)| (*from, *to));
        let (mut text, mut at) = (String::new(), 0);
        for (from, to, new) in &self.changes {
            text += self.part(at, *from);
            text += new;
            at = at.max(*to);
        }
        text += self.rest(at);
        let wanted = value_of(root)?;
        let is_right = parse(&text).is_ok_and(|value| value == wanted);
        if is_right { Ok(Some(text)) } else { Err("The layout is not supported".into()) }
    }

    /// Give keys of a map these texts. Missing keys are added.
    pub fn set(&mut self, map: &mut Node, fields: &Fields) {
        let Some(&last) = self.spans(map).last() else { return };
        let (is_flow, column) = (self.is_flow(map), self.column(map.start));
        let Content::Map(pairs) = &mut map.content else { return };
        let mut added = Vec::new();
        for &(key, text) in fields {
            match pairs.iter_mut().find(|(name, _)| name.is_text(key)) {
                Some((_, Some(old))) if old.is_text(text) => {}
                Some((name, old)) => {
                    self.put(name, old.as_ref(), &self.alike(old.as_ref(), text));
                    let at = self.end(old.as_ref().unwrap_or(name));
                    // The anchor of a scalar stays, as it does in AgentsMesh.
                    let scalar = old.take().filter(|old| matches!(old.content, Content::Scalar(_)));
                    *old = Some(Node { anchor: scalar.and_then(|old| old.anchor), ..text_node(text, at) });
                }
                None => {
                    let pair = format!("{}: {}", self.written(key), self.written(text));
                    if is_flow {
                        added.push(pair);
                    } else {
                        self.insert(self.next_line(last.1), format!("{}{pair}{}", " ".repeat(column), self.line_break));
                    }
                    pairs.push((text_node(key, last.1), Some(text_node(text, last.1))));
                }
            }
        }
        if !added.is_empty() {
            self.add_in_flow(last, &added);
        }
    }

    /// Add a map to a list that holds something.
    pub fn add_item(&mut self, list: &mut Node, fields: &Fields) {
        let Some(&last) = self.spans(list).last() else { return };
        if self.is_flow(list) {
            self.add_in_flow(last, &[self.flow_map(fields)]);
        } else {
            self.insert(self.below(last.1), self.item(self.column(list.start), fields));
        }
        if let Content::Seq(items) = &mut list.content {
            items.push(map_node(fields, last.1));
        }
    }

    /// Give a key of a map a list with one map, in the place of an empty list or of another value.
    pub fn put_list(&mut self, map: &mut Node, key: &str, fields: &Fields) {
        let (is_flow, column) = (self.is_flow(map), self.column(map.start));
        let Content::Map(pairs) = &mut map.content else { return };
        let Some((name, old)) = pairs.iter_mut().find(|(name, _)| name.is_text(key)) else { return };
        let end = self.end(old.as_ref().unwrap_or(name));
        if is_flow {
            self.put(name, old.as_ref(), &format!("[{}]", self.flow_map(fields)));
        } else {
            match old {
                Some(old) => self.clear(old),
                None => self.insert(self.next_line(end), format!("{}:{}", " ".repeat(column), self.line_break)),
            }
            self.insert(self.below(end), self.item(column + 2, fields));
        }
        match old {
            Some(Node { content: Content::Seq(items), .. }) => items.push(map_node(fields, end)),
            _ => *old = Some(list_node(fields, end)),
        }
    }

    /// Add keys, each with a list of one map.
    pub fn add_lists(&mut self, map: &mut Node, lists: &[(&str, Vec<(&str, &str)>)]) {
        let (is_flow, last) = (self.is_flow(map), self.spans(map).last().copied());
        if let Some(last) = last.filter(|_| is_flow) {
            let pair = |(key, fields): &(&str, Vec<(&str, &str)>)| format!("{}: [{}]", self.written(key), self.flow_map(fields));
            let pairs: Vec<String> = lists.iter().map(pair).collect();
            if !pairs.is_empty() {
                self.add_in_flow(last, &pairs);
            }
        } else if !lists.is_empty() {
            // Lines take the place of an empty `{}`. Before that, or without any map, there is no column.
            let column = if is_flow || map.start == map.end { 0 } else { self.column(map.start) };
            if is_flow {
                self.clear(map);
            }
            let place = self.below(last.map_or(map.end, |(_, end)| end));
            // A comment above belongs to what is above it.
            let is_below_comment = self.line_above(place).is_some_and(|line| line.starts_with('#'));
            let gap = if is_below_comment { self.line_break } else { "" };
            let lines = lists.iter().map(|(key, fields)| {
                let key = format!("{}{}:{}", " ".repeat(column), self.written(key), self.line_break);
                key + &self.item(column + 2, fields)
            });
            self.insert(place, gap.to_string() + &lines.collect::<String>());
        }
        if let Content::Map(pairs) = &mut map.content {
            pairs.extend(lists.iter().map(|(key, fields)| (text_node(key, map.end), Some(list_node(fields, map.end)))));
        }
    }

    /// Drop these items of a list. Comments between items stay.
    pub fn remove_items(&mut self, list: &mut Node, dropped: &[usize]) {
        let spans = self.spans(list);
        if self.is_flow(list) {
            self.cut_in_flow(&spans, dropped);
        } else {
            self.cut_lines(dropped.iter().filter_map(|index| spans.get(*index).copied()));
        }
        if let Content::Seq(items) = &mut list.content {
            let mut index = 0..;
            items.retain(|_| index.next().is_some_and(|index| !dropped.contains(&index)));
        }
    }

    /// Drop a key with its list. Comments between items stay.
    pub fn remove_list(&mut self, map: &mut Node, key: &str) {
        let (is_flow, spans) = (self.is_flow(map), self.spans(map));
        let Content::Map(pairs) = &mut map.content else { return };
        let Some(index) = pairs.iter().position(|(name, _)| name.is_text(key)) else { return };
        let (name, list) = pairs.remove(index);
        if is_flow {
            self.cut_in_flow(&spans, &[index]);
        } else if let Some(list) = list.filter(|list| !self.is_flow(list)) {
            let key = (name.start, name.end);
            self.cut_lines(std::iter::once(key).chain(self.spans(&list)));
        } else {
            self.cut_lines(spans.get(index).copied());
        }
    }
}
