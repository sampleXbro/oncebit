//! What the numbers mean, when they clearly point to one cause.
use super::RecallStats;
use crate::js::number::to_fixed;
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::matching::reachable_triggers;
use crate::lessons::types::RecallRecord;

const REPEAT_RATE: f64 = 0.25;
const SESSION_COVERAGE: f64 = 0.5;
const NO_MATCH_RATE: f64 = 0.5;
const COMMAND_ONLY_SHARE: f64 = 0.5;

pub fn percent(share: f64) -> String {
    format!("{}%", to_fixed(share * 100.0, 1))
}

pub fn stats_advice(records: &[RecallRecord], graph: &Graph, stats: &RecallStats) -> Vec<String> {
    let mut advice = Vec::new();
    if records.is_empty() {
        return advice;
    }
    // Many repeats and no session ids: hiding repeats never had a chance.
    let with_session = records.iter().filter(|r| r.session.is_some()).count() as f64 / records.len() as f64;
    if stats.repeat_rate > REPEAT_RATE && with_session < SESSION_COVERAGE {
        advice.push(format!(
            "advice: {} of delivered rule-tokens are repeats and {} of recalls carry no session id — session dedup is \
             inert. CLI ritual recalls: pass --session auto; hook/MCP recalls thread a session automatically on current versions.",
            percent(stats.repeat_rate),
            percent(1.0 - with_session)
        ));
    }
    // Most misses are commands, and hardly any lesson has a command trigger.
    let missed: Vec<&RecallRecord> = records.iter().filter(|r| r.total_matches == 0.0).collect();
    let commands = missed.iter().filter(|r| r.has_command && !r.has_file && !r.has_keyword).count() as f64;
    let share = commands / missed.len() as f64;
    if stats.no_match_rate > NO_MATCH_RATE && !missed.is_empty() && share > COMMAND_ONLY_SHARE {
        let count = reachable_triggers(graph, TriggerKind::CommandPattern).count();
        advice.push(format!(
            "advice: {} of no-match recalls are command-only against {count} command_pattern trigger{} — command-shaped \
             lessons are starving. Author --trigger-cmd on lessons about commands (the capture nudge pre-fills one from the failed command).",
            percent(share),
            if count == 1 { "" } else { "s" }
        ));
    }
    advice
}
