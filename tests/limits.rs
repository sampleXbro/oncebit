//! Small files that would become very large in memory. They may come with a cloned project.
use oncebit::lessons::finding::Finding;
use oncebit::js::{Json, parse_json};
use oncebit::lessons::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, mutate::mutate_graph, parse_graph};
use oncebit::lessons::linear::cache::{Cache, MAX_STATES};
use oncebit::lessons::validate::validate_graph;

mod common;
use common::TempDir;

#[test]
fn compiled_patterns_are_forgotten_before_they_fill_the_memory() {
    let mut cache = Cache::default();
    let mut highest = 0;
    for i in 0..2000 {
        assert!(cache.matcher(&format!("{i}(?:a{{49}}){{19}}")).is_some());
        highest = highest.max(cache.states());
    }
    assert!((MAX_STATES / 2..=MAX_STATES).contains(&highest), "{highest}");
    // Those that are refused count too.
    for i in 0..MAX_STATES + 1000 {
        cache.matcher(&format!("({i}"));
    }
    assert!(cache.len() <= MAX_STATES, "{}", cache.len());
}

fn lesson(rule: &str, trigger: &str) -> Lesson {
    Lesson {
        rule: rule.into(),
        rationale: None,
        topics: vec!["t".into()],
        triggers: vec![trigger.into()],
        evidence: vec![],
        status: Status::Active,
        superseded_by: None,
        created_at: "2026-01-01".into(),
        always: false,
    }
}

fn twins(count: usize) -> Vec<Finding> {
    let mut graph = Graph::default();
    graph.topics.insert("t", Topic { summary: "T.".into() });
    for i in 1..=count {
        graph.triggers.insert(format!("w{i:04}"), Trigger { kind: TriggerKind::Keyword, pattern: "word".into() });
        graph.lessons.insert(format!("l{i:04}"), lesson("Same rule.", &format!("w{i:04}")));
    }
    let mut findings = validate_graph(&graph, None).findings;
    findings.retain(|finding| finding.code.starts_with("DUPLICATE"));
    findings
}

#[test]
fn a_finding_names_at_most_twenty_twins() {
    let names = |from: usize, to: usize, letter: &str| (from..=to).map(|i| format!("{letter}{i:04}")).collect::<Vec<_>>().join(", ");
    let all = twins(21);
    assert_eq!(all.len(), 42);
    assert!(all[0].message.contains(&format!("of: {} (normalized", names(2, 21, "l"))), "{}", all[0].message);
    let more = twins(4000);
    assert_eq!(more.len(), 8000);
    assert!(more[0].message.contains(&format!("of: {} and 3979 more (normalized", names(2, 21, "l"))), "{}", more[0].message);
    assert!(more[4000].message.contains(&format!("of: {} and 3979 more (key", names(2, 21, "w"))), "{}", more[4000].message);
    assert!(more.iter().all(|finding| finding.message.len() < 400));
}

#[test]
fn a_report_lists_at_most_ten_thousand_wrong_references() {
    let ids = |letter: &str, count: usize| (0..count).map(|i| format!("{letter}{i:05}")).collect::<Vec<_>>();
    let found = |wrong: usize, repeated: usize| {
        let mut graph = Graph::default();
        let known = Trigger { kind: TriggerKind::Keyword, pattern: "word".into() };
        graph.triggers.insert("w", known);
        graph.topics.insert("t", Topic { summary: "T.".into() });
        graph.lessons.insert("a", Lesson { topics: ids("t", 2), triggers: ids("w", wrong - 2), ..lesson("A.", "w") });
        graph.lessons.insert("b", Lesson { triggers: vec!["w".into(); 2], ..lesson("B.", "w") });
        let twice = [ids("w", repeated), ids("w", repeated)].concat();
        graph.lessons.insert("c", Lesson { triggers: twice, ..lesson("C.", "w") });
        let findings = validate_graph(&graph, None).findings;
        let of = |code: &str| findings.iter().filter(|f| f.code == code).map(|f| f.message.clone()).collect::<Vec<_>>();
        (of("DANGLING_TOPIC").len() + of("DANGLING_TRIGGER").len(), of("DUPLICATE_TRIGGER_REF").len(), of("TOO_MANY_WRONG_REFS"))
    };
    assert_eq!(found(10_000, 0), (10_000, 1, vec![]));
    let more = |count: usize| format!("{count} more wrong references are not listed.");
    assert_eq!(found(10_001, 0), (10_000, 1, vec![more(1)]));
    // Lesson b has the first of the repeated ones.
    assert_eq!(found(20, 12_000), (10_000, 10_000, vec![more(14_020), more(2001)]));
}

fn graph_text(id: &str, triggers: &str) -> Json {
    let lesson = format!(r#"{{"rule":"R.","topics":["t"],"triggers":[{triggers}],"evidence":[],"status":"active","createdAt":"2026-01-01"}}"#);
    parse_json(&format!(r#"{{"version":2,"lessons":{{"{id}":{lesson}}},"topics":{{}},"triggers":{{}}}}"#)).unwrap()
}

/// Each message names its place, and with it the id.
#[test]
fn a_long_id_is_refused_without_a_look_at_its_record() {
    assert!(parse_graph(&graph_text(&"a".repeat(300), &format!("\"{}\"", "b".repeat(300)))).is_ok());
    let refused = parse_graph(&graph_text(&"a".repeat(301), &["1"; 5000].join(","))).unwrap_err();
    assert_eq!(refused.to_string(), format!("lessons: The id \"{}…\" has more than 300 characters", "a".repeat(40)));
    let refused = parse_graph(&graph_text("a", &format!("\"{}\"", "b".repeat(301)))).unwrap_err();
    assert_eq!(refused.to_string(), "lessons.a.triggers.0: id has more than 300 characters");
}

#[test]
fn a_graph_with_many_mistakes_lists_the_first_hundred() {
    let issues = |count: usize| parse_graph(&graph_text("a", &vec!["1"; count].join(","))).unwrap_err();
    assert_eq!((issues(100).first.len(), issues(100).more), (100, 0));
    let many = issues(50_000);
    assert_eq!((many.first.len(), many.more), (100, 49_900));
    assert!(many.to_string().ends_with("lessons.a.triggers.99: Invalid input: expected string, received number; and 49900 more"));
}

#[test]
fn an_id_that_could_not_be_read_again_is_not_saved() {
    let dir = TempDir::new();
    let save = |length: usize| mutate_graph(&dir.path(), None, |graph| {
        graph.topics.insert("t".repeat(length), Topic { summary: "T.".into() });
        Ok(())
    });
    save(300).unwrap();
    let before = dir.read(".oncebit/lessons.json");
    let refused = save(301).unwrap_err();
    assert!(refused.message.contains("has more than 300 characters"), "{refused}");
    assert_eq!(dir.read(".oncebit/lessons.json"), before);
}
