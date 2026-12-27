//! The examples in the lessons guide: each hook starts the program, and its host can read the answer.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json};
use std::io::Write;
use std::process::{Command, Stdio};

const GRAPH: &str = r#"{
    "version": 2, "topics": { "t": { "summary": "T." } },
    "triggers": { "c": { "kind": "command_pattern", "pattern": "npm test" }, "k": { "kind": "keyword", "pattern": "installer" } },
    "lessons": {
        "a": { "rule": "Keep the paths.", "topics": ["t"], "triggers": ["c", "k"], "evidence": [], "status": "active", "createdAt": "2026-01-01" },
        "b": { "rule": "Keep the paths in every task.", "topics": ["t"], "triggers": [], "evidence": [], "status": "active", "createdAt": "2026-01-01", "scope": "always" } }
}"#;

/// An event as its host sends it, where the host looks for the text, and the exit code it wants. An entry with a `bash`
/// line is for Copilot, which has the event names of Cursor.
fn sent(event: &str, copilot: bool) -> (&'static str, &'static [&'static str], i32) {
    const NESTED: &[&str] = &["hookSpecificOutput", "additionalContext"];
    match (event, copilot) {
        ("PreToolUse", _) => (r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"npm test"}}"#, NESTED, 0),
        ("UserPromptSubmit", _) => (r#"{"hook_event_name":"UserPromptSubmit","prompt":"Fix the installer"}"#, NESTED, 0),
        ("PostToolUseFailure", _) => (r#"{"hook_event_name":"PostToolUseFailure","tool_name":"Bash","tool_input":{"command":"npm test"},"error":"boom"}"#, NESTED, 0),
        // It only makes the program forget what it has shown.
        ("SessionStart", _) => (r#"{"hook_event_name":"SessionStart","source":"startup","session_id":"s"}"#, &[], 0),
        ("BeforeAgent", _) => (r#"{"hook_event_name":"BeforeAgent","prompt":"Fix the installer"}"#, NESTED, 0),
        ("sessionStart", false) => (r#"{"hook_event_name":"sessionStart","conversation_id":"c","composer_mode":"agent"}"#, &["additional_context"], 0),
        ("postToolUseFailure", false) => (r#"{"hook_event_name":"postToolUseFailure","tool_name":"Shell","tool_input":{"command":"npm test"},"error_message":"boom"}"#, &["additional_context"], 0),
        ("sessionStart", true) => (r#"{"sessionId":"s","source":"new","initialPrompt":"Fix the installer"}"#, &["additionalContext"], 0),
        ("postToolUseFailure", true) => (r#"{"sessionId":"s","toolName":"bash","toolArgs":{"command":"npm test"},"error":"boom"}"#, &["additionalContext"], 2),
        _ => panic!("no such event is known: {event}"),
    }
}

/// The entries that start a program, below any groups with a matcher.
fn entries(value: &Json) -> Vec<&Json> {
    let below = |entry| if let Some(inner) = Json::get(entry, "hooks") { entries(inner) } else { vec![entry] };
    value.as_arr().unwrap().iter().flat_map(below).collect()
}

/// The words of an entry must be exactly these, in every form that a host knows.
fn starts_the_hook(entry: &Json) {
    let line = |key: &str| entry.get(key).and_then(Json::as_str);
    if let Some(args) = entry.get("args") {
        assert_eq!((line("command"), args), (Some("oncebit"), &Json::strings(["hook"])));
        return;
    }
    assert_eq!(line("command").or(line("bash")), Some("oncebit hook"), "{entry:?}");
    assert_eq!(line("powershell").is_some(), line("bash").is_some());
    assert!(line("powershell").is_none_or(|line| line == "oncebit hook; exit $LASTEXITCODE"), "{entry:?}");
}

fn check(event: &str, entry: &Json) {
    starts_the_hook(entry);
    let (payload, place, code) = sent(event, entry.get("bash").is_some());
    let dir = TempDir::new();
    dir.write(".agentsmesh/lessons/lessons.json", GRAPH);
    let mut hook = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    hook.args(["hook"]).current_dir(dir.path()).env("TMPDIR", dir.path()).env("TEMP", dir.path());
    let mut hook = hook.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    hook.stdin.take().unwrap().write_all(payload.as_bytes()).unwrap();
    let out = hook.wait_with_output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(code), "{event}: {said}");
    if place.is_empty() {
        assert_eq!(said, "", "{event}");
        return;
    }
    let answer = parse_json(said.trim()).unwrap();
    let text = place.iter().try_fold(&answer, |value, key| value.get(key)).and_then(Json::as_str);
    let want = if event.ends_with("Failure") { "just failed" } else { "Keep the paths" };
    assert!(text.is_some_and(|text| text.contains(want)), "{event}: {said}");
}

/// Checks the hooks of a page. Returns the number of agents and of entries.
fn check_page(path: &str) -> (usize, usize) {
    let page = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let blocks = page.split("```json\n").skip(1).map(|block| parse_json(block.split("```").next().unwrap()).unwrap());
    let (mut hosts, mut checked) = (0, 0);
    for block in blocks {
        if block.get("args").is_some() {
            starts_the_hook(&block);
        }
        for (event, hooks) in block.get("hooks").and_then(Json::as_obj).into_iter().flat_map(|events| events.iter()) {
            let entries = entries(hooks);
            entries.iter().for_each(|entry| check(event, entry));
            checked += entries.len();
        }
        hosts += usize::from(block.get("hooks").is_some());
    }
    (hosts, checked)
}

#[test]
fn each_hook_of_the_guide_gives_its_host_an_answer() {
    assert_eq!(check_page("docs/lessons.md"), (5, 13), "Claude Code, Codex, Cursor, Gemini CLI and Copilot");
}

#[test]
fn each_hook_on_the_website_gives_its_host_an_answer() {
    let counts = ["claude-code", "codex", "cursor", "gemini-cli", "github-copilot"].map(|name| check_page(&format!("website/content/agents/{name}.md")));
    assert_eq!(counts, [(1, 4), (1, 3), (1, 2), (1, 2), (1, 2)]);
}
