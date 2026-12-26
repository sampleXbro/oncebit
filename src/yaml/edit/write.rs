//! How new parts are written, and where they go.
use super::{Editor, Fields};
use crate::js::{Json, quote};
use crate::yaml::node::{Content, Node};
use crate::yaml::parse;

impl Editor {
    pub(super) fn change(&mut self, from: usize, to: usize, new: impl Into<String>) {
        let new = new.into();
        if from < to || !new.is_empty() {
            self.changes.push((from, to, new));
        }
    }

    pub(super) fn insert(&mut self, at: usize, new: String) {
        self.change(at, at, new);
    }

    /// Write a value behind its key, in the place of the old one.
    pub(super) fn put(&mut self, key: &Node, old: Option<&Node>, new: &str) {
        match old {
            None => self.insert(key.end, format!(": {new}")),
            Some(old) if old.start == old.end => self.insert(self.trimmed(old.start), format!(" {new}")),
            Some(old) => {
                // A list may start on the column of its key, a text may not.
                let indent = if self.column(old.start) > self.column(key.start) { "" } else { "  " };
                self.change(old.start, self.trimmed(self.end(old)), format!("{indent}{new}"));
            }
        }
    }

    /// Write parts behind the last one in `[]` or `{}`, each on its own line when that one has a line.
    pub(super) fn add_in_flow(&mut self, (start, end): (usize, usize), new: &[String]) {
        let lead = self.part(self.line_start(start), start);
        let is_alone = lead.trim().is_empty();
        let lead: String = lead.chars().take_while(|c| c.is_whitespace()).collect();
        let comma = self.after_comma(end);
        if let Some(comment) = self.comment_end(comma.unwrap_or(end)) {
            // The comment stays behind its part.
            let lines = new.iter().map(|part| format!("{}{lead}{}{part}", self.line_break, if is_alone { "" } else { "  " }));
            let lines = lines.collect::<Vec<_>>().join(",");
            self.insert(comment, if comma.is_some() { lines + "," } else { lines });
            return if comma.is_none() { self.insert(end, ",".into()) };
        }
        let gap = if is_alone { format!("{}{lead}", self.line_break) } else { " ".into() };
        self.insert(end, new.iter().map(|part| format!(",{gap}{part}")).collect());
    }

    /// Cut out the lines of parts.
    pub(super) fn cut_lines(&mut self, spans: impl IntoIterator<Item = (usize, usize)>) {
        let mut blocks: Vec<(usize, usize)> = Vec::new();
        for (start, end) in spans {
            let (from, to) = (self.line_start(start), self.next_line(end));
            match blocks.last_mut().filter(|above| above.1 == from) {
                Some(above) => above.1 = to,
                None => blocks.push((from, to)),
            }
        }
        for (from, to) in blocks {
            // Do not leave the blank lines of both sides.
            let to = if self.line_above(from) == Some("") { self.past_blank_lines(to) } else { to };
            self.change(from, to, "");
        }
    }

    /// Cut parts out of `[]` or `{}`, each with the comma behind it. When no part and no comma stays behind
    /// them, the comma before them goes instead. A comment behind a part on its line goes with it.
    pub(super) fn cut_in_flow(&mut self, spans: &[(usize, usize)], dropped: &[usize]) {
        let mut is_end = spans.last().is_some_and(|(_, end)| self.after_comma(*end).is_none());
        for (index, &(start, end)) in spans.iter().enumerate().rev() {
            if !dropped.contains(&index) {
                is_end = false;
                continue;
            }
            let before = self.trimmed(start);
            let to = self.after_comma(end).filter(|_| !is_end).unwrap_or(end);
            let to = self.comment_end(to).unwrap_or(to);
            if is_end && index > 0 && self.after_comma(spans[index - 1].1) == Some(before) {
                self.change(before - 1, to, "");
            } else if self.part(to, self.next_line(to)).trim().is_empty() {
                self.change(before, to, "");
            } else {
                self.change(start, self.next_part(to), "");
            }
        }
    }

    /// Cut out a value with the white space before it, and its line when nothing else is there.
    pub(super) fn clear(&mut self, node: &Node) {
        let is_empty = match &node.content {
            Content::Seq(items) => items.is_empty(),
            Content::Map(pairs) => pairs.is_empty(),
            _ => false,
        };
        if is_empty && self.part(node.start, node.end).contains('#') {
            // Comments between the brackets stay.
            self.change(node.start, node.start + 1, "");
            return self.change(node.end - 1, node.end, "");
        }
        let (from, to) = (self.trimmed(node.start), self.trimmed(self.end(node)));
        let line = self.next_line(to);
        let is_alone = from == self.line_start(from) && self.part(to, line).trim().is_empty();
        self.change(from, if is_alone { line } else { to }, "");
    }

    /// A text as it is written in this file: in quotes when it needs them or when JSON does.
    pub(super) fn written(&self, text: &str) -> String {
        let is_plain = || parse(&format!("[{text}]")).is_ok_and(|value| value == Json::Arr(vec![text.into()]));
        if !self.is_json && is_plain() { text.into() } else { quote(text) }
    }

    /// A text in the same quotes as the old value.
    pub(super) fn alike(&self, old: Option<&Node>, text: &str) -> String {
        match old.map_or("", |old| self.part(old.start, old.end)).chars().next() {
            Some('"') => quote(text),
            Some('\'') => format!("'{}'", text.replace('\'', "''")),
            _ => self.written(text),
        }
    }

    pub(super) fn flow_map(&self, fields: &Fields) -> String {
        let pairs = fields.iter().map(|(key, text)| format!("{}: {}", self.written(key), self.written(text)));
        format!("{{ {} }}", pairs.collect::<Vec<_>>().join(", "))
    }

    /// The lines of a map as an item of a list.
    pub(super) fn item(&self, column: usize, fields: &Fields) -> String {
        let lines = fields.iter().enumerate().map(|(i, (key, text))| {
            let lead = if i == 0 { "- " } else { "  " };
            format!("{}{lead}{}: {}{}", " ".repeat(column), self.written(key), self.written(text), self.line_break)
        });
        lines.collect()
    }
}
