//! A parsed pattern.
use super::units::Units;

/// The alternatives of a group or of the whole pattern. Each is a list of items, one behind the
/// other; an empty list matches the empty text.
pub type Group = Vec<Vec<Item>>;

#[derive(Debug)]
pub struct Item {
    pub atom: Atom,
    pub times: Times,
}

#[derive(Debug)]
pub enum Atom {
    /// One literal UTF-16 unit.
    Unit(u16),
    Class(Units),
    Assert(Assert),
    Group(Group),
}

/// A condition on a place between two units.
#[derive(Clone, Copy, Debug)]
pub enum Assert {
    Start,
    End,
    /// `\b` or, when negated, `\B`
    Boundary { negated: bool },
}

#[derive(Clone, Copy, Debug)]
pub enum Times {
    Once,
    /// `+`. It takes fewer states than `{1,}`, so it costs less of the shared budget.
    Plus,
    /// `*`, `?` and `{min,max}`. Without a maximum the repeat is endless.
    Range(usize, Option<usize>),
}
