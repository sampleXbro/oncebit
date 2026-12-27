//! The log of what happened: lessons that were shown for an action, and actions that failed. It is
//! on by default, because it is how a repeated failure is noticed. It holds action keys and one
//! short, masked line of each error. Words of the error can stay in it, so it is local and ignored by Git.
use super::LogFile;
use super::effectiveness::effectiveness_scores;
use super::outcome_log::OutcomeLog;
use super::recall_log::{is_outcome_log_enabled, session_id};
use crate::js::date;
use crate::lessons::graph::Graph;
use crate::lessons::types::{Outcome, OutcomeEvent};
use crate::sys::env::{now_iso, now_ms};
use std::collections::{HashMap, HashSet};

const LOG: LogFile = LogFile("outcome-log.jsonl");

/// An older failure says nothing about a retry now.
pub const RECURRENCE_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;

fn record(root: &str, context_key: &str, session: Option<&str>, outcomes: impl IntoIterator<Item = Outcome>) {
    if !is_outcome_log_enabled(root) {
        return;
    }
    let session = session.map(str::to_string).or_else(session_id);
    let ts = now_iso();
    let event = |what| OutcomeEvent { ts: ts.clone(), context_key: context_key.to_string(), session: session.clone(), what };
    LOG.append(root, &outcomes.into_iter().map(|what| event(what).to_json()).collect::<Vec<_>>());
}

/// These lessons were shown for an action, the most relevant one first. Without a `session` the
/// exported id is used.
pub fn record_delivered(root: &str, lesson_ids: &[String], context_key: &str, session: Option<&str>) {
    let shown = lesson_ids.iter().enumerate();
    let shown = shown.map(|(rank, id)| Outcome::Delivered { lesson_id: id.clone(), rank: Some(rank as f64) });
    record(root, context_key, session, shown);
}

pub fn record_failure(root: &str, context_key: &str, error_class: Option<&str>, session: Option<&str>) {
    record(root, context_key, session, [Outcome::Failure { error_class: error_class.map(str::to_string) }]);
}

pub fn exists(root: &str) -> bool {
    LOG.exists(root)
}

/// Every event, for reports. A hook asks [`OutcomeLog`] for the few that it needs.
pub fn read(root: &str) -> Vec<OutcomeEvent> {
    LOG.read(root, OutcomeEvent::read)
}

pub(super) fn read_text(root: &str) -> String {
    LOG.read_text(root)
}

/// The latest error class of an action, and how often that class came up in the last day.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecurringFailure {
    /// `None` when no failure came with an error text.
    pub error_class: Option<String>,
    pub same_class_count: usize,
}

/// An action key is coarse (`cat x` and `cat y` share one), so failures are counted per error class:
/// six different errors are not one problem that came back six times. The events hold every failure of the action.
pub fn recurring_failure(events: &[OutcomeEvent], context_key: &str) -> RecurringFailure {
    let now = now_ms();
    let recent = |event: &OutcomeEvent| date::parse(&event.ts).is_some_and(|at| now - at <= RECURRENCE_WINDOW_MS);
    let events = events.iter().filter(|event| event.context_key == context_key && recent(event));
    let classes: Vec<&str> = events
        .filter_map(|event| match &event.what {
            Outcome::Failure { error_class } => error_class.as_deref(),
            Outcome::Delivered { .. } => None,
        })
        .collect();
    let latest = classes.last().copied();
    RecurringFailure {
        same_class_count: classes.iter().filter(|class| Some(**class) == latest).count(),
        error_class: latest.map(str::to_string),
    }
}

/// Ranking scores for these lessons. Empty, which means no lesson is preferred, until the log has
/// both deliveries and failures.
pub fn load_effectiveness(log: &OutcomeLog, graph: &Graph, lesson_ids: &HashSet<&str>) -> HashMap<String, f64> {
    effectiveness_scores(&log.judging(lesson_ids), graph)
}
