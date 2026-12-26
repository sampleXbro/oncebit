//! Most shell commands match no lesson. A small file in the temp folder holds every pattern a command
//! can reach, with the time and size of the graph file it came from. When it proves that nothing
//! matches, the hook does not read the graph. Whatever is unsure goes the full way, so the worst case
//! is a slower recall, never a missed lesson.
use super::store::root_hash;
use crate::js::{Json, parse_json, to_json};
use crate::lessons::graph::{Graph, TriggerKind, paths::graph_file_path};
use crate::lessons::logs::recall_log::{append, session_id};
use crate::lessons::matching::{command_could_match, reachable_triggers};
use crate::lessons::types::RecallRecord;
use crate::sys::{env, fs, path::join};
use std::time::UNIX_EPOCH;

/// Tells one state of the graph file from another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphStamp {
    mtime_ms: f64,
    size: f64,
}

struct Patterns {
    stamp: GraphStamp,
    commands: Vec<String>,
    keywords: Vec<String>,
}

/// The file is shared with AgentsMesh.
fn cache_path(root: &str) -> String {
    join(&env::temp_dir(), &format!("agentsmesh-lessons-cmdidx/{}.json", root_hash(root)))
}

/// The state of the graph file right now. Take it before you read the graph: a write between the two
/// would otherwise give old patterns a new stamp.
pub fn current_stamp(root: &str) -> Option<GraphStamp> {
    let meta = std::fs::metadata(graph_file_path(root)).ok()?;
    let at = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    // The same sum as in Node.js, so that both programs write equal stamps.
    let mtime_ms = at.as_secs() as f64 * 1000.0 + f64::from(at.subsec_nanos()) / 1_000_000.0;
    Some(GraphStamp { mtime_ms, size: meta.len() as f64 })
}

fn read_cache(path: &str) -> Option<Patterns> {
    let cache = parse_json(&fs::read_text(path).ok()?).ok()?;
    let number = |key: &str| cache.get("stamp")?.get(key)?.as_num();
    let list = |key: &str| -> Option<Vec<String>> { cache.get(key)?.as_arr()?.iter().map(|p| p.as_str().map(str::to_string)).collect() };
    Some(Patterns {
        stamp: GraphStamp { mtime_ms: number("mtimeMs")?, size: number("size")? },
        commands: list("commandPatterns")?,
        keywords: list("keywordPatterns")?,
    })
}

/// Store the patterns of a graph that was read after `before` was taken. A graph file that changed
/// since then is left for the next recall. Failures do not matter.
pub fn refresh(root: &str, graph: &Graph, before: Option<GraphStamp>) {
    let Some(stamp) = before.filter(|_| current_stamp(root) == before) else { return };
    let path = cache_path(root);
    if read_cache(&path).is_some_and(|cache| cache.stamp == stamp) {
        return;
    }
    let patterns = |kind: TriggerKind| Some(Json::strings(reachable_triggers(graph, kind).map(|trigger| &trigger.pattern)));
    let stamp = [("mtimeMs", Some(Json::Num(stamp.mtime_ms))), ("size", Some(Json::Num(stamp.size)))];
    let cache = Json::object([
        ("stamp", Some(Json::object(stamp))),
        ("commandPatterns", patterns(TriggerKind::CommandPattern)),
        ("keywordPatterns", patterns(TriggerKind::Keyword)),
    ]);
    let _ = fs::make_parent(&path).and_then(|()| fs::replace_text(&path, &to_json(&cache)));
}

/// True only when an up-to-date cache proves that no active trigger matches this command.
pub fn command_definitely_unmatched(root: &str, command: &str) -> bool {
    let Some(stamp) = current_stamp(root) else { return false };
    let cache = read_cache(&cache_path(root)).filter(|cache| cache.stamp == stamp);
    cache.is_some_and(|cache| !command_could_match(&cache.commands, &cache.keywords, command))
}

/// The full way logs a recall without matches, so this way does too.
fn record_no_match(root: &str, session: Option<&str>) {
    append(root, &RecallRecord {
        ts: env::now_iso(),
        has_command: true,
        lesson_ids: Some(Vec::new()),
        bypassed: Some(false),
        session: session.map(str::to_string).or_else(session_id),
        ..RecallRecord::default()
    });
}

/// Whether the hook can stop here: a command alone, and nothing matches it.
pub fn hook_command_fastpath(root: &str, file: Option<&str>, command: Option<&str>, keyword: &str, session: Option<&str>) -> bool {
    let Some(command) = command.filter(|_| file.is_none() && keyword.is_empty()) else { return false };
    let done = command_definitely_unmatched(root, command);
    if done {
        record_no_match(root, session);
    }
    done
}
