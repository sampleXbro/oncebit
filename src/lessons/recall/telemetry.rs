//! One row in the recall log for each recall, when the project asked for that log.
use crate::lessons::command::context_key::context_key;
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::logs::recall_log::{append, is_telemetry_enabled, session_id};
use crate::lessons::matching::matched_triggers;
use crate::lessons::ranking::est_tokens;
use crate::lessons::types::{KindCounts, Matched, Query, Ranked, RecallRecord};
use crate::sys::env::now_iso;

/// What a recall found and what it returned.
pub struct Recalled<'a> {
    pub matches: &'a [Matched<'a>],
    pub lessons: &'a [Ranked],
    /// Matches by wording, not by a trigger.
    pub lexical: usize,
    pub bypassed: bool,
    pub session: Option<&'a str>,
}

pub fn record_recall(root: &str, graph: &Graph, query: &Query, recalled: &Recalled) {
    if !is_telemetry_enabled(root) {
        return;
    }
    let hits = matched_triggers(graph, query);
    let via = |kind: TriggerKind| {
        let hit = |id: &String| hits.contains(id.as_str()) && graph.triggers.get(id).is_some_and(|t| t.kind == kind);
        recalled.matches.iter().filter(|matched| matched.lesson.triggers.iter().any(hit)).count() as f64
    };
    append(root, &RecallRecord {
        ts: now_iso(),
        has_file: query.file.is_some(),
        has_command: query.command.is_some(),
        has_keyword: query.keyword.is_some(),
        total_matches: recalled.matches.len() as f64,
        returned_count: recalled.lessons.len() as f64,
        returned_tokens: recalled.lessons.iter().map(|ranked| est_tokens(&ranked.lesson.rule)).sum::<usize>() as f64,
        truncated: recalled.matches.len() > recalled.lessons.len(),
        context_key: Some(context_key(query.file.as_deref(), query.command.as_deref(), root)),
        matched_by_kind: KindCounts {
            file: via(TriggerKind::FileGlob),
            command: via(TriggerKind::CommandPattern),
            keyword: via(TriggerKind::Keyword),
            text: Some(recalled.lexical as f64),
        },
        session: recalled.session.map(str::to_string).or_else(session_id),
        lesson_ids: Some(recalled.lessons.iter().map(|ranked| ranked.id.clone()).collect()),
        bypassed: Some(recalled.bypassed),
    });
}
