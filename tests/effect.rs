//! What the logs say about lessons, and the texts for a graph that cannot be read.
mod common;

use common::{Report, TempDir, field, golden, list, text};
use oncebit::js::{Json, date, to_json};
use oncebit::lessons::graph::problem::{ProblemKind, problem_from_load};
use oncebit::lessons::graph::{Graph, parse_graph, store::load_resilient};
use oncebit::lessons::logs::effectiveness::effectiveness_scores;
use oncebit::lessons::logs::outcome::{self, load_effectiveness, recurring_failure};
use oncebit::lessons::logs::outcome_log::OutcomeLog;
use oncebit::lessons::stats::effectiveness::summarize_effectiveness;
use oncebit::lessons::types::{Outcome, OutcomeEvent, RecallRecord};
use oncebit::lessons::validate::health::health_findings;
use oncebit::sys::env::now_ms;
use std::collections::{HashMap, HashSet};

const OUTCOMES: &str = ".agentsmesh/lessons/outcome-log.jsonl";
const RECALLS: &str = ".agentsmesh/lessons/recall-log.jsonl";

fn lines(rows: impl IntoIterator<Item = Json>) -> String {
    rows.into_iter().map(|row| to_json(&row) + "\n").collect()
}

/// `[id, score]` pairs, sorted by id.
fn pairs(scores: HashMap<String, f64>) -> Vec<(String, f64)> {
    let mut scores: Vec<_> = scores.into_iter().collect();
    scores.sort_by(|a, b| a.0.cmp(&b.0));
    scores
}

fn wanted(case: &Json, key: &str) -> Vec<(String, f64)> {
    let pair = |pair: &Json| (text(&pair.as_arr().unwrap()[0]).to_string(), pair.as_arr().unwrap()[1].as_num().unwrap());
    case.get(key).and_then(Json::as_arr).unwrap().iter().map(pair).collect()
}

fn words(value: &Json) -> Vec<&str> {
    value.as_arr().unwrap().iter().map(text).collect()
}

/// The graph of a case; a lesson is `[triggers, status, createdAt, always]`.
fn graph(golden: &Json, case: &Json) -> Graph {
    let object = |fields: Vec<(&str, Json)>| Json::object(fields.into_iter().map(|(key, value)| (key, Some(value))));
    let triggers = golden.get("triggers").and_then(Json::as_obj).unwrap().iter().map(|(id, trigger)| {
        let trigger = words(trigger);
        (id, object(vec![("kind", trigger[0].into()), ("pattern", trigger[1].into())]))
    });
    let lessons = case.get("rows").and_then(Json::as_obj).unwrap().iter().map(|(id, row)| {
        let row = row.as_arr().unwrap();
        let mut fields = vec![
            ("rule", Json::from(format!("Rule {id}."))),
            ("topics", Json::strings(["t"])),
            ("triggers", row[0].clone()),
            ("evidence", Json::Arr(Vec::new())),
            ("status", row[1].clone()),
            ("createdAt", row[2].clone()),
        ];
        if row[3] == Json::Bool(true) {
            fields.push(("scope", "always".into()));
        }
        (id, object(fields))
    });
    let topics = object(vec![("t", object(vec![("summary", "s".into())]))]);
    parse_graph(&object(vec![
        ("version", Json::Num(2.0)),
        ("topics", topics),
        ("triggers", object(triggers.collect())),
        ("lessons", object(lessons.collect())),
    ]))
    .unwrap()
}

/// `[minutes, session, action, lesson or null]`; without a lesson it is a failure.
fn event(row: &Json) -> OutcomeEvent {
    let row = row.as_arr().unwrap();
    let start = date::parse("2026-02-01").unwrap();
    let what = match row[3].as_str() {
        Some(id) => Outcome::Delivered { lesson_id: id.to_string(), rank: Some(0.0) },
        None => Outcome::Failure { error_class: Some("E".into()) },
    };
    OutcomeEvent {
        ts: row[0].as_num().map_or("no date".into(), |minutes| date::iso(start + minutes as i64 * 60_000)),
        context_key: text(&row[2]).to_string(),
        session: row[1].as_str().map(str::to_string),
        what,
    }
}

