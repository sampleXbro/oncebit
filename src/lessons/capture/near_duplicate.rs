//! Finds an active lesson that a new one only rewords. Recall would show both.
use super::add::Warning;
use crate::js::number::round;
use crate::lessons::graph::Graph;
use crate::lessons::text::terms::tokenize;
use std::collections::HashSet;

/// The share of common words from which two rules count as the same advice.
pub const NEAR_DUPLICATE_THRESHOLD: f64 = 0.6;

/// Names the most similar lesson, and the first one of several that are equally similar.
pub fn near_duplicate_warning(graph: &Graph, lesson_id: &str) -> Option<Warning> {
    let words = |rule: &str| -> HashSet<String> { tokenize(rule).into_iter().collect() };
    let subject = words(&graph.lessons.get(lesson_id)?.rule);
    let mut best: Option<(&str, f64)> = None;
    for (id, other) in graph.lessons.iter().filter(|(id, other)| *id != lesson_id && other.is_active()) {
        let score = jaccard(&subject, &words(&other.rule));
        if score >= NEAR_DUPLICATE_THRESHOLD && best.is_none_or(|(_, top)| score > top) {
            best = Some((id, score));
        }
    }
    let (other, score) = best?;
    let message = format!(
        "Lesson \"{lesson_id}\" closely resembles active lesson \"{other}\" (~{}% token overlap); consider updating \
         \"{other}\" instead of adding a paraphrase (recall would surface both).",
        round(score * 100.0)
    );
    Some(Warning { code: "NEAR_DUPLICATE_LESSON", message })
}

/// NaN for two rules without words, which is above no threshold.
fn jaccard(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    let common = a.intersection(b).count();
    common as f64 / (a.len() + b.len() - common) as f64
}
