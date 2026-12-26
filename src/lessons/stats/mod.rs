//! Summaries of the local logs: what recall costs, and whether it reaches anyone.
pub mod advice;
pub mod capture;
pub mod effectiveness;

use crate::js::{Json, date};
use crate::lessons::graph::{Graph, Lesson, TriggerKind};
use crate::lessons::ranking::est_tokens;
use crate::lessons::types::RecallRecord;
use std::collections::{HashMap, HashSet};

/// Records without a session id belong to a new session after this pause.
const SESSION_GAP_MS: i64 = 30 * 60 * 1000;

#[derive(Clone, Debug, PartialEq)]
pub struct RecallStats {
    pub total_recalls: usize,
    pub no_match_rate: f64,
    pub histogram: [(&'static str, usize); 5],
    pub tokens_p50: f64,
    pub tokens_p90: f64,
    pub tokens_max: f64,
    /// All returned tokens, `--all` dumps included.
    pub cumulative_tokens: f64,
    /// What loading every active rule once would cost.
    pub whole_set_tokens: usize,
    pub bypassed: usize,
    pub sessions: usize,
    /// Without the `--all` dumps, which nobody has to run.
    pub mandatory_tokens: f64,
    /// Share of delivered rule tokens that repeat a rule of the same session.
    pub repeat_rate: f64,
    /// Share of recalls that recorded their lesson ids.
    pub id_coverage: f64,
    pub keyword_only_rate: f64,
    pub keyword_only_lessons: usize,
}

/// `part / whole`, or 0 without a whole.
fn share(part: f64, whole: f64) -> f64 {
    if whole == 0.0 { 0.0 } else { part / whole }
}

fn percentile(sorted: &[f64], percent: f64) -> f64 {
    let at = (percent / 100.0 * sorted.len() as f64) as usize;
    sorted.get(at.min(sorted.len().saturating_sub(1))).copied().unwrap_or(0.0)
}

/// The number of the session each record belongs to, in log order.
fn session_numbers(records: &[RecallRecord]) -> Vec<usize> {
    let starts = |pair: &[RecallRecord]| {
        let (before, now) = (&pair[0], &pair[1]);
        if now.session.is_some() || before.session.is_some() {
            return now.session != before.session;
        }
        matches!((date::parse(&now.ts), date::parse(&before.ts)), (Some(now), Some(before)) if now - before > SESSION_GAP_MS)
    };
    let mut number = 0;
    let rest = records.windows(2).map(|pair| {
        number += usize::from(starts(pair));
        number
    });
    records.first().map(|_| 0).into_iter().chain(rest).collect()
}

/// Rule tokens delivered with ids, and the part that repeats a rule of the same session.
fn repeats(records: &[RecallRecord], sessions: &[usize], graph: &Graph) -> (usize, usize) {
    let mut seen: HashMap<usize, HashSet<&str>> = HashMap::new();
    let (mut all, mut repeated) = (0, 0);
    for (record, session) in records.iter().zip(sessions) {
        let Some(ids) = &record.lesson_ids else { continue };
        let known = seen.entry(*session).or_default();
        for id in ids {
            let tokens = graph.lessons.get(id).map_or(0, |lesson| est_tokens(&lesson.rule));
            all += tokens;
            repeated += if known.insert(id) { 0 } else { tokens };
        }
    }
    (all, repeated)
}

fn is_keyword_only(graph: &Graph, lesson: &Lesson) -> bool {
    let keyword = |id: &String| graph.triggers.get(id).is_some_and(|trigger| trigger.kind == TriggerKind::Keyword);
    !lesson.triggers.is_empty() && lesson.triggers.iter().all(keyword)
}

pub fn summarize_recall(records: &[RecallRecord], graph: &Graph) -> RecallStats {
    let count = |test: &dyn Fn(&RecallRecord) -> bool| records.iter().filter(|r| test(r)).count();
    let total = records.len() as f64;
    let mut tokens: Vec<f64> = records.iter().map(|r| r.returned_tokens).collect();
    let cumulative_tokens = tokens.iter().fold(0.0, |sum, n| sum + n);
    let mandatory_tokens = records.iter().filter(|r| r.bypassed != Some(true)).fold(0.0, |sum, r| sum + r.returned_tokens);
    tokens.sort_by(f64::total_cmp);

    let active: Vec<&Lesson> = graph.lessons.iter().map(|(_, lesson)| lesson).filter(|l| l.is_active()).collect();
    let sessions = session_numbers(records);
    let (delivered, repeated) = repeats(records, &sessions, graph);
    let matched = count(&|r| r.total_matches > 0.0);
    let keyword_only = count(&|r| {
        let kinds = &r.matched_by_kind;
        r.total_matches > 0.0 && kinds.keyword > 0.0 && kinds.file == 0.0 && kinds.command == 0.0
    });
    let between = |low: f64, high: f64| count(&|r| (low..=high).contains(&r.total_matches));
    RecallStats {
        total_recalls: records.len(),
        no_match_rate: share(count(&|r| r.total_matches == 0.0) as f64, total),
        histogram: [
            ("0", between(0.0, 0.0)),
            ("1", between(1.0, 1.0)),
            ("2-3", between(2.0, 3.0)),
            ("4-9", between(4.0, 9.0)),
            ("10+", between(10.0, f64::INFINITY)),
        ],
        tokens_p50: percentile(&tokens, 50.0),
        tokens_p90: percentile(&tokens, 90.0),
        tokens_max: tokens.last().copied().unwrap_or(0.0),
        cumulative_tokens,
        whole_set_tokens: active.iter().map(|lesson| est_tokens(&lesson.rule)).sum(),
        bypassed: count(&|r| r.bypassed == Some(true)),
        sessions: sessions.last().map_or(0, |last| last + 1),
        mandatory_tokens,
        repeat_rate: share(repeated as f64, delivered as f64),
        id_coverage: share(count(&|r| r.lesson_ids.is_some()) as f64, total),
        keyword_only_rate: share(keyword_only as f64, matched as f64),
        keyword_only_lessons: active.iter().filter(|lesson| is_keyword_only(graph, lesson)).count(),
    }
}

impl RecallStats {
    /// What loading every active rule at the start of each session would have cost.
    pub fn preload_tokens(&self) -> usize {
        self.whole_set_tokens * self.sessions
    }

    /// Preload against recall; above 1 recall is cheaper.
    pub fn ratio(&self) -> f64 {
        share(self.preload_tokens() as f64, self.mandatory_tokens)
    }

    pub fn recall_cheaper(&self) -> bool {
        self.mandatory_tokens < self.preload_tokens() as f64
    }

    pub fn to_json(&self) -> Json {
        let object = |fields: &[(&str, Json)]| Json::object(fields.iter().map(|(key, value)| (*key, Some(value.clone()))));
        let bucket = |(name, count): &(&str, usize)| object(&[("bucket", Json::from(*name)), ("count", Json::from(*count))]);
        object(&[
            ("totalRecalls", Json::from(self.total_recalls)),
            ("noMatchRate", Json::Num(self.no_match_rate)),
            ("matchCountHistogram", Json::Arr(self.histogram.iter().map(bucket).collect())),
            ("returnedTokens", object(&[("p50", Json::Num(self.tokens_p50)), ("p90", Json::Num(self.tokens_p90)), ("max", Json::Num(self.tokens_max))])),
            ("cumulativeRecallTokens", Json::Num(self.cumulative_tokens)),
            ("wholeActiveSetTokens", Json::from(self.whole_set_tokens)),
            ("bypassedRecalls", Json::from(self.bypassed)),
            ("preloadBreakEven", object(&[
                ("sessions", Json::from(self.sessions)),
                ("preloadTokens", Json::from(self.preload_tokens())),
                ("mandatoryRecallTokens", Json::Num(self.mandatory_tokens)),
                ("recallCheaper", Json::Bool(self.recall_cheaper())),
                ("ratio", Json::Num(self.ratio())),
            ])),
            ("redundancy", object(&[("rate", Json::Num(self.repeat_rate)), ("coverage", Json::Num(self.id_coverage))])),
            ("reachability", object(&[
                ("keywordOnlyRecallRate", Json::Num(self.keyword_only_rate)),
                ("keywordOnlyUnreachableLessons", Json::from(self.keyword_only_lessons)),
            ])),
        ])
    }
}
