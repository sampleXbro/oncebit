//! The hook looks at the raw lines of the outcome log and parses only the rows that count. Here every answer is compared
//! with the one of a reader that parses all rows.
mod common;

use common::{Report, TempDir, random::Random};
use oncebit::js::{Json, date, to_json};
use oncebit::lessons::graph::{Graph, Lesson, Status, Trigger, TriggerKind};
use oncebit::lessons::logs::effectiveness::effectiveness_scores;
use oncebit::lessons::logs::outcome::{self, load_effectiveness, recurring_failure};
use oncebit::lessons::logs::outcome_log::OutcomeLog;
use oncebit::lessons::types::{Outcome, OutcomeEvent};
use oncebit::sys::env::now_ms;
use std::collections::{BTreeMap, HashSet};

const LOG: &str = ".agentsmesh/lessons/outcome-log.jsonl";
const IDS: [&str; 5] = ["a", "b-1", "failure", "lessonid", "\u{fffd}"];
const KEYS: [&str; 7] = ["file:src/a.ts", "file:b.ts", "cmd:ls", "cmd:\"q\" \\", "cmd:failure", "file:ü.ts", "file:\u{fffd}.ts"];

fn graph() -> Graph {
    let mut graph = Graph::default();
    for (id, pattern) in [("ta", "src/**"), ("tb", "b.ts")] {
        graph.triggers.insert(id, Trigger { kind: TriggerKind::FileGlob, pattern: pattern.into() });
    }
    for (id, trigger) in IDS.iter().zip(["ta", "tb", "ta", "tb", "ta"]) {
        graph.lessons.insert(*id, Lesson {
            rule: "Rule.".into(), rationale: None, topics: vec!["t".into()], triggers: vec![trigger.into()], evidence: Vec::new(),
            status: Status::Active, superseded_by: None, created_at: "2026-01-01".into(), always: false,
        });
    }
    graph
}

/// Letters of a row as escapes, which a look at the raw text cannot see through.
fn escaped(random: &mut Random, row: &str) -> String {
    let letter = |c: char, hide: bool| if hide && c.is_ascii_alphabetic() { format!("\\u{:04x}", c as u32) } else { c.to_string() };
    row.chars().map(|c| letter(c, random.chance(12))).collect()
}

fn field(random: &mut Random, key: &str) -> String {
    let often = if random.chance(60) { 2 } else { IDS.len() };
    let value = match key {
        "ts" => date::iso(now_ms() - [60_000, 600_000, 30 * 3_600_000, -60_000][random.below(4)]),
        "kind" => random.pick(&["failure", "delivered", "delivered", "other"]).into(),
        "lessonId" => IDS[random.below(often)].into(),
        "contextKey" => random.pick(&KEYS).into(),
        "session" => random.pick(&["s1", "s2"]).into(),
        "errorClass" => random.pick(&["error E1", "say \"no\"", "lessonId", "\"lessonId\":\"a\""]).into(),
        _ => return random.pick(&["0", "1.5", "null", "\"1\"", "1e999"]).into(),
    };
    if random.chance(4) { random.pick(&["null", "5", "[]", "{}", "\"\"", "true"]).into() } else { to_json(&Json::from(value)) }
}

/// Mostly a row as this program writes it; now and then keys twice, nested, in another order, with white space or broken.
fn row(random: &mut Random) -> String {
    let delivered = random.chance(60);
    let mut keys = if delivered { vec!["ts", "kind", "lessonId", "contextKey", "rank", "session"] } else { vec!["ts", "kind", "contextKey", "errorClass", "session"] };
    if random.chance(20) {
        keys.push(random.pick(&["kind", "lessonId", "contextKey", "nested", "session", "ts"]));
    }
    if random.chance(15) {
        let (a, b) = (random.below(keys.len()), random.below(keys.len()));
        keys.swap(a, b);
    }
    if random.chance(8) {
        keys.remove(random.below(keys.len()));
    }
    let colon = random.pick(&[":", ":", ":", ":", " :", ": ", "\t:\t"]);
    let mut fields = Vec::new();
    for key in keys {
        let value = match key {
            "kind" if random.chance(94) => if delivered { "\"delivered\"" } else { "\"failure\"" }.to_string(),
            "nested" => format!("{{\"lessonId\":{},\"kind\":\"failure\"}}", field(random, "lessonId")),
            _ => field(random, key),
        };
        fields.push(format!("\"{key}\"{colon}{value}"));
    }
    let row = format!("{{{}}}", fields.join(random.pick(&[",", ",", ", "])));
    match random.below(30) {
        0 | 1 => escaped(random, &row),
        2 => row.chars().take(random.below(row.len())).collect(),
        3 => format!("{row}{row}"),
        4 => format!("[{row}]"),
        5 => format!("  {row}\r"),
        6 => format!("\u{feff}{row}"),
        7 => random.pick(&["", " ", "\\", "failure", "\"failure\"", "\"lessonId\"", "\"lessonId\":\"a\"", "\u{2028}", "null"]).into(),
        8 => row.replace('"', "'"),
        _ => row,
    }
}

