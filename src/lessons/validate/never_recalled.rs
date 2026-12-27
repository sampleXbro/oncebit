//! Lessons whose triggers matched what was done, but which were never shown: others outrank them.
use crate::host::ME;
use crate::js::{date, text};
use crate::lessons::finding::Finding;
use crate::lessons::graph::Graph;
use crate::lessons::matching::action::ActionMatcher;
use crate::lessons::types::RecallRecord;
use std::collections::HashSet;

/// A shorter log cannot say "never".
pub const UNUSED_MIN_RECALLS: usize = 500;
/// How many ids the message names; the finding holds all of them.
const UNUSED_NAMED_IDS: usize = 8;

/// One finding for all of them, so that they cannot flood the output. A lesson about files that nobody
/// touched is not reported, and neither is one that is younger than the log.
pub fn never_recalled(records: &[RecallRecord], graph: &Graph) -> Option<Finding> {
    if records.len() < UNUSED_MIN_RECALLS {
        return None;
    }
    let start = records.iter().filter_map(|record| date::parse(&record.ts)).min()?;
    let shown: HashSet<&str> = records.iter().flat_map(|r| r.lesson_ids.iter().flatten()).map(String::as_str).collect();
    let mut known = HashSet::new();
    let keys = records.iter().filter_map(|record| record.context_key.as_deref());
    let actions: Vec<&str> = keys.filter(|key| *key != "none" && known.insert(*key)).collect();
    let mut matcher = ActionMatcher::new(graph);
    let old = |created: &str| date::parse(created).is_some_and(|at| at < start);
    let mut ids: Vec<String> = graph
        .lessons
        .iter()
        .filter(|(id, l)| l.is_active() && !l.always && old(&l.created_at) && !shown.contains(id))
        .filter(|(id, _)| actions.iter().any(|key| matcher.matches(id, key)))
        .map(|(id, _)| id.to_string())
        .collect();
    if ids.is_empty() {
        return None;
    }
    text::sort(&mut ids);
    let named = ids[..ids.len().min(UNUSED_NAMED_IDS)].join(", ");
    let more = ids.len().saturating_sub(UNUSED_NAMED_IDS);
    let more = if more > 0 { format!(" (+{more} more)") } else { String::new() };
    let message = format!(
        "{} active lesson(s) matched actions touched in the last {} recalls (since {}) but were never delivered: {named}{more}. \
         Other lessons outrank them under the recall caps — review each with `{ME} show <id>`: sharpen the rule or \
         narrow the trigger.",
        ids.len(),
        records.len(),
        date::iso(start).split('T').next().unwrap_or_default()
    );
    Some(Finding::warning("NEVER_RECALLED", message).lessons(ids))
}
