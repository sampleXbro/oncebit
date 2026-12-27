//! File globs, matched in linear time. Recall tries every glob on each edited file, so one hostile
//! glob must never cost more than a fixed amount of work.
pub mod breadth;
pub mod dp;
pub mod expand;
pub mod liveness;
pub mod parse;
pub mod project;
pub mod scan;

use crate::js::{text, unicode::nfc};
use crate::lessons::finding::Finding;
use crate::lessons::graph::{Trigger, TriggerKind};
use crate::lessons::types::WorkBudget;
use crate::lessons::work::note;
use dp::match_segments;
use parse::{GlobSegment, GlobToken, parse_glob};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A longer path is not a real one and never matches.
pub const MAX_GLOB_PATH_LENGTH: usize = 4096;
/// The most one match may cost; an ordinary one costs a few hundred.
pub const MATCH_WORK_LIMIT: i64 = 200_000;
const CACHE_LIMIT: usize = 2000;

/// A glob that is ready to match.
pub struct GlobMatcher {
    pattern: String,
    negated: bool,
    alternatives: Vec<Alternative>,
}

/// One way to read the glob, with two cheap checks that spare most paths the table.
struct Alternative {
    segments: Vec<GlobSegment>,
    /// The first segment, when it is plain text.
    head: Option<String>,
    /// The plain text at the end of the last segment.
    tail: String,
}

/// The matcher for `pattern`, or `None` for a glob that is refused and so never matches.
pub fn get_glob_matcher(pattern: &str) -> Option<Rc<GlobMatcher>> {
    thread_local! {
        static CACHE: RefCell<HashMap<String, Option<Rc<GlobMatcher>>>> = RefCell::default();
    }
    CACHE.with_borrow_mut(|cache| {
        if let Some(known) = cache.get(pattern) {
            return known.clone();
        }
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        note(|work| work.globs_parsed += 1);
        let matcher = GlobMatcher::new(pattern).map(Rc::new);
        cache.insert(pattern.to_string(), matcher.clone());
        matcher
    })
}

/// Whether the first segment or the plain text at the end already says no, as `Alternative::may_match`
/// does for the parsed glob. It spares most globs of a graph the parser. A closer look is not allowed:
/// a glob that gets past `may_match` costs budget also when it says no.
pub fn cannot_match(pattern: &str, path: &str) -> bool {
    // Other letters may be written in two ways.
    if !pattern.is_ascii() || !path.is_ascii() || pattern.starts_with('!') || pattern.starts_with("./") {
        return false;
    }
    let first = |text| str::split(text, '/').next().unwrap_or("");
    let (head, tail) = (first(pattern), pattern.rsplit(['*', '?', '[', ']', '{', '}', '/']).next().unwrap_or(""));
    !path.ends_with(tail) || (!head.contains(['*', '?', '[', '{']) && head != first(path))
}

/// The finding for a glob that recall refuses. Backslashes have a finding of their own.
pub fn unsafe_glob_finding(trigger_id: &str, trigger: &Trigger) -> Option<Finding> {
    if trigger.kind != TriggerKind::FileGlob || trigger.pattern.contains('\\') {
        return None;
    }
    let reason = parse_glob(&trigger.pattern).err()?;
    let shown = text::slice(&trigger.pattern, 0, 120);
    let message = format!(
        "Trigger \"{trigger_id}\" has a file_glob outside the safe glob subset ({shown}): {reason}. \
         Recall treats it as a non-match. Use only *, **, ?, [...] and {{a,b}}."
    );
    Some(Finding::error("UNSAFE_GLOB_PATTERN", message).trigger(trigger_id))
}

/// Letters in one piece: macOS can hand over a path with the accents apart.
fn composed(text: &str) -> Cow<'_, str> {
    if text.is_ascii() { Cow::Borrowed(text) } else { Cow::Owned(nfc(text)) }
}

impl GlobMatcher {
    fn new(pattern: &str) -> Option<Self> {
        let pattern = composed(pattern).into_owned();
        let parsed = parse_glob(&pattern).ok()?;
        let alternatives = parsed.alternatives.into_iter().map(Alternative::new).collect();
        Some(Self { pattern, negated: parsed.negated, alternatives })
    }

    /// Whether `path` matches. Takes the work off `budget`; when none is left, nothing matches.
    pub fn test(&self, path: &str, budget: Option<&mut WorkBudget>) -> bool {
        let path = composed(path);
        if path == self.pattern {
            return true;
        }
        if path.is_empty() || text::len(&path) > MAX_GLOB_PATH_LENGTH {
            return false;
        }
        let mut likely = self.alternatives.iter().filter(|a| a.may_match(&path)).peekable();
        if likely.peek().is_none() {
            return self.negated;
        }
        let limit = budget.as_ref().map_or(MATCH_WORK_LIMIT, |budget| budget.remaining.min(MATCH_WORK_LIMIT));
        let mut work = WorkBudget { remaining: limit };
        let units: Vec<u16> = path.encode_utf16().collect();
        let segments: Vec<&[u16]> = units.split(|unit| *unit == u16::from(b'/')).collect();
        let hit = likely.any(|alternative| match_segments(&alternative.segments, &segments, &mut work));
        if let Some(budget) = budget {
            budget.remaining -= limit - work.remaining;
        }
        work.remaining > 0 && hit != self.negated
    }
}

impl Alternative {
    fn new(segments: Vec<GlobSegment>) -> Self {
        let head = match segments.first() {
            Some(GlobSegment::Part(part)) => part.literal.as_deref().map(String::from_utf16_lossy),
            _ => None,
        };
        let tokens = if let Some(GlobSegment::Part(part)) = segments.last() { &part.tokens[..] } else { &[] };
        let mut tail: Vec<u16> = tokens.iter().rev().map_while(GlobToken::unit).collect();
        tail.reverse();
        Self { head, tail: String::from_utf16_lossy(&tail), segments }
    }

    fn may_match(&self, path: &str) -> bool {
        path.ends_with(&self.tail)
            && self.head.as_ref().is_none_or(|head| {
                path.strip_prefix(head.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
    }
}
