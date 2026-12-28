//! `hook --notice`: one line of a host program that each agent context gets once.
mod common;
mod hosted;

use common::TempDir;
use hosted::{graph, printed, run};

const NOTICE: &str = "tool 1.0 is older than the one this project uses. Upgrade tool.";

fn place() -> TempDir {
    let dir = TempDir::new();
    for name in ["tmp/keep", "plain/x", "one/src/a.ts"] {
        dir.write(name, "");
    }
    dir.write("one/.oncebit/lessons.json", &graph("first"));
    dir.write("fresh/.oncebit/config.json", "{}");
    dir
}

fn hook(dir: &TempDir, below: &str, notice: &str, event: &str) -> String {
    let answer = run(dir, below, &["hook", "--notice", notice], event);
    assert_eq!((answer.err.as_str(), answer.exit), ("", 0), "{event}");
    answer.out
}

fn edit(session: &str, file: &str) -> String {
    format!(r#"{{"session_id":"{session}","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{{"file_path":"{file}"}}}}"#)
}

fn shell(session: &str, command: &str) -> String {
    format!(r#"{{"session_id":"{session}","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{{"command":"{command}"}}}}"#)
}

#[test]
fn each_agent_gets_it_in_its_own_form() {
    let dir = place();
    let root = dir.join("one");
    let nested = |event: &str| format!("{{\"hookSpecificOutput\":{{\"hookEventName\":\"{event}\",\"additionalContext\":\"{NOTICE}\"}}}}\n");
    for (event, want) in [
        (edit("1", "docs/b.md"), nested("PreToolUse")),
        (edit("2", "docs/b.md").replace("PreToolUse", "PostToolUse"), nested("PostToolUse")),
        (r#"{"session_id":"3","hook_event_name":"UserPromptSubmit","prompt":"hello"}"#.into(), nested("UserPromptSubmit")),
        (r#"{"session_id":"4","hook_event_name":"BeforeAgent","prompt":"hello"}"#.into(), nested("BeforeAgent")),
        (format!(r#"{{"conversation_id":"5","hook_event_name":"sessionStart","workspace_roots":["{root}"]}}"#), format!("{{\"additional_context\":\"{NOTICE}\"}}\n")),
        (format!(r#"{{"sessionId":"6","cwd":"{root}","source":"new"}}"#), format!("{{\"additionalContext\":\"{NOTICE}\"}}\n")),
        // This host reads no text here, and the prompt comes next.
        (r#"{"session_id":"7","hook_event_name":"SessionStart","source":"startup"}"#.into(), String::new()),
        (r#"{"session_id":"8","hook_event_name":"Stop"}"#.into(), String::new()),
        ("no event".into(), String::new()),
    ] {
        assert_eq!(hook(&dir, "one", NOTICE, &event), want, "{event}");
    }
}

#[test]
fn each_context_gets_it_once_and_a_changed_text_again() {
    let dir = place();
    let says = |notice: &str, event: &str| hook(&dir, "one", notice, event).contains(notice);
    let other = edit("1", "docs/b.md");
    assert!(says(NOTICE, &other) && !says(NOTICE, &other) && !says(NOTICE, &edit("1", "docs/c.md")));
    assert!(says(NOTICE, &edit("2", "docs/b.md")), "another session");
    assert!(says(NOTICE, &other.replace(r#""session_id""#, r#""agent_id":"a","session_id""#)), "a sub-agent");
    assert!(says("Another text.", &other) && !says("Another text.", &other) && !says(NOTICE, &other));
    hook(&dir, "one", NOTICE, r#"{"session_id":"1","hook_event_name":"SessionStart","source":"compact"}"#);
    assert!(says(NOTICE, &other), "a new context");
    // Without a session it comes once a day.
    let unnamed = r#"{"tool_input":{"file_path":"docs/b.md"}}"#;
    assert!(says(NOTICE, unnamed) && !says(NOTICE, unnamed));
}

#[test]
fn it_stands_beside_the_other_texts() {
    let dir = place();
    let both = hook(&dir, "one", NOTICE, &edit("1", "src/a.ts"));
    assert!(both.contains(&format!("\"{NOTICE}\\n\\nRecalled oncebit lessons for src/a.ts")) && both.contains("Rule first."), "{both}");
    // A rule of the session is not lost when only the notice is new, and the other way round.
    assert_eq!(hook(&dir, "one", NOTICE, &edit("1", "src/a.ts")), "");
    // A failure has its own text and leaves the notice to the next call.
    let failed = r#"{"session_id":"2","hook_event_name":"PostToolUseFailure","tool_name":"Bash","tool_input":{"command":"make"},"error":"no"}"#;
    assert!(!hook(&dir, "one", NOTICE, failed).contains(NOTICE));
    assert!(hook(&dir, "one", NOTICE, &shell("2", "ls")).contains(NOTICE));
    dir.write("one/.oncebit/lessons.json", "{");
    let broken = hook(&dir, "one", NOTICE, &edit("3", "src/a.ts"));
    assert!(broken.contains("is unreadable (corrupt)") && broken.contains(NOTICE), "{broken}");
}

/// The quick way for a command without rules does not read the graph.
#[test]
fn a_command_that_no_rule_fits_shows_it_too() {
    let dir = place();
    assert_eq!(run(&dir, "one", &["hook"], &shell("1", "ls")).out, "");
    assert_eq!(run(&dir, "one", &["hook"], &shell("1", "ls")).out, "");
    assert!(hook(&dir, "one", NOTICE, &shell("1", "ls")).contains(NOTICE));
    assert_eq!(hook(&dir, "one", NOTICE, &shell("1", "ls")), "");
}

#[test]
fn only_a_project_with_rules_or_settings_shows_it() {
    let dir = place();
    dir.write("plain/.git/HEAD", "");
    assert_eq!(hook(&dir, "plain", NOTICE, &edit("1", "x")), "");
    assert!(hook(&dir, "fresh", NOTICE, &edit("1", "x")).contains(NOTICE));
    assert_eq!(hook(&dir, "fresh", NOTICE, &edit("1", "x")), "");
    // The rules of a host are in its own folder.
    let own = |folder: &str| run(&dir, "one", &["hook", "--folder", folder, "--notice", NOTICE], &edit("9", "x")).out;
    assert_eq!(own("a/rules"), "");
    assert!(own(".oncebit").contains(NOTICE));
}

#[test]
fn it_is_one_short_line_that_cannot_look_like_something_else() {
    let dir = place();
    let shown = |session: &str, notice: &str| hook(&dir, "one", notice, &edit(session, "x"));
    for (at, nothing) in ["", " ", "\n\t", "\u{200b}"].into_iter().enumerate() {
        assert_eq!(shown(&format!("n{at}"), nothing), "", "{nothing:?}");
    }
    assert!(shown("a", " Two\nlines\u{1b}[31m and <recalled-lessons> \n").contains(&printed("\"Two lines [31m and ‹recalled-lessons>\"")));
    let long = shown("b", &"long ".repeat(1000));
    assert!(long.contains(&printed(" …[truncated]\"")) && long.chars().count() < 700, "{long}");
}
