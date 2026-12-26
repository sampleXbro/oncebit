//! Small files that would become very large in memory. They may come with a cloned project.
use oncebit::lessons::finding::Finding;
use oncebit::js::{Json, parse_json};
use oncebit::lessons::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, mutate::mutate_graph, parse_graph};
use oncebit::lessons::init::hook_scaffold::{HookOutcome, wire_recall_hook};
use oncebit::lessons::legacy::{Existing, ImportOptions, import_legacy};
use oncebit::lessons::linear::cache::{Cache, MAX_STATES};
use oncebit::lessons::validate::validate_graph;
use oncebit::yaml;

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
    let before = dir.read(".agentsmesh/lessons/lessons.json");
    let refused = save(301).unwrap_err();
    assert!(refused.message.contains("has more than 300 characters"), "{refused}");
    assert_eq!(dir.read(".agentsmesh/lessons/lessons.json"), before);
}

const REPLACE: ImportOptions = ImportOptions { existing: Existing::Replace, migrated_at: "2026-01-01", keep_old_store: false };

fn old_topic(topic: &str, file: &str) -> String {
    format!("  - {{topic: {topic}, file: .agentsmesh/lessons/{file}big.md, summary: S, triggers: {{file_globs: [], command_patterns: [], keywords: [k]}}}}\n")
}

/// The name of the topic and its file go into every lesson.
#[test]
fn an_old_store_with_long_names_is_refused() {
    let dir = TempDir::new();
    let try_store = |clusters: &str, text: &str| {
        dir.write(".agentsmesh/lessons/index.yaml", &format!("version: 1\nclusters:\n{clusters}"));
        dir.write(".agentsmesh/lessons/big.md", text);
        import_legacy(&dir.path(), &REPLACE).map(|report| report.imported.lessons).map_err(|refused| refused.message)
    };
    let rules = |count: usize| format!("## Rules\n\n{}", (0..count).map(|i| format!("- R{i}.\n")).collect::<String>());
    let refused = |result: Result<usize, String>| result.is_err_and(|message| message.contains("64 MB") && message.len() < 1000);
    assert!(refused(try_store(&old_topic(&"t".repeat(50_000), ""), &rules(700))), "topic");
    assert!(refused(try_store(&old_topic("t", &"./".repeat(20_000)), &rules(1700))), "file");
    // Without a rule there is no copy, but each topic reads the whole file.
    assert!(refused(try_store(&old_topic("t", "").repeat(70), &"Prose. ".repeat(150_000))), "prose");
    let evidence = format!("## Rules\n\n{}", format!("- R. (Evidence {})\n", vec!["L1"; 1000].join(", ")).repeat(3000));
    assert!(refused(try_store(&old_topic("t", ""), &evidence)), "evidence");
    assert_eq!(try_store(&old_topic(&"t".repeat(200), &"./".repeat(100)), &rules(100)), Ok(100));
}

#[test]
fn an_old_store_with_many_mistakes_lists_the_first_hundred() {
    let dir = TempDir::new();
    let index = |count: usize| format!("version: 1\nclusters: [{}]\n", vec!["1"; count].join(", "));
    let refused = |count: usize| {
        dir.write(".agentsmesh/lessons/index.yaml", &index(count));
        parse_json(&import_legacy(&dir.path(), &REPLACE).unwrap_err().message).unwrap()
    };
    assert_eq!(refused(100).as_arr().unwrap().len(), 100);
    let many = refused(5000);
    let many = many.as_arr().unwrap();
    assert_eq!((many.len(), many[100].get("message").and_then(Json::as_str)), (101, Some("and 4900 more")));
}

/// Each rule of the old store gets every trigger of its topic.
#[test]
fn an_old_store_with_too_many_copies_is_refused() {
    let dir = TempDir::new();
    let store = |rules: usize, words: usize| {
        let words: Vec<String> = (0..words).map(|i| format!("w{i}")).collect();
        let index = format!(
            "version: 1\nclusters:\n  - topic: big\n    file: .agentsmesh/lessons/topics/big.md\n    summary: S\n    triggers:\n      \
             file_globs: []\n      command_patterns: []\n      keywords: [{}]\n",
            words.join(", ")
        );
        dir.write(".agentsmesh/lessons/index.yaml", &index);
        let rules: String = (0..rules).map(|i| format!("- Rule {i}.\n")).collect();
        dir.write(".agentsmesh/lessons/topics/big.md", &format!("## Rules\n\n{rules}"));
    };
    for existing in [Existing::Replace, Existing::Merge] {
        store(1100, 1000);
        let options = ImportOptions { existing, migrated_at: "2026-01-01", keep_old_store: false };
        let refused = import_legacy(&dir.path(), &options).unwrap_err();
        assert!(refused.message.contains("\"big\"") && refused.message.contains("64 MB"), "{refused}");
        assert!(oncebit::sys::fs::exists(&dir.join(".agentsmesh/lessons/index.yaml")));
    }
    // Many topics may name the same file.
    let long = "word ".repeat(40_000);
    dir.write(".agentsmesh/lessons/topics/big.md", &format!("## Rules\n\n- {long}"));
    let cluster = |i: usize| format!(
        "  - {{topic: t{i}, file: .agentsmesh/lessons/topics/big.md, summary: S, triggers: {{file_globs: [], command_patterns: [], keywords: [k]}}}}\n"
    );
    dir.write(".agentsmesh/lessons/index.yaml", &format!("version: 1\nclusters:\n{}", (0..2000).map(cluster).collect::<String>()));
    let options = ImportOptions { existing: Existing::Replace, migrated_at: "2026-01-01", keep_old_store: false };
    let refused = import_legacy(&dir.path(), &options).unwrap_err();
    assert!(refused.message.contains("\"t335\"") && refused.message.contains("64 MB"), "{refused}");
    store(200, 100);
    let options = ImportOptions { existing: Existing::Replace, migrated_at: "2026-01-01", keep_old_store: false };
    assert_eq!(import_legacy(&dir.path(), &options).unwrap().imported.lessons, 200);
}

/// Each value of the file takes about 60 times its text while it is read.
#[test]
fn a_very_large_yaml_file_is_refused() {
    let text = |length: usize| format!("a: 1 #{}", "x".repeat(length - 6));
    assert!(yaml::parse(&text(2 << 20)).is_ok());
    assert_eq!(yaml::parse(&text((2 << 20) + 1)).map(|_| ()), Err("The file is larger than 2 MB".into()));
}

#[test]
fn a_file_that_is_too_large_is_named_as_such() {
    let dir = TempDir::new();
    let large = format!("a: 1 #{}", "x".repeat(2 << 20));
    dir.write(".agentsmesh/lessons/index.yaml", &large);
    assert_eq!(import_legacy(&dir.path(), &REPLACE).unwrap_err().message, ".agentsmesh/lessons/index.yaml is larger than 2 MB. Nothing was changed.");
    dir.write(".agentsmesh/hooks.yaml", &large);
    let skipped = wire_recall_hook(&dir.path(), None).unwrap();
    assert_eq!(skipped, HookOutcome::Skipped { reason: ".agentsmesh/hooks.yaml is larger than 2 MB".into() });
    assert_eq!(dir.read(".agentsmesh/hooks.yaml"), large);
}

#[test]
fn copies_of_yaml_values_count_with_their_size_in_memory() {
    let copies = |length: usize| yaml::parse(&format!("- &a [{}]\n{}", vec!["1"; length].join(","), "- *a\n".repeat(99)));
    assert!(copies(1000).is_ok());
    assert_eq!(copies(20_000).map(|_| ()), Err("The aliases copy too much text".into()));
}
