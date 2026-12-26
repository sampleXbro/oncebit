//! Log rows, statistics, settings and session pauses against answers of AgentsMesh.
mod common;

use common::{Report, TempDir, field, golden, list, text};
use oncebit::js::{Json, parse_json, to_json};
use oncebit::lessons::graph::parse_graph;
use oncebit::lessons::recall::config::{config_flag, config_warning, default_config, load_recall_config};
use oncebit::lessons::session::window::is_idle_session;
use oncebit::lessons::stats::{advice::stats_advice, capture::summarize_capture, summarize_recall};
use oncebit::lessons::types::{CaptureRecord, OutcomeEvent, RecallRecord};
use oncebit::sys::env::now_ms;

/// Which of the three readers accept a row, as the exporter writes it.
fn accepted(row: &Json) -> String {
    let reads = [RecallRecord::read(row).is_some(), CaptureRecord::read(row).is_some(), OutcomeEvent::read(row).is_some()];
    reads.map(|yes| if yes { '1' } else { '0' }).iter().collect()
}

#[test]
fn readers_keep_the_same_rows() {
    let golden = golden("logs");
    let mut report = Report::default();
    for case in list(&golden, "others") {
        let case = case.as_arr().unwrap();
        report.check(&case[0], accepted(&case[0]).as_str(), text(&case[1]));
    }
    for case in list(&golden, "rows") {
        let case = case.as_arr().unwrap();
        let (name, key) = (text(&case[0]), text(&case[1]));
        let row = golden.get("full").and_then(|full| full.get(name)?.as_obj()).unwrap();
        for (value, want) in list(&golden, "wrong").iter().zip(case[2].as_arr().unwrap()) {
            let mut row = row.clone();
            // An empty list stands for a missing field.
            match value.as_arr().unwrap().first() {
                Some(value) => drop(row.insert(key, value.clone())),
                None => drop(row.remove(key)),
            }
            report.check((name, key, value), accepted(&Json::Obj(row)).as_str(), text(want));
        }
    }
    for case in list(&golden, "texts") {
        let case = case.as_arr().unwrap();
        report.check(text(&case[0]), accepted(&parse_json(text(&case[0])).unwrap()).as_str(), text(&case[1]));
    }
}

#[test]
fn rows_are_written_as_they_were_read() {
    let mut report = Report::default();
    for case in list(&golden("logs"), "stats") {
        for row in case.get("recalls").and_then(Json::as_arr).unwrap() {
            report.check("recall", to_json(&RecallRecord::read(row).unwrap().to_json()), to_json(row));
        }
        for row in case.get("captures").and_then(Json::as_arr).unwrap() {
            report.check("capture", to_json(&CaptureRecord::read(row).unwrap().to_json()), to_json(row));
        }
    }
    for row in [
        r#"{"ts":"x","kind":"delivered","lessonId":"a","contextKey":"cmd:git","rank":2,"session":"s"}"#,
        r#"{"ts":"x","kind":"delivered","lessonId":"a","contextKey":"cmd:git"}"#,
        r#"{"ts":"x","kind":"failure","contextKey":"none","errorClass":"E","session":"s"}"#,
        r#"{"ts":"x","kind":"failure","contextKey":"none"}"#,
    ] {
        report.check("outcome", to_json(&OutcomeEvent::read(&parse_json(row).unwrap()).unwrap().to_json()).as_str(), row);
    }
}

#[test]
fn statistics_and_advice_are_equal() {
    let mut report = Report::default();
    for case in list(&golden("logs"), "stats") {
        let graph = parse_graph(case.get("graph").unwrap()).unwrap();
        let rows = |key: &str| case.get(key).and_then(Json::as_arr).unwrap();
        let recalls: Vec<_> = rows("recalls").iter().map(|row| RecallRecord::read(row).unwrap()).collect();
        let captures: Vec<_> = rows("captures").iter().map(|row| CaptureRecord::read(row).unwrap()).collect();
        let stats = summarize_recall(&recalls, &graph);
        report.check("recall", to_json(&stats.to_json()).as_str(), field(case, "report").unwrap());
        let want: Vec<&str> = rows("advice").iter().map(text).collect();
        report.check("advice", stats_advice(&recalls, &graph, &stats).iter().map(String::as_str).collect(), want);
        report.check("capture", to_json(&summarize_capture(&captures).to_json()).as_str(), field(case, "captured").unwrap());
    }
}

#[test]
fn settings_are_read_with_the_same_limits_and_warnings() {
    let golden = golden("logs");
    let mut report = Report::default();
    report.check("defaults", Some(to_json(&default_config()).as_str()), field(&golden, "defaults"));
    for case in list(&golden, "config") {
        let dir = TempDir::new();
        let content = field(case, "text");
        if let Some(content) = content {
            dir.write(".agentsmesh/lessons/config.json", content);
        }
        let root = dir.path();
        let got = load_recall_config(&root);
        let want = |key: &str| case.get(key).and_then(Json::as_num).unwrap() as usize;
        report.check(content, (got.limit, got.max_tokens), (want("limit"), want("maxTokens")));
        report.check(content, config_warning(&root).as_deref(), field(case, "warning"));
        let flags = ["telemetry", "outcomeLog", "autoPrune", "recallLimit"].map(|key| config_flag(&root, key));
        report.check(content, flags.to_vec(), list(case, "flags").iter().map(Json::as_bool).collect());
    }
}

#[test]
fn a_pause_ends_a_session() {
    let mut report = Report::default();
    let at = |minutes: f64| now_ms() as f64 - minutes * 60_000.0;
    for case in list(&golden("logs"), "idle") {
        let case = case.as_arr().unwrap();
        let stamps: Option<Vec<f64>> = case[0].as_arr().map(|m| m.iter().map(|m| at(m.as_num().unwrap())).collect());
        report.check(case, is_idle_session(stamps.as_ref(), case[1].as_num().map(at)), case[2].as_bool().unwrap());
    }
}
