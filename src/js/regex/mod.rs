//! JavaScript regular expressions. `syntax_error` tells whether Node.js accepts a pattern.
//! [`Regex`] runs patterns written in this crate: it backtracks, so never give it one that
//! came from a graph. Those go through the linear matcher in `lessons::linear`.
mod class;
mod class_parse;
mod escape;
mod exec;
mod group;
mod names;
mod node;
mod parse;
mod program;

use program::Program;
pub use parse::syntax_error;

/// Byte ranges of the whole match (index 0) and of each group.
pub type Groups = Vec<Option<(usize, usize)>>;

pub struct Regex {
    program: Program,
}

impl Regex {
    /// Compile a pattern of this crate. A pattern the matcher cannot run is a bug here.
    pub fn new(source: &str, flags: &str) -> Self {
        let parsed = parse::parse(source, flags.contains('u'));
        let program = parsed.and_then(|p| program::compile(&p, flags));
        match program {
            Ok(program) => Self { program },
            Err(reason) => panic!("bad built-in pattern /{source}/{flags}: {reason}"),
        }
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.find_at(text, 0).is_some()
    }

    /// The first match starting at byte `from` or later.
    pub fn find_at(&self, text: &str, from: usize) -> Option<Groups> {
        exec::search(&self.program, text, from)
    }

    /// The texts of the first match: item 0 is the whole match.
    pub fn captures<'t>(&self, text: &'t str) -> Option<Vec<Option<&'t str>>> {
        let groups = self.find_at(text, 0)?;
        Some(groups.iter().map(|g| g.map(|(from, to)| &text[from..to])).collect())
    }

    /// Every match, as with the `g` flag.
    pub fn find_all(&self, text: &str) -> Vec<Groups> {
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(groups) = self.find_at(text, at) {
            let (from, to) = groups[0].unwrap_or((at, at));
            found.push(groups);
            at = if to > from { to } else { next_char(text, to) };
            if at > text.len() {
                break;
            }
        }
        found
    }

    /// `text.replace(/…/g, replacement)`; `$1`…`$9` insert groups.
    pub fn replace_all(&self, text: &str, replacement: &str) -> String {
        self.replace_with(text, |groups| expand(replacement, text, groups))
    }

    /// `text.replace(/…/g, callback)`
    pub fn replace_with(&self, text: &str, mut make: impl FnMut(&Groups) -> String) -> String {
        let mut out = String::new();
        let mut kept = 0;
        for groups in self.find_all(text) {
            let (from, to) = groups[0].unwrap_or((kept, kept));
            out.push_str(&text[kept..from]);
            out.push_str(&make(&groups));
            kept = to;
        }
        out + &text[kept..]
    }

    /// `text.split(/…/)` for patterns without groups that never match the empty string.
    pub fn split<'t>(&self, text: &'t str) -> Vec<&'t str> {
        let mut parts = Vec::new();
        let mut kept = 0;
        for groups in self.find_all(text) {
            let (from, to) = groups[0].unwrap_or((kept, kept));
            parts.push(&text[kept..from]);
            kept = to;
        }
        parts.push(&text[kept..]);
        parts
    }
}

fn next_char(text: &str, at: usize) -> usize {
    at + text[at..].chars().next().map_or(1, char::len_utf8)
}

fn expand(replacement: &str, text: &str, groups: &Groups) -> String {
    let mut out = String::new();
    let mut chars = replacement.chars().peekable();
    while let Some(c) = chars.next() {
        let digit = if c == '$' { chars.peek().and_then(|d| d.to_digit(10)) } else { None };
        match digit.and_then(|d| groups.get(d as usize)) {
            Some(group) => {
                chars.next();
                if let Some((from, to)) = group {
                    out.push_str(&text[*from..*to]);
                }
            }
            None => out.push(c),
        }
    }
    out
}
