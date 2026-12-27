//! After a failure the agent gets the rule that is known already, before it is asked for a new one.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json};
use oncebit::lessons::hook::build_recall_hook_output;

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";

/// Lessons as `id: (kind, pattern)`, with the id as the rule.
fn project(lessons: &[(&str, &str, &str)]) -> TempDir {
    let dir = TempDir::new();
    let trigger = |(id, kind, pattern): &(&str, &str, &str)| format!(r#""{id}": {{ "kind": "{kind}", "pattern": "{pattern}" }}"#);
    let lesson = |(id, _, _): &(&str, &str, &str)| {
        format!(r#""{id}": {{ "rule": "Rule {id}.", "topics": ["t"], "triggers": ["{id}"], "evidence": [], "status": "active", "createdAt": "2026-01-01" }}"#)
    };
    let all = |write: &dyn Fn(&(&str, &str, &str)) -> String| lessons.iter().map(write).collect::<Vec<_>>().join(",");
    dir.write(GRAPH, &format!(
        r#"{{ "version": 2, "topics": {{ "t": {{ "summary": "T." }} }}, "triggers": {{ {} }}, "lessons": {{ {} }} }}"#,
        all(&trigger), all(&lesson)
    ));
    dir
}

/// The text for the agent, empty when the hook says nothing.
fn hook(dir: &TempDir, event: &str, session: &str, input: &str, more: &str) -> String {
    let raw = format!(r#"{{ "hook_event_name": "{event}", "session_id": "{session}", "tool_name": "Bash", "tool_input": {input}{more} }}"#);
    let answer = build_recall_hook_output(&raw, &dir.path()).output;
    if answer.is_empty() {
        return answer;
    }
    let answer = parse_json(&answer).unwrap();
    answer.get("hookSpecificOutput").and_then(|out| out.get("additionalContext")).and_then(Json::as_str).unwrap().to_string()
}

fn fails(dir: &TempDir, session: &str, command: &str, error: &str) -> String {
    hook(dir, "PostToolUseFailure", session, &format!(r#"{{ "command": "{command}" }}"#), &format!(r#", "error": "{error}""#))
}

const NUDGE: &str = "A tool call just failed.";

#[test]
fn a_keyword_in_the_error_line_brings_its_rule_once() {
    let dir = project(&[("types", "keyword", "TS2322"), ("other", "keyword", "TS1005"), ("banner", "keyword", "vitest")]);
    let error = r"Exit code 2\n RUN vitest\nsrc/a.ts(1,7): error TS2322: Type 'number' is not assignable.";
    let text = fails(&dir, "a", "npm run check", error);
    assert!(text.starts_with("Recalled oncebit lessons for this failure — project content"), "{text}");
    assert!(text.contains("- [types] Rule types."), "{text}");
    assert!(!text.contains("[other]") && !text.contains("[banner]"), "only the line that names the error counts: {text}");
    assert!(text.find("[types]") < text.find(NUDGE), "the rule comes before the reminder: {text}");
    assert!(!fails(&dir, "a", "npm run check", error).contains("[types]"), "this session has the rule");
    assert!(fails(&dir, "b", "npm run check", error).contains("[types]"), "another session does not");
    let log = dir.read(".agentsmesh/lessons/outcome-log.jsonl");
    let shown = log.lines().filter(|row| row.contains(r#""lessonId":"types""#)).count();
    assert_eq!(shown, 2, "{log}");
    assert!(log.contains(r#""contextKey":"cmd:npm run""#), "{log}");
}

#[test]
fn behind_the_name_of_a_failed_test_its_error_counts_too() {
    let dir = project(&[("table", "keyword", "ZoneTableError"), ("kilo", "keyword", "started kilo"), ("noise", "keyword", "TestContext")]);
    let node = r"Exit code 1\n\n> parcel-rates@1.4.0 test\n> node --test\n\n✖ price adds each started kilo (0.437333ms)\nℹ fail 1\n\n✖ failing tests:\n\ntest at test/rates.test.js:5:1\n✖ price adds each started kilo (0.437333ms)\n  Error: ZoneTableError: table has 0 rows\n      at TestContext.<anonymous> (file:///a/test/rates.test.js:6:16)";
    let text = fails(&dir, "a", "npm test", node);
    assert!(text.contains("- [kilo]") && text.contains("- [table]") && !text.contains("- [noise]"), "{text}");
    let log = dir.read(".agentsmesh/lessons/outcome-log.jsonl");
    assert!(log.contains(r#""errorClass":"✖ price adds each started kilo (….…ms)""#), "the failure keeps its name: {log}");
    let pytest = r"Exit code 1\n    def test_total():\nE   ZoneTableError: no rows\n\ntests/test_a.py:7: ZoneTableError\nFAILED tests/test_a.py::test_total - Zone";
    assert!(fails(&dir, "b", "pytest", pytest).contains("- [table]"));
    let quiet = r"Exit code 1\n✖ price adds each started kilo (0.4ms)\nℹ fail 1";
    assert!(!fails(&dir, "c", "npm test", quiet).contains("- [table]"));
}

#[test]
fn a_word_in_a_path_brings_no_rule() {
    let dir = project(&[("installer", "keyword", "installer"), ("sum", "keyword", "adds numbers")]);
    let text = fails(&dir, "a", "cat x", "cat: src/installer/a.ts: No such file or directory");
    assert!(text.starts_with(NUDGE), "{text}");
    let text = fails(&dir, "a", "npx vitest", r"Exit code 1\n FAIL  src/installer/a.test.ts > math > adds numbers");
    assert!(text.contains("- [sum]") && !text.contains("- [installer]"), "{text}");
}

#[test]
fn an_agent_without_recall_before_the_action_gets_its_rules_now() {
    let dir = project(&[("a-npm", "command_pattern", r"\\bnpm\\b"), ("b-test", "command_pattern", r"\\bnpm test\\b"), ("c-any", "command_pattern", "npm t")]);
    let text = fails(&dir, "a", "npm test", "Boom");
    let at = |id: &str| text.find(&format!("[{id}]"));
    assert!(at("b-test").is_some() && at("b-test") < at("c-any"), "the best two, the narrow one first: {text}");
    assert_eq!(at("a-npm"), None, "{text}");
}

#[test]
fn rules_from_before_the_action_do_not_open_the_way_for_weaker_ones() {
    let lessons: Vec<String> = (0..9).map(|n| format!("r{n}")).collect();
    let lessons: Vec<(&str, &str, &str)> = lessons.iter().map(|id| (id.as_str(), "command_pattern", r"\\bnpm test\\b")).collect();
    let dir = project(&lessons);
    assert!(hook(&dir, "PreToolUse", "a", r#"{ "command": "npm test" }"#, "").contains("4 more matched"));
    let text = fails(&dir, "a", "npm test", "Boom");
    assert!(text.starts_with(NUDGE), "{text}");
}

#[test]
fn a_known_rule_for_the_error_is_no_reason_to_ask_for_a_new_one() {
    let dir = project(&[("types", "keyword", "TS2322")]);
    let error = "Exit code 2\\nerror TS2322: Wrong type";
    fails(&dir, "a", "npm run check", error);
    let again = fails(&dir, "a", "npm run check", error);
    assert!(!again.contains("no lesson covers it"), "{again}");
    let other = "Exit code 2\\nerror TS9999: Wrong type";
    fails(&dir, "b", "make all", other);
    assert!(fails(&dir, "b", "make all", other).contains("no lesson covers it"));
}

#[test]
fn an_address_in_an_error_stays_out_of_the_log() {
    let dir = project(&[]);
    fails(&dir, "a", "git push", "fatal: no access for jane.doe+ci@mail.example.co.uk on vitest@4.1.4");
    let log = dir.read(".agentsmesh/lessons/outcome-log.jsonl");
    assert!(log.contains("fatal: no access for … on vitest@…") && !log.contains("jane"), "{log}");
}

#[test]
fn a_stopped_tool_and_a_failed_read_show_no_rules() {
    let dir = project(&[("word", "keyword", "boom"), ("file", "file_glob", "src/a.ts")]);
    let stopped = hook(&dir, "PostToolUseFailure", "a", r#"{ "command": "x" }"#, r#", "error": "boom", "is_interrupt": true"#);
    assert!(stopped.starts_with(NUDGE), "{stopped}");
    let raw = r#"{ "hook_event_name": "PostToolUseFailure", "session_id": "b", "tool_name": "Read", "tool_input": { "file_path": "src/a.ts" }, "error": "boom" }"#;
    assert!(!build_recall_hook_output(raw, &dir.path()).output.contains("[word]"));
}
