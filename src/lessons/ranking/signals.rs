//! What the graph says about a match, apart from the wording of its rule.
use crate::lessons::glob::breadth::glob_narrowness;
use crate::lessons::graph::{Graph, Trigger, TriggerKind};
use crate::lessons::matching::matched_triggers;
use crate::lessons::types::{Matched, Query};
use std::collections::HashMap;

/// A keyword can match a path by chance: `lessons recall` is in `src/lessons/recall.ts`. That says less
/// than a glob written for the path, and more than one for the whole repository.
const KEYWORD_NARROWNESS: f64 = 0.4;

/// How many active lessons use each trigger. A lesson that names one twice counts twice.
pub fn build_fanout(graph: &Graph) -> HashMap<&str, usize> {
    let mut fanout = HashMap::new();
    for id in graph.lessons.values().filter(|lesson| lesson.is_active()).flat_map(|lesson| &lesson.triggers) {
        *fanout.entry(id.as_str()).or_default() += 1;
    }
    fanout
}

/// How exactly a trigger names its action, from 0 to 1. Command patterns are written about the command, so
/// they all count as exact. A keyword can match a word of the command by chance.
pub fn narrowness(trigger: &Trigger) -> f64 {
    match trigger.kind {
        TriggerKind::FileGlob => glob_narrowness(&trigger.pattern),
        TriggerKind::Keyword => KEYWORD_NARROWNESS,
        TriggerKind::CommandPattern => 1.0,
    }
}

/// The triggers that match, each with its specificity: a narrow one that few lessons share says most.
pub(super) fn trigger_specificity<'g>(graph: &'g Graph, query: &Query) -> HashMap<&'g str, f64> {
    let fanout = build_fanout(graph);
    let specificity = |id: &str| Some(narrowness(graph.triggers.get(id)?) / *fanout.get(id)? as f64);
    matched_triggers(graph, query).into_iter().filter_map(|id| Some((id, specificity(id)?))).collect()
}

/// For each match, how many matches share its largest topic. A query is most likely about the topic that it
/// reaches most often. The whole graph does not count, or a large topic would always win.
pub(super) fn topic_coherence(matches: &[Matched]) -> Vec<f64> {
    let mut sizes: HashMap<&str, usize> = HashMap::new();
    for topic in matches.iter().flat_map(|matched| &matched.lesson.topics) {
        *sizes.entry(topic).or_default() += 1;
    }
    let largest = |matched: &Matched| matched.lesson.topics.iter().filter_map(|topic| sizes.get(topic.as_str())).max();
    matches.iter().map(|matched| largest(matched).copied().unwrap_or_default() as f64).collect()
}
