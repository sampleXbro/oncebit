//! Findings that come from the local logs. They only ask for a review, so they are never part of the
//! check that decides whether a write is allowed.
use super::never_recalled::never_recalled;
use crate::js::{Map, text};
use crate::lessons::finding::Finding;
use crate::lessons::graph::Graph;
use crate::lessons::logs::effectiveness::{MISS_WINDOW_MS, effectiveness, is_ineffective};
use crate::lessons::logs::{outcome, recall_log};
use crate::lessons::matching::{action::query_from_context_key, query_lessons};
use crate::lessons::types::{Outcome, OutcomeEvent};

/// Fewer failures of one action are no reason to ask for a lesson.
const UNCOVERED_MIN_FAILURES: usize = 2;

pub fn health_findings(root: &str, graph: &Graph) -> Vec<Finding> {
    let events = outcome::read(root);
    let mut findings = ineffective(&events, graph);
    findings.extend(uncovered(&events, graph));
    findings.extend(never_recalled(&recall_log::read(root), graph));
    findings
}

fn ineffective(events: &[OutcomeEvent], graph: &Graph) -> Vec<Finding> {
    let mut outcomes: Vec<_> = effectiveness(events, graph).into_iter().collect();
    outcomes.retain(|(id, outcome)| is_ineffective(outcome, graph.lessons.get(id)));
    outcomes.sort_by(|a, b| text::cmp(&a.0, &b.0));
    let minutes = MISS_WINDOW_MS / 60_000;
    let finding = |(id, outcome): &(String, _)| {
        let outcome: &crate::lessons::logs::effectiveness::LessonOutcome = outcome;
        let actions = outcome.failing_actions.len();
        let plural = if actions == 1 { "" } else { "s" };
        let message = format!(
            "Delivered {}× and each time an action its own triggers match failed within {minutes} min in the same session \
             ({actions} distinct failing action{plural}). The rule may be wrong, too vague, or mis-triggered — review this \
             lesson: oncebit lessons show {id}",
            outcome.delivered
        );
        Finding::warning("INEFFECTIVE_LESSON", message).lesson(id)
    };
    outcomes.iter().map(finding).collect()
}

/// Files that failed again and again without any lesson about them. The key of a command holds only its
/// class, so nobody can tell from the log whether a pattern matches the full command: those are left out.
fn uncovered(events: &[OutcomeEvent], graph: &Graph) -> Vec<Finding> {
    let mut failures: Map<usize> = Map::new();
    for event in events.iter().filter(|event| matches!(event.what, Outcome::Failure { .. })) {
        match failures.get_mut(&event.context_key) {
            Some(count) => *count += 1,
            None => drop(failures.insert(event.context_key.as_str(), 1)),
        }
    }
    let mut repeated: Vec<(String, usize)> = failures.into_iter().filter(|(_, n)| *n >= UNCOVERED_MIN_FAILURES).collect();
    repeated.sort_by(|a, b| text::cmp(&a.0, &b.0));
    let open = |key: &str| {
        let query = query_from_context_key(key).filter(|query| query.file.is_some());
        query.is_some_and(|query| query_lessons(graph, &query).is_empty())
    };
    let message = |count, key| {
        format!("Failed {count}× at {key} with no lesson to prevent it — capture one: oncebit lessons add")
    };
    let findings = repeated.iter().filter(|(key, _)| open(key));
    findings.map(|(key, count)| Finding::warning("UNCOVERED_FAILURE", message(count, key))).collect()
}
