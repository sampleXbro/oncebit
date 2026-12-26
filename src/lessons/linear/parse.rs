//! Reads a pattern: JavaScript syntax without look-around, back references and flags.
//! A few texts that JavaScript refuses, such as `{2}x` or `[z-a]`, are fine here.
use super::ast::{Assert, Atom, Group, Item, Times};
use super::helpers::{Reader, as_char};
use super::units::Units;
use std::mem;

/// The highest count in `{min,max}`.
const MAX_REPEAT: f64 = 1000.0;
/// A pattern of the accepted length cannot close more groups. The compiler is recursive, so a
/// longer one must not nest without limit.
const MAX_OPEN_GROUPS: usize = 500;

/// `None` when the syntax is broken or not supported.
pub fn parse_regex(source: &str) -> Option<Group> {
    let mut reader = Reader::new(source);
    let mut outer: Vec<Group> = Vec::new();
    let mut group: Group = vec![Vec::new()];
    while let Some(unit) = reader.take() {
        let atom = match as_char(unit) {
            '|' => {
                group.push(Vec::new());
                continue;
            }
            '(' if outer.len() < MAX_OPEN_GROUPS => {
                skip_group_prefix(&mut reader)?;
                outer.push(mem::replace(&mut group, vec![Vec::new()]));
                continue;
            }
            ')' => Atom::Group(mem::replace(&mut group, outer.pop()?)),
            '(' | '*' | '+' | '?' => return None,
            '^' => Atom::Assert(Assert::Start),
            '$' => Atom::Assert(Assert::End),
            '.' => Atom::Class(Units::any()),
            '[' => Atom::Class(reader.class()?),
            '\\' => reader.escape()?,
            _ => Atom::Unit(unit),
        };
        let times = times(&mut reader)?;
        group.last_mut()?.push(Item { atom, times });
    }
    outer.is_empty().then_some(group)
}

/// Steps over `?:` or `?<name>`. Any other `?` behind a parenthesis is refused.
fn skip_group_prefix(reader: &mut Reader) -> Option<()> {
    if !reader.skip('?') || reader.skip(':') {
        return Some(());
    }
    if !reader.skip('<') || !reader.peek(0)?.is_ascii_alphabetic() {
        return None;
    }
    while !reader.skip('>') {
        reader.take()?;
    }
    Some(())
}

/// The quantifier behind an atom. `None` when it counts too far.
fn times(reader: &mut Reader) -> Option<Times> {
    let times = if reader.skip('*') {
        Times::Range(0, None)
    } else if reader.skip('?') {
        Times::Range(0, Some(1))
    } else if reader.skip('+') {
        Times::Plus
    } else if let Some((min, max)) = reader.attempt(counts) {
        let endless = max.is_infinite();
        if min > MAX_REPEAT || (max > MAX_REPEAT && !endless) {
            return None;
        }
        Times::Range(min as usize, (!endless).then_some(max as usize))
    } else {
        return Some(Times::Once);
    };
    // A lazy quantifier matches the same inputs.
    reader.skip('?');
    Some(times)
}

/// `{min}`, `{min,}` or `{min,max}`; everything else is plain text.
fn counts(reader: &mut Reader) -> Option<(f64, f64)> {
    if !reader.skip('{') {
        return None;
    }
    let min = reader.number()?;
    let max = if reader.skip(',') { reader.number().unwrap_or(f64::INFINITY) } else { min };
    reader.skip('}').then_some((min, max))
}
