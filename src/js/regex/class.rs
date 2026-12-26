//! Membership tests for `[…]`, `\d`, `\s`, `\w` and `\p{…}`.
use super::node::{Class, Item, Property};
use crate::js::text::{is_space, is_word};
use crate::js::unicode::{is_control, is_format, is_mark};

impl Class {
    /// `fold` compares letters without case; `c` is folded already.
    pub(super) fn contains(&self, c: char, fold: Option<fn(char) -> char>) -> bool {
        let hit = self.items.iter().any(|item| match fold {
            Some(fold) => item.contains(c) || item.contains_folded(c, fold),
            None => item.contains(c),
        });
        hit != self.negated
    }
}

impl Item {
    fn contains(&self, c: char) -> bool {
        match self {
            Self::Range(from, to) => (*from..=*to).contains(&c),
            Self::Digit { negated } => c.is_ascii_digit() != *negated,
            Self::Space { negated } => is_space(c) != *negated,
            Self::Word { negated } => is_word(c) != *negated,
            Self::Property { name, negated } => name.contains(c) != *negated,
        }
    }

    fn contains_folded(&self, c: char, fold: fn(char) -> char) -> bool {
        match self {
            Self::Range(from, to) => (*from..=*to).take(512).any(|member| fold(member) == c),
            _ => false,
        }
    }
}

impl Property {
    fn contains(self, c: char) -> bool {
        match self {
            Self::Control => is_control(c),
            Self::Format => is_format(c),
            Self::LineSeparator => c == '\u{2028}',
            Self::ParagraphSeparator => c == '\u{2029}',
            Self::Mark => is_mark(c),
        }
    }
}
