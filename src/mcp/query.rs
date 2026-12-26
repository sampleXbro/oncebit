//! `lessons_query`: recall for a file, a command or a task.
use super::errors::{McpError, Result};
use super::tools::{Input, clamped};
use crate::js::{Json, number::base36, text};
use crate::lessons::graph::{MAX_RULE_LENGTH, problem::problem_from_load, store::load_resilient};
use crate::lessons::logs::recall_log::session_id;
use crate::lessons::recall::always::{AlwaysOptions, recall_always};
use crate::lessons::recall::{config::load_recall_config, import_warning, recall_lessons};
use crate::lessons::session::window::AUTO_SESSION_TTL_MS;
use crate::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, clamp_text};
use crate::lessons::types::{Query, Ranked, RecallOptions, SessionOptions, TokenBudget};
use crate::sys::console;
use crate::sys::env::{now_ms, pid};

/// How many letters recall counts as one token.
const CHARS_PER_TOKEN: usize = 4;

/// Unlike a command, the server lives as long as the client, so it is a session of its own. The start time
/// keeps a server with a used process id apart from the one before it.
pub fn session_of_this_process() -> String {
    session_id().unwrap_or_else(|| format!("mcp-{}-{}", pid(), base36(now_ms().unsigned_abs())))
}

pub fn run(input: &Input) -> Result<Json> {
    let value = |name: &str| input.text(name).map(str::to_string);
    let query = Query { file: value("file"), command: value("command").or_else(|| value("cmd")), keyword: value("keyword") };
    let wants_always = input.is_on("always");
    if !wants_always && query == Query::default() {
        let message = "lessons_query: provide at least one of file, command, keyword, or always=true to recall against.";
        return Err(McpError::new("VALIDATION_FAILED", message, None));
    }
    if query.keyword.is_some() && query.file.is_none() && query.command.is_none() {
        console::write_err(
            "oncebit: keyword-only recall misses file_glob/command_pattern lessons — \
             pass file and/or command for complete recall.\n",
        );
    }
    let Some(root) = input.root else {
        return Ok(Json::object([("lessons", Some(Json::Arr(vec![]))), ("totalMatches", Some(Json::from(0.0)))]));
    };
    let session = SessionOptions {
        id: Some(input.text("session").filter(|named| *named != "auto").unwrap_or(input.session)),
        no_dedup: input.is_on("no_dedup") || input.is_on("no-dedup"),
        // The server never learns that the client dropped old messages, so a lesson comes back after a while.
        ttl_ms: Some(AUTO_SESSION_TTL_MS),
    };
    let always = if wants_always {
        recall_always(root, &AlwaysOptions { session, ..AlwaysOptions::default() })
    } else {
        Default::default()
    };
    let used: usize = always.lessons.iter().map(|found| text::len(&clamp_text(&found.lesson.rule, MAX_RULE_LENGTH))).sum();
    let count = |name: &str| input.args.get(name).and_then(Json::as_num).map(|number| number as usize);
    let asked = count("max_tokens").or_else(|| count("max-tokens")).unwrap_or_else(|| load_recall_config(root).max_tokens);
    // The limit of an answer holds inside recall, so only what is sent counts as shown.
    let room = MAX_RECALL_PAYLOAD_CHARS.saturating_sub(used) / CHARS_PER_TOKEN;
    let recall = recall_lessons(root, &query, &RecallOptions {
        limit: count("limit"),
        max_tokens: TokenBudget::Max(asked.min(room)),
        session,
        ..RecallOptions::default()
    });
    let unreadable = recall.corrupt || recall.newer_version.is_some();
    let warning = warning(root, unreadable, recall.migration_error.or(always.migration_error));
    let suppressed = recall.suppressed + always.suppressed;
    let verbose = input.is_on("verbose");
    let mut lessons: Vec<Json> = always.lessons.iter().map(|found| row(&found.id, &found.lesson.rule)).collect();
    lessons.extend(recall.lessons.iter().map(|ranked| if verbose { full_row(ranked) } else { row(&ranked.id, &ranked.lesson.rule) }));
    Ok(Json::object([
        ("lessons", Some(Json::Arr(lessons))),
        ("totalMatches", Some(Json::from(recall.total_matches))),
        ("suppressed", (suppressed > 0).then(|| Json::from(suppressed))),
        ("warning", warning.map(Json::from)),
    ]))
}

fn row(id: &str, rule: &str) -> Json {
    Json::object([("id", Some(Json::from(id))), ("rule", Some(clamped(rule)))])
}

fn full_row(ranked: &Ranked) -> Json {
    let lesson = &ranked.lesson;
    Json::object([
        ("id", Some(Json::from(ranked.id.as_str()))),
        ("rule", Some(clamped(&lesson.rule))),
        ("topics", Some(Json::strings(&lesson.topics))),
        ("triggers", Some(Json::strings(&lesson.triggers))),
        ("evidence", Some(Json::strings(&lesson.evidence))),
        ("score", Some(Json::from(ranked.score))),
    ])
}

/// Why there are no lessons although there may be some. A client does not see standard error, so the
/// answer holds the text too.
fn warning(root: &str, unreadable: bool, migration_error: Option<String>) -> Option<String> {
    let problem = if unreadable { problem_from_load(root, &load_resilient(root)) } else { None };
    let warning = match problem {
        Some(problem) => format!("recall returned no lessons: {}", problem.message),
        None => import_warning(&migration_error?),
    };
    console::write_err(&format!("oncebit: {warning}\n"));
    Some(warning)
}