fn findings(root: &str, graph: &Graph) -> String {
    to_json(&Json::Arr(health_findings(root, graph).iter().map(|finding| finding.to_json()).collect()))
}

#[test]
fn deliveries_and_failures_give_the_same_picture() {
    let golden = golden("effect");
    let mut report = Report::default();
    for case in list(&golden, "effects") {
        let graph = graph(&golden, case);
        let events: Vec<OutcomeEvent> = case.get("events").and_then(Json::as_arr).unwrap().iter().map(event).collect();
        let stats = to_json(&summarize_effectiveness(&events, &graph).to_json());
        report.check("stats", stats.as_str(), field(case, "stats").unwrap());
        report.check("scores", pairs(effectiveness_scores(&events, &graph)), wanted(case, "scores"));
        let dir = TempDir::of_agentsmesh();
        dir.write(OUTCOMES, &lines(events.iter().map(OutcomeEvent::to_json)));
        let ids: HashSet<&str> = words(case.get("wanted").unwrap()).into_iter().collect();
        report.check("some", pairs(load_effectiveness(&OutcomeLog::read(&dir.path()), &graph, &ids)), wanted(case, "some"));
        report.check("findings", findings(&dir.path(), &graph).as_str(), field(case, "findings").unwrap());
    }
}

#[test]
fn lessons_that_are_never_shown_are_named_once() {
    let golden = golden("effect");
    let mut report = Report::default();
    for case in list(&golden, "unused") {
        let log = case.get("log").unwrap();
        let [keys, ids, stamps] = ["keys", "ids", "ts"].map(|key| words(log.get(key).unwrap()));
        let round = |list: &[&str], at: usize| list.get(at.checked_rem(list.len()).unwrap_or(0)).map(|word| word.to_string());
        let row = |at: usize| RecallRecord {
            ts: round(&stamps, at).unwrap_or("x".into()),
            context_key: round(&keys, at),
            lesson_ids: Some(round(&ids, at).into_iter().collect()),
            ..RecallRecord::default()
        };
        let count = log.get("count").and_then(Json::as_num).unwrap() as usize;
        let dir = TempDir::of_agentsmesh();
        dir.write(RECALLS, &lines((0..count).map(|at| row(at).to_json())));
        report.check(log, findings(&dir.path(), &graph(&golden, case)).as_str(), field(case, "findings").unwrap());
    }
}

#[test]
fn only_the_same_error_within_a_day_counts_as_repeated() {
    let mut report = Report::default();
    for case in list(&golden("effect"), "recurring") {
        let rows = case.get("rows").and_then(Json::as_arr).unwrap();
        let event = |row: &Json| {
            let row = row.as_arr().unwrap();
            let ts = date::iso(now_ms() - (row[0].as_num().unwrap() * 60_000.0) as i64);
            let class = row[2].as_str().map(Json::from);
            Json::object([("ts", Some(Json::from(ts))), ("kind", Some(Json::from("failure"))), ("contextKey", Some(row[1].clone())), ("errorClass", class)])
        };
        let dir = TempDir::of_agentsmesh();
        dir.write(OUTCOMES, &lines(rows.iter().map(event)));
        let got = recurring_failure(&outcome::read(&dir.path()), "cmd:git");
        let count = case.get("sameClassCount").and_then(Json::as_num).unwrap() as usize;
        report.check(rows, (got.error_class.as_deref(), got.same_class_count), (field(case, "errorClass"), count));
    }
}

#[test]
fn an_unreadable_graph_is_explained() {
    let mut report = Report::default();
    for case in list(&golden("effect"), "problems") {
        let dir = TempDir::of_agentsmesh();
        let content = field(case, "text");
        if let Some(content) = content {
            dir.write(".agentsmesh/lessons/lessons.json", content);
        }
        let problem = problem_from_load(&dir.path(), &load_resilient(&dir.path()));
        let kind = problem.as_ref().map(|problem| match problem.kind {
            ProblemKind::Conflict => "conflict",
            ProblemKind::Corrupt => "corrupt",
            ProblemKind::SchemaInvalid => "schema-invalid",
            ProblemKind::NewerVersion => "newer-version",
        });
        report.check(content, (kind, problem.as_ref().map(|p| p.message.as_str())), (field(case, "kind"), field(case, "message")));
    }
}
