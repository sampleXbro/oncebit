//! The parsed form of a pattern.

#[derive(Clone, Debug)]
pub(super) enum Node {
    Empty,
    Char(char),
    /// `.`
    Any,
    Class(Class),
    Start,
    End,
    /// `\b` or, when negated, `\B`
    Boundary { negated: bool },
    /// The number is the capture slot; `None` for `(?:…)`.
    Group(Option<usize>, Box<Node>),
    Concat(Vec<Node>),
    Either(Vec<Node>),
    Repeat { body: Box<Node>, min: u32, max: Option<u32>, greedy: bool },
    /// Look-around; the content is checked but not kept.
    Look { behind: bool },
    /// Valid JavaScript that the built-in matcher does not run.
    Unsupported(&'static str),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Class {
    pub negated: bool,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug)]
pub(super) enum Item {
    Range(char, char),
    Digit { negated: bool },
    Space { negated: bool },
    Word { negated: bool },
    Property { name: Property, negated: bool },
}

/// The Unicode properties this crate's own patterns use.
#[derive(Clone, Copy, Debug)]
pub(super) enum Property {
    Control,
    Format,
    LineSeparator,
    ParagraphSeparator,
    Mark,
}

pub(super) struct Parsed {
    pub node: Node,
    pub groups: usize,
}
