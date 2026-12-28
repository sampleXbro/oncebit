//! `--marker`: the file that marks a project of a host, for the folder that gets the first rule.
mod common;
mod hosted;

use common::TempDir;
use hosted::{graph, run, run_at_home};
use oncebit::js::{Json, parse_json};
use std::path::Path;

const GRAPH: &str = ".oncebit/lessons.json";
const HOST: &[&str] = &["--marker", "tool.yaml"];

/// One repository with two packages of the host, one other package, and a checkout inside.
fn place() -> TempDir {
    let dir = TempDir::new();
    for name in ["tmp/keep", "repo/.git/HEAD", "repo/tool.yaml", "repo/a/tool.yaml", "repo/a/src/deep/x.ts", "repo/b/x.ts", "repo/inner/.git/HEAD", "repo/inner/src/x.ts"] {
        dir.write(name, "");
    }
    dir
}

/// The project that a command takes in the folder `below`, relative to the place.
fn root_of(dir: &TempDir, below: &str, args: &[&str]) -> Option<String> {
    let answer = run_at_home(dir, below, &[args, &["status", "--json"]].concat(), "", "home");
    let answer = parse_json(&answer.out).unwrap();
    let root = answer.get("data").and_then(|data| data.get("root")).and_then(Json::as_str)?;
    Some(root.strip_prefix(&dir.join("")).unwrap().to_string())
}

#[test]
fn the_nearest_marker_counts_when_there_are_no_rules() {
    let dir = place();
    for (below, with, without) in [
        ("repo/a/src/deep", "repo/a", "repo"),
        ("repo/a", "repo/a", "repo"),
        ("repo/b", "repo", "repo"),
        // A checkout never uses what lies above it.
        ("repo/inner/src", "repo/inner", "repo/inner"),
    ] {
        assert_eq!(root_of(&dir, below, HOST).as_deref(), Some(with), "{below}");
        assert_eq!(root_of(&dir, below, &["--marker", "other.yaml"]).as_deref(), Some(without), "{below}");
        assert_eq!(root_of(&dir, below, &[]).as_deref(), Some(without), "{below}");
    }
    assert_eq!(root_of(&dir, "tmp", &["--root", "../repo/a/src", "--marker=tool.yaml"]).as_deref(), Some("repo/a"));
}

#[test]
fn rules_come_before_a_marker() {
    let dir = place();
    dir.write(&format!("repo/{GRAPH}"), &graph("top"));
    assert_eq!(root_of(&dir, "repo/a/src/deep", HOST).as_deref(), Some("repo"));
    dir.write(&format!("repo/a/src/{GRAPH}"), &graph("near"));
    assert_eq!(root_of(&dir, "repo/a/src/deep", HOST).as_deref(), Some("repo/a/src"));
}

#[test]
fn without_git_a_marker_on_the_way_up_counts_but_never_the_one_at_home() {
    let dir = place();
    for name in ["home/tool.yaml", "home/plain/src/x", "home/marked/tool.yaml", "home/marked/src/x", "far/tool.yaml", "far/src/x"] {
        dir.write(name, "");
    }
    for (below, want) in [("home/plain/src", None), ("home", None), ("home/marked/src", Some("home/marked")), ("far/src", Some("far"))] {
        assert_eq!(root_of(&dir, below, HOST).as_deref(), want, "{below}");
        assert_eq!(root_of(&dir, below, &[]), None, "{below}");
    }
}

#[test]
fn every_command_takes_the_marked_project() {
    let dir = place();
    let call = |below: &str, args: &[&str], input: &str| {
        let answer = run(&dir, below, &[HOST, args].concat(), input);
        assert_eq!(answer.exit, 0, "{args:?}: {}", answer.err);
        answer.out
    };
    // The glob is typed in a sub-folder and belongs to the package.
    call("repo/a/src", &["add", "Keep it.", "--topic", "t", "--topic-summary", "T.", "--file", "deep/x.ts"], "");
    assert!(dir.read(&format!("repo/a/{GRAPH}")).contains(r#""pattern": "src/deep/x.ts""#));
    assert!(!Path::new(&dir.join("repo/.oncebit")).exists());
    assert_eq!(call("repo/a/src/deep", &["query", "--file", "x.ts"], ""), "Keep it.\n");
    let event = format!(r#"{{"session_id":"s","cwd":"{}","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{{"file_path":"x.ts"}}}}"#, dir.join("repo/a/src/deep"));
    assert!(call("repo", &["hook"], &event).contains("Keep it."));
    // The rules are found without the marker too, so the merge driver and an old hook need none.
    assert_eq!(run(&dir, "repo/a/src/deep", &["query", "--file", "x.ts"], "").out, "Keep it.\n");

    dir.write("repo/c/tool.yaml", "");
    let add = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"lessons_add","arguments":{"rule":"By the server.","topic":"t","topic_summary":"T.","file":"x.ts"}}}"#;
    call("repo", &["mcp", "--root", "c"], &format!("{add}\n"));
    assert!(dir.read(&format!("repo/c/{GRAPH}")).contains("By the server."));
}

#[test]
fn a_marker_is_the_plain_name_of_a_file() {
    let dir = place();
    dir.write(&format!("repo/{GRAPH}"), &graph("top").replace("src/*.ts", "b/*.ts"));
    let edit = r#"{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"b/x.ts"}}"#;
    for (marker, reason) in [("a/tool.yaml", "is no name of a file"), (r"a\tool.yaml", "is no name of a file"), (".", "is no name of a file"), ("..", "is no name of a file"), ("", "--marker needs a value")] {
        let marker = format!("--marker={marker}");
        let answer = run(&dir, "repo", &[&marker, "topics"], "");
        assert!(answer.exit == 2 && answer.out.is_empty() && answer.err.contains("--marker") && answer.err.contains(reason), "{marker}: {}", answer.err);
        let hook = run(&dir, "repo", &["hook", &marker], edit);
        assert_eq!((hook.out.as_str(), hook.err.as_str(), hook.exit), ("", "", 0), "{marker}");
    }
    assert!(run(&dir, "repo", &["hook", "--marker=.tool config"], edit).out.contains("Rule top."));
}
