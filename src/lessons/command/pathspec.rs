//! Whether a path given to `git add` can reach the graph file.
use crate::lessons::graph::place::Place;
use crate::sys::path::{is_inside, normalize, relative, resolve, to_slash};

/// Errs towards yes: a wrong yes costs one call of git, a wrong no loses a warning.
pub(super) fn may_reach_graph(pathspec: &str, start: &str, graph_file: &str) -> bool {
    let word = to_slash(pathspec);
    if let Some(magic) = word.strip_prefix(':') {
        return !excludes(magic);
    }
    if is_inside(&to_slash(graph_file), &to_slash(&resolve(start, &word))) {
        return true;
    }
    // The command may have changed folder first, so a part of the path below the project counts too.
    let place = if to_slash(graph_file).ends_with(Place::AgentsMesh.graph()) { Place::AgentsMesh } else { Place::Own };
    let graph = place.graph();
    let path = normalize(&word);
    let path = path.trim_end_matches('/');
    if is_inside(graph, path) || is_tail(graph, path) || is_tail(path, graph) {
        return true;
    }
    if !path.contains(['*', '?', '[']) {
        return false;
    }
    let from_start = to_slash(&relative(start, graph_file));
    parse_wildcard(path).is_none_or(|steps| fits(&steps, &from_start) || fits(&steps, graph))
}

/// `:!x`, `:^x` and `:(exclude)x` add nothing.
fn excludes(magic: &str) -> bool {
    match magic.strip_prefix('(') {
        Some(names) => names.split_once(')').map_or(names, |(names, _)| names).contains("exclude"),
        None => magic.starts_with(['!', '^']),
    }
}

/// Whether the last parts of `path` are `tail`.
fn is_tail(path: &str, tail: &str) -> bool {
    path.strip_suffix(tail).is_some_and(|head| head.is_empty() || head.ends_with('/'))
}

/// Ranges of UTF-16 units: as in AgentsMesh, `?` takes half of a character above U+FFFF.
type Units = Vec<(u16, u16)>;

enum Step {
    /// `*`
    Run,
    One(Units),
}

/// Everything but line ends.
const ANY: [(u16, u16); 4] = [(0, 0x9), (0xb, 0xc), (0xe, 0x2027), (0x202a, 0xffff)];

fn has(units: &[(u16, u16)], unit: u16) -> bool {
    units.iter().any(|(from, to)| (*from..=*to).contains(&unit))
}

/// `None` for a set that is not closed or has a range in the wrong order.
fn parse_wildcard(pathspec: &str) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    let mut rest = pathspec.chars();
    while let Some(c) = rest.next() {
        match c {
            '*' => steps.push(Step::Run),
            '?' => steps.push(Step::One(ANY.to_vec())),
            '[' => {
                let (set, after) = rest.as_str().split_once(']')?;
                steps.push(Step::One(parse_set(set)?));
                rest = after.chars();
            }
            _ => steps.extend(c.encode_utf16(&mut [0; 2]).iter().map(|unit| Step::One(vec![(*unit, *unit)]))),
        }
    }
    Some(steps)
}

/// The inside of `[…]`. AgentsMesh knows no negation, so `!` and `^` stand for themselves.
fn parse_set(set: &str) -> Option<Units> {
    // It also reads `*` in a set as `.` or `*`, and `?` as `.`.
    let units: Vec<u16> = set.replace('*', ".*").replace('?', ".").encode_utf16().collect();
    let mut ranges = Units::new();
    let mut rest = units.as_slice();
    while let [from, after @ ..] = rest {
        let (to, after) = match after {
            [dash, to, after @ ..] if *dash == u16::from(b'-') => (to, after),
            _ => (from, after),
        };
        if from > to {
            return None;
        }
        ranges.push((*from, *to));
        rest = after;
    }
    Some(ranges)
}

/// Whether the steps stand for `path` or a folder above it. All readings are tried at once, so
/// many `*` in a row cost no more than other characters.
fn fits(steps: &[Step], path: &str) -> bool {
    let units: Vec<u16> = path.encode_utf16().collect();
    // `ends[i]`: the steps so far can stand for the first `i` units.
    let mut ends = vec![false; units.len() + 1];
    ends[0] = true;
    for step in steps {
        match step {
            Step::Run => for (i, unit) in units.iter().enumerate() {
                ends[i + 1] |= ends[i] && has(&ANY, *unit);
            },
            Step::One(set) => {
                for (i, unit) in units.iter().enumerate().rev() {
                    ends[i + 1] = ends[i] && has(set, *unit);
                }
                ends[0] = false;
            }
        }
    }
    let closes_part = |i: usize| units.get(i).is_none_or(|unit| *unit == u16::from(b'/'));
    ends.iter().enumerate().any(|(i, end)| *end && closes_part(i))
}
