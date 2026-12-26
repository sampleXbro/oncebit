//! Groups: `(…)`, `(?:…)`, `(?<name>…)`, look-around and inline flags.
use super::node::Node;
use super::parse::{Parser, Result};
use crate::js::text::is_word;

const BAD_GROUP: &str = "Invalid group";
const BAD_NAME: &str = "Invalid capture group name";
const MAX_CAPTURES: usize = 32_767;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Root,
    Plain,
    Capture(usize),
    Look { behind: bool },
}

/// One open group: the finished alternatives and the one being read.
pub(super) struct Frame {
    kind: Kind,
    pub name: Option<String>,
    pub id: usize,
    options: Vec<Node>,
    items: Vec<Node>,
}

impl Frame {
    pub(super) fn root() -> Self {
        Self::new(Kind::Root, None, 0)
    }

    fn new(kind: Kind, name: Option<String>, id: usize) -> Self {
        Self { kind, name, id, options: Vec::new(), items: Vec::new() }
    }

    pub(super) fn push(&mut self, node: Node) {
        self.items.push(node);
    }

    pub(super) fn next_alternative(&mut self) {
        let items = std::mem::take(&mut self.items);
        self.options.push(joined(items));
    }

    pub(super) fn finish(mut self) -> Node {
        if self.options.is_empty() {
            return joined(self.items);
        }
        self.next_alternative();
        Node::Either(self.options)
    }

    pub(super) fn close(self) -> Node {
        match self.kind {
            Kind::Look { behind } => Node::Look { behind },
            Kind::Capture(slot) => Node::Group(Some(slot), Box::new(self.finish())),
            Kind::Root | Kind::Plain => Node::Group(None, Box::new(self.finish())),
        }
    }

    pub(super) fn repeat(&mut self, min: u32, max: Option<u32>, greedy: bool, unicode: bool) -> Result<()> {
        let body = self.items.pop().ok_or("Nothing to repeat")?;
        if matches!(body, Node::Look { behind } if behind || unicode) {
            return Err("Invalid quantifier".into());
        }
        self.items.push(Node::Repeat { body: Box::new(body), min, max, greedy });
        Ok(())
    }

    /// The index of the alternative being read.
    pub(super) fn option(&self) -> usize {
        self.options.len()
    }

    pub(super) fn is_capture(&self, slot: usize) -> bool {
        self.kind == Kind::Capture(slot)
    }

    pub(super) fn is_named(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
    }
}

fn joined(mut items: Vec<Node>) -> Node {
    match items.len() {
        0 => Node::Empty,
        1 => items.remove(0),
        _ => Node::Concat(items),
    }
}

impl Parser {
    /// The position is on `(`.
    pub(super) fn open_group(&mut self) -> Result<Frame> {
        self.at += 1;
        let id = self.names.id();
        if self.is('?') {
            self.at += 1;
            let kind = self.group_prefix()?;
            if let Some(kind) = kind {
                return Ok(Frame::new(kind, None, id));
            }
        }
        let named = self.at > 0 && self.input[self.at - 1] == '<' as u32 && self.ahead_is_name();
        if self.started >= MAX_CAPTURES {
            return Err("Too many captures".into());
        }
        self.started += 1;
        let name = if named { Some(self.group_name()?) } else { None };
        Ok(Frame::new(Kind::Capture(self.started), name, id))
    }

    /// Only `(?<` leaves the position right behind a `<` of the group itself.
    fn ahead_is_name(&self) -> bool {
        self.at >= 3 && self.input[self.at - 2] == '?' as u32 && self.input[self.at - 3] == '(' as u32
    }

    /// The part behind `(?`; `None` for a named group.
    fn group_prefix(&mut self) -> Result<Option<Kind>> {
        let mut flags: Vec<char> = Vec::new();
        let mut dash = false;
        loop {
            let c = self.current().ok_or(BAD_GROUP)?;
            self.at += 1;
            let plain = flags.is_empty() && !dash;
            match c {
                '-' if dash => return Err("Multiple dashes in flag group".into()),
                '-' => dash = true,
                'i' | 'm' | 's' if flags.contains(&c) => return Err("Repeated flag in flag group".into()),
                'i' | 'm' | 's' => flags.push(c),
                ':' if dash && flags.is_empty() => return Err("Invalid flag group".into()),
                ':' => return Ok(Some(Kind::Plain)),
                '=' | '!' if plain => return Ok(Some(Kind::Look { behind: false })),
                '<' if plain => {
                    let behind = matches!(self.current(), Some('=' | '!'));
                    self.at += usize::from(behind);
                    return Ok(behind.then_some(Kind::Look { behind: true }));
                }
                _ => return Err(BAD_GROUP.into()),
            }
        }
    }

    /// `name>`, also used behind `\k<`. Names allow `\u0061` and `\u{61}` without the `u` flag.
    pub(super) fn group_name(&mut self) -> Result<String> {
        let mut name = String::new();
        loop {
            let mut c = self.take_code_point().ok_or(BAD_NAME)?;
            if c == '\\' && self.is('u') {
                self.at += 1;
                let code = self.unicode_escape(true).ok_or("Invalid Unicode escape")?;
                c = char::from_u32(code).ok_or(BAD_NAME)?;
            }
            if c == '>' && !name.is_empty() {
                return Ok(name);
            }
            let start = c == '$' || c == '_' || c.is_alphabetic();
            let part = start || is_word(c) || c.is_alphanumeric() || crate::js::unicode::is_mark(c) || matches!(c, '\u{200c}' | '\u{200d}');
            if !(start || (part && !name.is_empty())) {
                return Err(BAD_NAME.into());
            }
            name.push(c);
        }
    }

    /// One character, joining the two halves of a surrogate pair.
    fn take_code_point(&mut self) -> Option<char> {
        let unit = *self.input.get(self.at)?;
        self.at += 1;
        if let (0xd800..0xdc00, Some(low @ 0xdc00..0xe000)) = (unit, self.input.get(self.at)) {
            self.at += 1;
            return char::from_u32(0x10000 + ((unit - 0xd800) << 10) + (low - 0xdc00));
        }
        char::from_u32(unit)
    }
}
