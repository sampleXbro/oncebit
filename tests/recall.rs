//! Series of recalls in small projects against answers of AgentsMesh: matches, order, limits, sessions,
//! settings, broken graphs and the recall log.
mod common;

use common::{Report, TempDir, field, golden, text, clean_env};
use oncebit::js::{Json, date::iso, to_json};
use oncebit::lessons::recall::always::{AlwaysOptions, recall_always};
use oncebit::lessons::graph::store::{GraphLoad, load_resilient};
use oncebit::lessons::recall::{core::recall_from_graph, recall_lessons};
use oncebit::lessons::session::{fastpath::current_stamp, store::seen_store_path};
use oncebit::lessons::types::{Query, Ranked, RecallOptions, SessionOptions, TokenBudget};
use oncebit::sys::{env::now_ms, fs};

const FOLDER: &str = ".agentsmesh/lessons";

fn number(value: &Json, key: &str) -> Option<usize> {
    value.get(key).and_then(Json::as_num).map(|number| number as usize)
}

fn is_on(value: &Json, key: &str) -> bool {
    value.get(key).and_then(Json::as_bool) == Some(true)
}

/// Times are minutes before now.
fn write_history(dir: &TempDir, rows: &[Json]) {
    let line = |row: &Json| {
        let mut row = row.as_obj().unwrap().clone();
        let minutes = row.remove("at").and_then(|at| at.as_num()).unwrap();
        row.insert("ts", Json::from(iso(now_ms() - minutes as i64 * 60_000).as_str()));
        to_json(&Json::Obj(row)) + "\n"
    };
    dir.write(&format!("{FOLDER}/outcome-log.jsonl"), &rows.iter().map(line).collect::<String>());
}

fn ranked(found: &Ranked) -> Json {
    let reason = &found.reason;
    let numbers = [reason.bm25, reason.specificity, reason.topic_coherence].map(Json::Num);
    let head = [Json::from(found.id.as_str()), Json::Num(found.score), Json::strings(&reason.matched_triggers)];
    Json::Arr(head.into_iter().chain(numbers).chain([Json::Bool(reason.lexical)]).collect())
}

fn answer(root: &str, step: &Json) -> Json {
    let session = SessionOptions { id: field(step, "session"), no_dedup: is_on(step, "noDedup"), ttl_ms: is_on(step, "ttl").then_some(3_600_000) };
    let max_tokens = match step.get("maxTokens") {
        None => TokenBudget::Default,
        Some(Json::Null) => TokenBudget::Unlimited,
        Some(_) => TokenBudget::Max(number(step, "maxTokens").unwrap()),
    };
    let count = |count: usize| Some(Json::Num(count as f64));
    if is_on(step, "always") {
        let found = recall_always(root, &AlwaysOptions { max_tokens, session, skip_migration: false });
        let ids = Json::strings(found.lessons.iter().map(|lesson| &lesson.id));
        return Json::object([("always", Some(ids)), ("total", count(found.total)), ("suppressed", count(found.suppressed))]);
    }
    let query = step.get("query").unwrap();
    let part = |key| field(query, key).map(|text| text.replace("$ROOT", root));
    let one = Query { file: part("file"), command: part("command"), keyword: part("keyword") };
    let together = query.get("files").and_then(Json::as_arr).unwrap_or_default();
    let queries: Vec<Query> = together.iter().map(|file| Query { file: Some(text(file).replace("$ROOT", root)), ..one.clone() }).collect();
    let trim = number(step, "trim");
    let cut = |lessons: Vec<Ranked>| lessons.into_iter().take(trim.unwrap_or(usize::MAX)).collect::<Vec<_>>();
    let options = RecallOptions { limit: number(step, "limit"), max_tokens, session, all: is_on(step, "all"), trim: Some(&cut), skip_migration: false };
    let stamp = current_stamp(root);
    let found = match load_resilient(root) {
        GraphLoad::Ok(graph) if queries.len() > 1 => recall_from_graph(root, &graph, queries, &options, stamp),
        _ => recall_lessons(root, queries.first().unwrap_or(&one), &options),
    };
    Json::object([
        ("lessons", Some(Json::Arr(found.lessons.iter().map(ranked).collect()))),
        ("total", count(found.total_matches)),
        ("suppressed", count(found.suppressed)),
        ("corrupt", found.corrupt.then_some(Json::Bool(true))),
        ("newer", found.newer_version.map(Json::Num)),
    ])
}

/// The log with empty times. The way up to `/` depends on the temp folder of the machine.
fn log(dir: &TempDir) -> Option<Json> {
    let rows = fs::read_text(&dir.join(&format!("{FOLDER}/recall-log.jsonl"))).ok()?;
    let row = |row: &str| {
        let (_, rest) = row.split_once("\"ts\":\"").unwrap();
        format!("{{\"ts\":\"\"{}\n", rest.split_once('"').unwrap().1)
    };
    let up = "../".repeat(dir.path().split('/').filter(|part| !part.is_empty()).count());
    Some(Json::from(rows.lines().map(row).collect::<String>().replace(&format!("file:{up}"), "file:$UP/").as_str()))
}

#[test]
fn recall_answers_like_the_host() {
    clean_env();
    let golden = golden("recall");
    let mut report = Report::default();
    for (at, run) in golden.as_arr().unwrap().iter().enumerate() {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.join(FOLDER)).unwrap();
        for (key, name) in [("graph", "lessons.json"), ("config", "config.json")] {
            if let Some(content) = field(run, key) {
                dir.write(&format!("{FOLDER}/{name}"), content);
            }
        }
        let outcomes = run.get("outcomes").and_then(Json::as_arr).unwrap();
        if !outcomes.is_empty() {
            write_history(&dir, outcomes);
        }
        let list = |key| run.get(key).and_then(Json::as_arr).unwrap();
        for (step, want) in list("steps").iter().zip(list("answers")) {
            report.check((at, to_json(step)), to_json(&answer(&dir.path(), step)), to_json(want));
        }
        report.check((at, "log"), log(&dir).as_ref().map(text), run.get("log").map(text));
        for name in ["s1", "s2"] {
            let _ = fs::remove_all(&seen_store_path(name, Some(&dir.path())));
        }
    }
}
