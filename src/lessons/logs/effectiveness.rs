//! Did a shown lesson prevent the repeat? A delivery is a miss only when a failure follows it in the
//! same session, soon, on an action that this lesson's own triggers match. No miss is not a proof
//! that the lesson helped. Ranking, `validate` and `stats` all use this one count.
use crate::js::{date, text};
use crate::lessons::graph::{Graph, Lesson};
use crate::lessons::matching::action::ActionMatcher;
use crate::lessons::types::{Outcome, OutcomeEvent};
use std::collections::HashMap;

/// Fewer deliveries are too little evidence to judge a lesson.
pub const INEFFECTIVE_MIN_DELIVERIES: usize = 3;
/// A later failure is not blamed on the delivery.
pub const MISS_WINDOW_MS: i64 = 30 * 60 * 1000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonOutcome {
    pub delivered: usize,
    pub missed: usize,
    /// The different actions behind the misses, sorted.
    pub failing_actions: Vec<String>,
}

struct Failure<'e> {
    index: usize,
    at: i64,
    context_key: &'e str,
}

/// Failures with a session and a real date, by session, in log order.
fn failures_by_session(events: &[OutcomeEvent]) -> HashMap<&str, Vec<Failure<'_>>> {
    let mut out: HashMap<&str, Vec<Failure>> = HashMap::new();
    for (index, event) in events.iter().enumerate() {
        if let (Outcome::Failure { .. }, Some(session), Some(at)) = (&event.what, &event.session, date::parse(&event.ts)) {
            out.entry(session).or_default().push(Failure { index, at, context_key: &event.context_key });
        }
    }
    out
}

/// The outcome of every lesson that was delivered at least once.
pub fn effectiveness(events: &[OutcomeEvent], graph: &Graph) -> HashMap<String, LessonOutcome> {
    let failures = failures_by_session(events);
    let mut matcher = ActionMatcher::new(graph);
    let mut out: HashMap<String, LessonOutcome> = HashMap::new();
    for (index, event) in events.iter().enumerate() {
        let Outcome::Delivered { lesson_id, .. } = &event.what else { continue };
        let entry = out.entry(lesson_id.clone()).or_default();
        entry.delivered += 1;
        let later = event.session.as_deref().and_then(|session| failures.get(session));
        let (Some(later), Some(at)) = (later, date::parse(&event.ts)) else { continue };
        let blamed = later.iter().find(|failure| {
            failure.index > index
                && (0..=MISS_WINDOW_MS).contains(&(failure.at - at))
                && matcher.matches(lesson_id, failure.context_key)
        });
        if let Some(failure) = blamed {
            entry.missed += 1;
            if !entry.failing_actions.iter().any(|key| key == failure.context_key) {
                entry.failing_actions.push(failure.context_key.to_string());
            }
        }
    }
    out.values_mut().for_each(|outcome| text::sort(&mut outcome.failing_actions));
    out
}

/// 1: no delivery was a miss, 0: every one was. A lesson that was never delivered is neutral.
pub fn effectiveness_score(delivered: usize, missed: usize) -> f64 {
    if delivered == 0 { 1.0 } else { 1.0 - missed as f64 / delivered as f64 }
}

/// Shown often enough to judge, missed every time, and still active.
pub fn is_ineffective(outcome: &LessonOutcome, lesson: Option<&Lesson>) -> bool {
    outcome.delivered >= INEFFECTIVE_MIN_DELIVERIES
        && outcome.missed == outcome.delivered
        && lesson.is_some_and(Lesson::is_active)
}

/// Scores for ranking. A lesson with few deliveries has none, which counts as neutral.
pub fn effectiveness_scores(events: &[OutcomeEvent], graph: &Graph) -> HashMap<String, f64> {
    let judged = effectiveness(events, graph).into_iter().filter(|(_, o)| o.delivered >= INEFFECTIVE_MIN_DELIVERIES);
    judged.map(|(id, o)| (id, effectiveness_score(o.delivered, o.missed))).collect()
}
