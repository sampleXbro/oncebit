//! `oncebit stats`: what recall costs, what was captured, and whether shown lessons helped.
use crate::host::ME;
use super::Call;
use crate::cli::outcome::{Line, Outcome};
use crate::js::Json;
use crate::js::number::{num, to_fixed};
use crate::lessons::error::Result;
use crate::lessons::graph::{place, store::try_load_graph};
use crate::lessons::logs::effectiveness::{INEFFECTIVE_MIN_DELIVERIES, MISS_WINDOW_MS};
use crate::lessons::logs::{capture_log, outcome, recall_log};
use crate::lessons::stats::advice::{percent, stats_advice};
use crate::lessons::stats::capture::{CaptureStats, summarize_capture};
use crate::lessons::stats::effectiveness::{EffectivenessStats, summarize_effectiveness};
use crate::lessons::stats::{RecallStats, summarize_recall};

/// Names the settings file first: hooks of desktop apps never see the variables of a shell.
fn enable_telemetry() -> String {
    format!(
        "(recall/capture telemetry is off — set \"telemetry\": true in {} (hooks started by desktop apps do not inherit shell \
         env vars), or ONCEBIT_TELEMETRY=1 for one terminal or MCP server process.)",
        place::config()
    )
}

fn nothing_yet() -> String {
    format!(
        "(telemetry is ON here, but nothing has been recorded yet — telemetry is written by `{ME} query` recalls and `{ME} add` \
         captures, not by `stats`. Use them for a while, then run stats again.)"
    )
}

fn no_telemetry() -> String {
    format!("(no lessons telemetry yet — recording happens during `{ME} query` recalls and `{ME} add` captures, NOT during `stats`.)")
}

pub fn run(call: &Call) -> Result<Outcome> {
    let root = call.root;
    let graph = try_load_graph(root)?.unwrap_or_default();
    let records = recall_log::read(root);
    let recall = summarize_recall(&records, &graph);
    let capture = summarize_capture(&capture_log::read(root));
    let effect = summarize_effectiveness(&outcome::read(root), &graph);
    let advice = stats_advice(&records, &graph, &recall);
    let logs = [recall_log::exists(root), capture_log::exists(root), outcome::exists(root)];
    let telemetry = recall_log::is_telemetry_enabled(root);

    let mut lines = Vec::new();
    match logs {
        [false, false, false] if telemetry => lines.push(nothing_yet()),
        [false, false, false] => lines.extend([no_telemetry(), enable_telemetry()]),
        [has_recalls, has_captures, has_outcomes] => {
            if has_recalls {
                lines.extend(recall_lines(&recall));
            }
            if has_captures {
                lines.extend(capture_lines(&capture, recall.total_recalls));
            }
            if !has_recalls && !has_captures && !telemetry {
                lines.push(enable_telemetry());
            }
            if has_outcomes {
                lines.extend(effect_lines(&effect));
            }
        }
    }
    let mut lines: Vec<Line> = lines.into_iter().map(Line::Info).collect();
    lines.extend(advice.iter().cloned().map(Line::Warn));
    let data = Json::object([
        ("report", Some(recall.to_json())),
        ("captureReport", Some(capture.to_json())),
        ("effectiveness", Some(effect.to_json())),
        ("advice", Some(Json::strings(&advice))),
        ("hasLog", Some(Json::Bool(logs[0]))),
        ("hasCaptureLog", Some(Json::Bool(logs[1]))),
        ("hasOutcomeLog", Some(Json::Bool(logs[2]))),
        ("telemetryEnabled", Some(Json::Bool(telemetry))),
    ]);
    Ok(Outcome::ok(data, lines))
}

fn recall_lines(stats: &RecallStats) -> Vec<String> {
    let counts: Vec<String> = stats.histogram.iter().map(|(name, count)| format!("{name}={count}")).collect();
    let winner = if stats.recall_cheaper() { "recall cheaper" } else { "preload cheaper" };
    vec![
        format!(
            "recalls: {}   no-match: {}   sessions: {}   bypassed(--all): {}",
            stats.total_recalls, percent(stats.no_match_rate), stats.sessions, stats.bypassed
        ),
        format!("match counts: {}", counts.join("  ")),
        format!("returned tokens: p50={} p90={} max={}", num(stats.tokens_p50), num(stats.tokens_p90), num(stats.tokens_max)),
        format!(
            "break-even (per session): preload {}×{}={} vs mandatory recall={} → {winner} (ratio {})",
            stats.sessions, stats.whole_set_tokens, stats.preload_tokens(), num(stats.mandatory_tokens), to_fixed(stats.ratio(), 2)
        ),
        format!(
            "redundancy: {} of delivered rule-tokens are intra-session repeats (coverage {})",
            percent(stats.repeat_rate), percent(stats.id_coverage)
        ),
        format!(
            "reachability: keyword-only recalls {}, keyword-only-unreachable lessons {}",
            percent(stats.keyword_only_rate), stats.keyword_only_lessons
        ),
    ]
}

fn capture_lines(stats: &CaptureStats, recalls: usize) -> Vec<String> {
    let ratio = if stats.total == 0 { "—".to_string() } else { to_fixed(recalls as f64 / stats.total as f64, 2) };
    let [file, command, keyword] = stats.triggers.map(num);
    vec![
        format!(
            "captures: {}   blocked: {}   new: {}   upsert: {}   new-topics: {}   warned: {}",
            stats.total, stats.blocked, stats.new_lessons, stats.upserts, stats.new_topics, stats.with_warnings
        ),
        format!("capture triggers by kind: file={file}  cmd={command}  kw={keyword}"),
        format!("recall:capture ratio: {ratio} recalls per capture"),
    ]
}

fn effect_lines(stats: &EffectivenessStats) -> Vec<String> {
    let ending = |count: usize, many: &'static str| if count == 1 { "" } else { many };
    vec![
        format!(
            "effectiveness (coarse): {} deliveries of {} lesson{}, held {} — {} miss{} from {} distinct failing action{} (a failure \
             the lesson's own triggers match, within {} min in the same session — a weak upper bound, not proof)",
            stats.deliveries, stats.lessons_delivered, ending(stats.lessons_delivered, "s"), percent(stats.held_rate),
            stats.misses, ending(stats.misses, "es"), stats.failing_actions, ending(stats.failing_actions, "s"), MISS_WINDOW_MS / 60_000
        ),
        format!(
            "  {} ineffective (delivered ≥{INEFFECTIVE_MIN_DELIVERIES}×, missed every time), {} failures observed — run \
             `{ME} validate` for the actionable list",
            stats.ineffective_lessons, stats.failures_observed
        ),
    ]
}