/// The bytes of a log; some letters are no UTF-8, and the last line may be open.
fn log(random: &mut Random) -> Vec<u8> {
    let mut bytes = Vec::new();
    for _ in 0..random.below(60) {
        let mut line = row(random).into_bytes();
        if random.chance(4) && !line.is_empty() {
            let at = random.below(line.len());
            line[at] = 0xff;
        }
        bytes.extend(line);
        bytes.extend(if random.chance(95) { "\n" } else { "\r\n" }.as_bytes());
    }
    bytes.truncate(bytes.len() - usize::from(random.chance(15) && !bytes.is_empty()));
    bytes
}

/// How the scores were made before: from all rows.
fn all_scores(events: &[OutcomeEvent], graph: &Graph, ids: &HashSet<&str>) -> BTreeMap<String, String> {
    let wanted = |event: &&OutcomeEvent| match &event.what {
        Outcome::Delivered { lesson_id, .. } => ids.contains(lesson_id.as_str()),
        Outcome::Failure { .. } => true,
    };
    let events: Vec<OutcomeEvent> = events.iter().filter(wanted).cloned().collect();
    let delivered = events.iter().filter(|event| matches!(event.what, Outcome::Delivered { .. })).count();
    if delivered == 0 || delivered == events.len() { BTreeMap::new() } else { shown(effectiveness_scores(&events, graph)) }
}

fn shown(scores: impl IntoIterator<Item = (String, f64)>) -> BTreeMap<String, String> {
    scores.into_iter().map(|(id, score)| (id, format!("{score:?}"))).collect()
}

#[test]
fn a_look_at_raw_lines_misses_no_row() {
    let (dir, graph, mut report) = (TempDir::of_agentsmesh(), graph(), Report::default());
    let path = dir.write(LOG, "");
    let (mut failed, mut scored) = (0, 0);
    for seed in 0..2500 {
        let mut random = Random::new(seed);
        let bytes = log(&mut random);
        std::fs::write(&path, &bytes).unwrap();
        let (all, log) = (outcome::read(&dir.path()), OutcomeLog::read(&dir.path()));
        let name = String::from_utf8_lossy(&bytes);
        let keys: HashSet<&str> = KEYS.into_iter().filter(|_| random.chance(40)).collect();
        let is_failure = |event: &&OutcomeEvent| matches!(event.what, Outcome::Failure { .. }) && keys.contains(event.context_key.as_str());
        let failures: Vec<OutcomeEvent> = all.iter().filter(is_failure).cloned().collect();
        failed += failures.len();
        for key in &keys {
            report.check((seed, key, &name), recurring_failure(&log.failures_of(&keys), key), recurring_failure(&all, key));
        }
        report.check((seed, &keys, &name), log.failures_of(&keys), failures);
        let ids: HashSet<&str> = IDS.into_iter().filter(|_| random.chance(60)).collect();
        let want = all_scores(&all, &graph, &ids);
        scored += want.len();
        report.check((seed, &ids, &name), shown(load_effectiveness(&log, &graph, &ids)), want);
    }
    drop(report);
    assert!(failed > 5000 && scored > 500, "the logs are too simple: {failed} failures, {scored} scores");
}

#[test]
fn a_failure_that_only_the_parser_can_see_counts() {
    let dir = TempDir::of_agentsmesh();
    let row = |kind: &str| format!("{{\"ts\":\"{}\",\"kind\":\"{kind}\",\"lessonId\":\"a\",\"contextKey\":\"cmd:x\"}}\n", date::iso(now_ms()));
    for (kind, want) in [("other", 0), ("failure", 1), ("f\\u0061ilure", 1)] {
        dir.write(LOG, &(row("delivered").repeat(3) + &row(kind)));
        let scores = load_effectiveness(&OutcomeLog::read(&dir.path()), &graph(), &["a"].into());
        assert_eq!(scores.len(), want, "a lesson is judged only where something failed: {kind}");
    }
}

#[test]
fn a_line_is_searched_once() {
    // Backslashes, marks and quotes without end: a search that starts again at each of them would take hours.
    let dir = TempDir::of_agentsmesh();
    for part in ["\\", "\"failure\"", "\"lessonId\"", "\"lessonId\":\"a\",", "\"failure\"\n", "\"lessonId\"\n", "\\\n"] {
        dir.write(LOG, &part.repeat(1_990_000 / part.len()));
        let log = OutcomeLog::read(&dir.path());
        assert_eq!(log.failures_of(&KEYS.into()), []);
        assert!(load_effectiveness(&log, &graph(), &IDS.into()).is_empty());
    }
}

#[test]
fn without_a_log_there_is_nothing() {
    let dir = TempDir::of_agentsmesh();
    let log = OutcomeLog::read(&dir.path());
    assert_eq!(log.failures_of(&KEYS.into()), []);
    assert!(load_effectiveness(&log, &graph(), &IDS.into()).is_empty());
}
