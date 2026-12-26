//! Places in the text that is edited: lines, columns, and the parts of lists and maps.
use super::Editor;
use crate::yaml::node::{Content, Node};

const BLANK: [char; 4] = [' ', '\t', '\r', '\n'];
const BYTE_ORDER_MARK: char = '\u{feff}';

impl Editor {
    pub(super) fn part(&self, from: usize, to: usize) -> &str {
        self.text.get(from..to).unwrap_or("")
    }

    pub(super) fn rest(&self, from: usize) -> &str {
        self.part(from, self.text.len())
    }

    /// The start of the line that holds `at`, behind a byte-order mark.
    pub(super) fn line_start(&self, at: usize) -> usize {
        let before = self.part(0, at).rsplit('\n').next().unwrap_or("");
        at - before.strip_prefix(BYTE_ORDER_MARK).unwrap_or(before).len()
    }

    pub(super) fn column(&self, at: usize) -> usize {
        self.part(self.line_start(at), at).chars().count()
    }

    /// The start of the next line, or `at` when a line starts there.
    pub(super) fn next_line(&self, at: usize) -> usize {
        if at == self.line_start(at) { at } else { self.rest(at).find('\n').map_or(self.text.len(), |i| at + i + 1) }
    }

    /// The line below what ends at `end`, and below the comments that follow it with more indentation than the events.
    pub(super) fn below(&self, end: usize) -> usize {
        let mut place = self.next_line(end);
        let mut at = place;
        for line in self.rest(place).split_inclusive('\n') {
            let body = line.trim_start_matches(BLANK);
            at += line.len();
            if body.starts_with('#') && line.len() - body.len() > self.indent {
                place = at;
            } else if !body.is_empty() {
                break;
            }
        }
        place
    }

    /// The end of the text before `at`, without the white space in between.
    pub(super) fn trimmed(&self, at: usize) -> usize {
        self.part(0, at).trim_end_matches(BLANK).len()
    }

    /// The end of the white space, the line breaks and the comments that start at `at`.
    fn skip_blank(&self, mut at: usize) -> usize {
        loop {
            let rest = self.rest(at).trim_start_matches(BLANK);
            at = self.text.len() - rest.len();
            if !rest.starts_with('#') {
                return at;
            }
            at += rest.find('\n').unwrap_or(rest.len());
        }
    }

    /// The end of the comment that follows `at` on its line, when there is nothing else.
    pub(super) fn comment_end(&self, at: usize) -> Option<usize> {
        let line = self.part(at, self.next_line(at));
        line.trim_start_matches(BLANK).starts_with('#').then(|| at + line.trim_end_matches(BLANK).len())
    }

    /// Whether a node is a list in `[]` or a map in `{}`.
    pub(super) fn is_flow(&self, node: &Node) -> bool {
        self.rest(node.start).starts_with(['[', '{'])
    }

    /// The end of a node without the comments behind its last line.
    pub(super) fn end(&self, node: &Node) -> usize {
        match &node.content {
            Content::Seq(items) if !self.is_flow(node) => items.last().map_or(node.end, |item| self.end(item)),
            Content::Map(pairs) if !self.is_flow(node) => pairs.last().map_or(node.end, |pair| self.pair_end(pair)),
            _ => node.end,
        }
    }

    fn pair_end(&self, (key, value): &(Node, Option<Node>)) -> usize {
        self.end(value.as_ref().unwrap_or(key))
    }

    /// Where each item or pair starts, with its dash, `?`, tag and anchor, and where it ends.
    pub(super) fn spans(&self, node: &Node) -> Vec<(usize, usize)> {
        let ends: Vec<usize> = match &node.content {
            Content::Seq(items) => items.iter().map(|item| self.end(item)).collect(),
            Content::Map(pairs) => pairs.iter().map(|pair| self.pair_end(pair)).collect(),
            _ => Vec::new(),
        };
        let is_flow = self.is_flow(node);
        let mut next = node.start + usize::from(is_flow);
        ends.into_iter().map(|end| {
            let start = self.skip_blank(next);
            next = self.after_comma(end).unwrap_or(end);
            (start, end)
        }).collect()
    }

    /// The place behind the comma that follows a part of a list in `[]` or a map in `{}`.
    pub(super) fn after_comma(&self, end: usize) -> Option<usize> {
        let at = self.skip_blank(end);
        self.rest(at).starts_with(',').then_some(at + 1)
    }

    /// The place behind a comma and the white space after it.
    pub(super) fn next_part(&self, comma: usize) -> usize {
        self.text.len() - self.rest(comma).trim_start_matches(BLANK).len()
    }

    /// The line above the line that starts at `at`, without indentation.
    pub(super) fn line_above(&self, at: usize) -> Option<&str> {
        self.part(0, at).lines().next_back().map(|line| line.trim_matches(BLANK))
    }

    /// The first line at or below `at` that is not blank.
    pub(super) fn past_blank_lines(&self, at: usize) -> usize {
        let lines = self.rest(at).split_inclusive('\n').take_while(|line| line.trim_matches(BLANK).is_empty());
        at + lines.map(str::len).sum::<usize>()
    }
}
