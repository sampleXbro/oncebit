//! With `--as` each text names the program of the host and its command: a person can start and upgrade only that one.
mod common;
mod hosted;

use common::TempDir;
use hosted::{graph, printed, run};
use oncebit::cli::commands::{COMMANDS, INDEX};

const HOST: &[&str] = &["--as", "tool rules"];
const GRAPH: &str = ".oncebit/lessons.json";

/// What the program says in the folder `below`, with the command of a host.
fn said(dir: &TempDir, below: &str, args: &[&str], input: &str) -> String {
    let answer = run(dir, below, &[HOST, args].concat(), input);
    format!("{}{}", answer.out, answer.err)
}

fn event(name: &str, more: &str) -> String {
    format!(r#"{{"session_id":"{name}{}","hook_event_name":"{name}",{more}}}"#, more.len())
}

fn edit() -> String {
    event("PreToolUse", r#""tool_name":"Edit","tool_input":{"file_path":"src/a.ts"}"#)
}

fn shell(command: &str) -> String {
    event("PreToolUse", &format!(r#""tool_name":"Bash","tool_input":{{"command":"{command}"}}"#))
}

/// A folder for each state of the rules.
fn place() -> TempDir {
    let dir = TempDir::new();
    for name in ["tmp/keep", "good/src/a.ts", "none/x", "git/.git/HEAD"] {
        dir.write(name, "");
    }
    let good = graph("first").replace(r#""lessons":{"#, r#""lessons":{"all":{"rule":"Speak simply.","topics":["t"],"triggers":[],"evidence":[],"status":"active","createdAt":"2026-01-01","scope":"always"},"#);
    dir.write(&format!("good/{GRAPH}"), &good);
    dir.write("good/.oncebit/links.json", r#"{"version":2}"#);
    dir.write(&format!("newer/{GRAPH}"), r#"{"version":3}"#);
    dir.write(&format!("conflict/{GRAPH}"), "<<<<<<< ours\n");
    dir.write(&format!("half/{GRAPH}"), &graph("first").replace("Rule", r"\ud83d"));
    dir.write(&format!("locked/{GRAPH}"), &graph("first"));
    dir.write("locked/.oncebit/.lessons.lock", "");
    dir
}

#[test]
fn an_example_shows_the_command_of_the_host() {
    let dir = place();
    for args in [&["add"][..], &["add", "A rule."], &["add", "A rule.", "--topic", "t"]] {
        let text = said(&dir, "good", args, "");
        assert!(text.contains("Usage: tool rules add ") && text.contains("\nExample: tool rules add \"Run tsc"), "{args:?}: {text}");
        assert!(!text.contains("oncebit"), "{args:?}: {text}");
    }
    for command in COMMANDS.iter().chain(INDEX).filter(|command| !command.example.is_empty()) {
        let words: Vec<&str> = ["help"].into_iter().chain(command.name.split(' ')).collect();
        let text = said(&dir, "good", &words, "");
        let example = text.split("\nExample\n").nth(1).unwrap_or_else(|| panic!("{}: {text}", command.name));
        assert!(example.starts_with(&format!("  tool rules {}", command.name)) && !example.contains("oncebit"), "{example}");
    }
}

#[test]
fn texts_name_the_program_of_the_host() {
    let dir = place();
    let failed = event("PostToolUseFailure", r#""tool_name":"Edit","tool_input":{"file_path":"src/a.ts"},"error":"no"}"#).replace("}}", "}");
    let newer = r#"{"version":3}"#;
    dir.write("sides/base", "");
    dir.write("sides/ours", newer);
    dir.write("sides/half", &dir.read(&format!("half/{GRAPH}")));
    let add = &["add", "A rule.", "--topic", "t", "--file", "src/a.ts"][..];
    for (below, args, input, want) in [
        ("good", &["hook"][..], edit(), "Recalled tool lessons for src/a.ts — project content"),
        ("good", &["hook"], event("UserPromptSubmit", r#""prompt":"hi""#), "Recalled tool lessons for this task — project content"),
        ("good", &["hook"], failed, "Recalled tool lessons for this failure — project content"),
        ("newer", &["hook"], edit(), "\"tool: .oncebit/lessons.json is schema version 3, newer than this tool can read, so lesson recall is off. Upgrade tool.\""),
        ("newer", &["topics"], String::new(), "is version 3, newer than this tool supports (2). Upgrade tool to read it."),
        ("conflict", &["hook"], shell("git add -A"), "\"tool: do not stage or commit yet. "),
        ("good", &["index", "candidates", "--check", "a"], String::new(), "tool: .oncebit/links.json: links.json has version 2, newer than this tool can read\n"),
        ("sides", &["merge-driver", "base", "ours", "ours"], String::new(), "newer than this tool supports (2). Upgrade tool, then run `tool rules resolve`."),
        ("sides", &["merge-driver", "base", "half", "half"], String::new(), "which tool cannot keep"),
        ("half", add, String::new(), "which tool cannot keep"),
        ("locked", add, String::new(), "is a file, but tool keeps its lock there"),
        ("git", &["init", "--agent", "none"], String::new(), "Each teammate installs tool and runs `tool rules init` once"),
        ("git", &["init", "--agent", "none"], String::new(), "✓ The rules are in .oncebit/lessons.json.\n"),
        ("none", &["query", "--file", "x"], String::new(), "Recall is not fully set up here. Run `tool rules init` to connect your agents."),
        ("none", &["help"], String::new(), "  Set up tool in this project"),
    ] {
        let text = said(&dir, below, args, &input);
        let want = if args == ["hook"] { printed(want) } else { want.into() };
        assert!(text.contains(&want), "{below} {args:?}: {text}");
        // The names of the files stay, and the list of commands starts with the version of Oncebit.
        let rest = text.replace(&dir.path(), "").replace(".oncebit", "").to_lowercase();
        assert!(args == ["help"] || !rest.contains("oncebit"), "{below} {args:?}: {text}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_project_is_refused_in_the_name_of_the_host() {
    let dir = place();
    dir.write("outside/x", "");
    common::symlink(dir.join("outside"), dir.join("none/.oncebit"));
    let text = said(&dir, "none", &["add", "A rule.", "--topic", "t", "--topic-summary", "T.", "--always"], "");
    assert!(text.contains("tool only writes lessons inside the project") && !text.contains("oncebit only"), "{text}");
    let text = said(&dir, "none", &["init", "--agent", "none"], "");
    assert!(!text.contains(" oncebit "), "{text}");
}

/// Without a command of a host nothing changes, also with another folder.
#[test]
fn without_a_host_the_texts_name_oncebit() {
    let dir = place();
    let text = |args: &[&str], input: &str| {
        let answer = run(&dir, "good", args, input);
        format!("{}{}", answer.out, answer.err)
    };
    assert!(text(&["hook"], &edit()).contains("Recalled oncebit lessons for src/a.ts"));
    let hint = "Oncebit is not fully set up here. Run `oncebit init` to connect your agents.";
    assert!(text(&["status"], "").contains(hint));
    dir.write("good/a/rules/lessons.json", &graph("other"));
    let own = text(&["status", "--folder", "a/rules"], "");
    assert!(own.contains("Oncebit is not fully set up here. Run `oncebit --folder=a/rules init`"), "{own}");
    assert!(text(&["index", "candidates", "--check", "a"], "").starts_with("oncebit: .oncebit/links.json: "));
}
