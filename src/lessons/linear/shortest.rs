//! How much of a command a pattern fixes.
use super::ast::{Atom, Group, Item, Times};
use super::parse::parse_regex;

/// The length of the shortest text that matches. 0 for a pattern that cannot be read.
pub fn shortest_match(pattern: &str) -> usize {
    parse_regex(pattern).map_or(0, |group| shortest(&group))
}

fn shortest(group: &Group) -> usize {
    let length = |items: &Vec<Item>| items.iter().map(shortest_item).fold(0, usize::saturating_add);
    group.iter().map(length).min().unwrap_or_default()
}

fn shortest_item(item: &Item) -> usize {
    let once = match &item.atom {
        Atom::Unit(_) | Atom::Class(_) => 1,
        Atom::Assert(_) => 0,
        Atom::Group(group) => shortest(group),
    };
    match item.times {
        Times::Once | Times::Plus => once,
        Times::Range(min, _) => once.saturating_mul(min),
    }
}
