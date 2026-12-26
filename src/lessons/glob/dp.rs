//! Matches a parsed glob without backtracking: one table over pattern and path segments, and
//! inside a segment one over tokens and characters. Each cell is charged to the budget, and
//! without any left the answer is no.
use super::parse::{GlobPart, GlobSegment, GlobToken};
use crate::lessons::types::WorkBudget;

/// Whether all of `path`, split at its slashes, matches the pattern segments.
pub fn match_segments(pattern: &[GlobSegment], path: &[&[u16]], work: &mut WorkBudget) -> bool {
    let count = path.len();
    // `next[at]`: whether the segments after the current one match `path[at..]`.
    let mut next = vec![false; count + 1];
    next[count] = true;
    for (i, segment) in pattern.iter().enumerate().rev() {
        let mut current = vec![false; count + 1];
        for at in (0..=count).rev() {
            work.remaining -= 1;
            if work.remaining <= 0 {
                return false;
            }
            current[at] = match segment {
                GlobSegment::Globstar { min1 } => {
                    let takes_one = at < count && !is_dots(path[at]) && (current[at + 1] || next[at + 1]);
                    takes_one || (!min1 && next[at])
                }
                GlobSegment::Part(part) => {
                    at < count && next[at + 1] && match_part(part, path[at], at + 1 < count, work)
                }
            };
        }
        // Set last, so a `**` that took segments cannot use it.
        if matches!(segment, GlobSegment::Globstar { .. }) && may_be_absent(&pattern[i + 1..]) {
            current[count] = true;
        }
        next = current;
    }
    next[0]
}

fn is_dots(segment: &[u16]) -> bool {
    const DOT: u16 = b'.' as u16;
    matches!(segment, [DOT] | [DOT, DOT])
}

/// After a `**`, a segment such as `{,a}` and one more `**` also match a path that ends before them.
fn may_be_absent(rest: &[GlobSegment]) -> bool {
    use GlobSegment::{Globstar, Part};
    matches!(rest, [Part(part)] | [Part(part), Globstar { min1: false }] if part.matches_empty)
}

fn match_part(part: &GlobPart, text: &[u16], slash_follows: bool, work: &mut WorkBudget) -> bool {
    if let Some(literal) = &part.literal {
        return text == literal;
    }
    if part.guarded && (is_dots(text) || (text.is_empty() && !slash_follows)) {
        return false;
    }
    let len = text.len();
    // `next[at]`: whether the tokens after the current one match `text[at..]`.
    let mut next = vec![false; len + 1];
    next[len] = true;
    for token in part.tokens.iter().rev() {
        work.remaining -= len as i64 + 1;
        if work.remaining <= 0 {
            return false;
        }
        let mut current = vec![false; len + 1];
        for at in (0..=len).rev() {
            let one = at < len && next[at + 1];
            current[at] = match token {
                GlobToken::Star => next[at] || (at < len && current[at + 1]),
                GlobToken::One => one,
                GlobToken::Unit(unit) => one && text[at] == *unit,
                GlobToken::Class(class) => {
                    let itself = class.literal.as_ref().filter(|literal| text[at..].starts_with(literal));
                    (one && class.holds(text[at])) || itself.is_some_and(|literal| next[at + literal.len()])
                }
            };
        }
        next = current;
    }
    next[0]
}
