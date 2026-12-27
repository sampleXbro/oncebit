//! The order in which matching lessons are shown.
pub mod lexical;
pub mod signals;

use super::graph::Graph;
use super::matching::newest_first;
use super::text::terms::{Corpus, bm25, query_terms};
use super::types::{Matched, Query, RankReason, Ranked};
use crate::js::text;
use signals::{topic_coherence, trigger_specificity};
use std::collections::HashMap;

/// How many lessons one recall returns unless the project or the caller says otherwise.
pub const DEFAULT_RECALL_LIMIT: usize = 10;
/// How many estimated tokens their rules may cost together.
pub const DEFAULT_RECALL_MAX_TOKENS: usize = 1200;

/// Dampens the lead of the first ranks.
const RRF_K: f64 = 60.0;
/// The highest, because which trigger matched, and how exactly, is the best evidence. A weight scales a rank
/// position, so it sets no strict order: several broad rules of one topic can still come before an exact path.
/// The hook has few places, so it lifts the rule that names the file (see `hook/exact.rs`).
const SPECIFICITY_WEIGHT: f64 = 5.0;
const TOPIC_COHERENCE_WEIGHT: f64 = 2.0;
const BM25_WEIGHT: f64 = 1.0;
const EFFECTIVENESS_WEIGHT: f64 = 1.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct RankOptions<'a> {
    pub limit: Option<usize>,
    /// How many estimated tokens the rules may cost together.
    pub max_tokens: Option<usize>,
    /// How well each lesson worked so far, from 0 to 1. One without a score counts as 1.
    pub effectiveness: Option<&'a HashMap<String, f64>>,
    /// The word counts of the graph, when several queries share them. They must hold the terms of this query.
    pub corpus: Option<&'a Corpus<'a>>,
}

/// About four characters make one token.
pub fn est_tokens(rule: &str) -> usize {
    text::len(rule).div_ceil(4)
}

/// How many of the first items fit the budget together. The first one always does: a rule that is too long
/// is better than no answer.
pub fn within_token_budget<T>(items: &[T], budget: usize, rule: impl Fn(&T) -> &str) -> usize {
    let mut used: usize = 0;
    let too_much = items.iter().enumerate().position(|(at, item)| {
        used = used.saturating_add(est_tokens(rule(item)));
        at > 0 && used > budget
    });
    too_much.unwrap_or(items.len())
}

/// The matches, the most relevant first, within the limits. Of equal ones the newest comes first.
pub fn rank_lessons(graph: &Graph, query: &Query, matches: &[Matched], options: &RankOptions) -> Vec<Ranked> {
    if matches.is_empty() {
        return Vec::new();
    }
    let reasons = match options.corpus {
        Some(corpus) => reasons(graph, query, matches, corpus),
        None => reasons(graph, query, matches, &Corpus::new(graph, query_terms(query))),
    };
    let scores = scores(matches, &reasons, options.effectiveness);
    let mut rows: Vec<_> = matches.iter().zip(scores).zip(reasons).collect();
    rows.sort_by(|((a, a_score), _), ((b, b_score), _)| b_score.total_cmp(a_score).then_with(|| newest_first(a, b)));
    if let Some(limit) = options.limit {
        rows.truncate(limit);
    }
    if let Some(budget) = options.max_tokens {
        rows.truncate(within_token_budget(&rows, budget, |((matched, _), _)| &matched.lesson.rule));
    }
    let ranked = |((matched, score), reason): ((&Matched, f64), RankReason)| Ranked {
        id: matched.id.to_string(),
        lesson: matched.lesson.clone(),
        score,
        reason,
    };
    rows.into_iter().map(ranked).collect()
}

/// What speaks for each match.
fn reasons(graph: &Graph, query: &Query, matches: &[Matched], corpus: &Corpus) -> Vec<RankReason> {
    let terms = query_terms(query);
    let hits = trigger_specificity(graph, query);
    let reason = |(matched, topic_coherence): (&Matched, f64)| {
        let own = matched.lesson.triggers.iter().filter(|id| hits.contains_key(id.as_str()));
        let matched_triggers: Vec<String> = own.cloned().collect();
        RankReason {
            bm25: bm25(&terms, &matched.lesson.rule, corpus),
            specificity: matched_triggers.iter().filter_map(|id| hits.get(id.as_str())).copied().fold(0.0, f64::max),
            topic_coherence,
            lexical: matched.lexical,
            matched_triggers,
        }
    };
    matches.iter().zip(topic_coherence(matches)).map(reason).collect()
}

/// Each signal orders the matches on its own, and a score adds up the weighted ranks (reciprocal rank fusion).
fn scores(matches: &[Matched], reasons: &[RankReason], known: Option<&HashMap<String, f64>>) -> Vec<f64> {
    let effectiveness = |matched: &Matched| known.and_then(|known| known.get(matched.id)).copied().unwrap_or(1.0);
    let signals: [(f64, Vec<f64>); 4] = [
        (SPECIFICITY_WEIGHT, reasons.iter().map(|reason| reason.specificity).collect()),
        (TOPIC_COHERENCE_WEIGHT, reasons.iter().map(|reason| reason.topic_coherence).collect()),
        (BM25_WEIGHT, reasons.iter().map(|reason| reason.bm25).collect()),
        (EFFECTIVENESS_WEIGHT, matches.iter().map(effectiveness).collect()),
    ];
    let mut scores = vec![0.0; matches.len()];
    for (weight, values) in signals {
        for (score, rank) in scores.iter_mut().zip(ranks(&values)) {
            *score += weight / (RRF_K + rank);
        }
    }
    scores
}

/// The rank of each value, the largest first. Equal values share a rank (1, 1, 3, …), so a signal that sees no
/// difference makes none.
fn ranks(values: &[f64]) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    values.iter().map(|value| 1.0 + sorted.partition_point(|other| other > value) as f64).collect()
}
