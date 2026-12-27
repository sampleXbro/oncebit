//! Which project the MCP server serves.
mod common;
mod server;

use common::TempDir;
use server::Server;
use std::process::{Command, Stdio};

const TOPICS: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"lessons_topics","arguments":{}}}"#;

fn graph(topic: &str) -> String {
    format!(r#"{{"version":2,"topics":{{"{topic}":{{"summary":"S."}}}},"triggers":{{}},"lessons":{{}}}}"#)
}

/// Two projects with lessons, a repository without them and a plain folder.
fn place() -> TempDir {
    let dir = TempDir::new();
    dir.write("one/.agentsmesh/lessons/lessons.json", &graph("topic-of-one"));
    dir.write("one/src/a.ts", "");
    dir.write("two/.oncebit/lessons.json", &graph("topic-of-two"));
    dir.write("repository/.git/HEAD", "");
    dir.write("plain/file", "");
    dir
}

#[test]
fn the_folder_then_the_variable_and_before_both_the_argument() {
    let dir = place();
    let full = |name: &str| dir.join(name);
    let cases = [
        ("one", vec![], None, "topic-of-one"),
        ("one/src", vec![], Some(full("two")), "topic-of-one"),
        ("plain", vec![], Some(full("two")), "topic-of-two"),
        ("plain", vec![], Some(full("one/src")), "topic-of-one"),
        ("repository", vec![], Some(full("two")), "topic-of-two"),
        ("plain", vec![], None, "\\\"topics\\\":[]"),
        ("plain", vec![], Some(full("missing")), "\\\"topics\\\":[]"),
        ("plain", vec![], Some(full("plain/file")), "\\\"topics\\\":[]"),
        ("plain", vec![], Some(String::new()), "\\\"topics\\\":[]"),
        ("one", vec!["--root".to_string(), full("two")], Some(full("one")), "topic-of-two"),
        ("plain", vec!["--root=../two".to_string()], None, "topic-of-two"),
        // Named on purpose, so nothing else is tried.
        ("one", vec!["--root".to_string(), full("plain")], Some(full("one")), "\\\"topics\\\":[]"),
    ];
    for (below, args, variable, want) in cases {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut server = Server::start_with(&dir, below, &words, variable.as_deref());
        let answers = server.ask(TOPICS);
        assert!(answers.len() == 1 && answers[0].contains(want), "{below} {args:?} {variable:?}: {answers:?}");
        assert_eq!(server.finish(), (vec![], Some(0)));
    }
}

#[test]
fn a_wrong_root_ends_the_server_with_the_reason() {
    let dir = place();
    for (args, reason) in [
        (&["--root"][..], "--root needs a value"),
        (&["--root="], "--root needs a value"),
        (&["--root", "one", "--root", "two"], "--root was given 2 times"),
        (&["--root", "missing"], "missing is not a folder"),
        (&["--root", "plain/file"], "plain/file is not a folder"),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
        let out = command.arg("mcp").args(args).current_dir(dir.path()).stdin(Stdio::null()).output().unwrap();
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.code() == Some(2) && error.contains(reason) && out.stdout.is_empty(), "{args:?}: {error}");
    }
}

#[test]
fn lessons_are_saved_in_the_project_that_is_served() {
    let dir = place();
    let add = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"lessons_add","arguments":{"rule":"Keep the paths.","topic":"t","new_topic":true,"topic_summary":"S.","trigger_files":["src/a.ts"]}}}"#;
    let mut server = Server::start_with(&dir, "plain", &[], Some(&dir.join("repository")));
    let answers = server.ask(add);
    assert!(answers.len() == 1 && !answers[0].contains("isError"), "{answers:?}");
    assert!(dir.read("repository/.oncebit/lessons.json").contains("Keep the paths."));
    server.finish();
}

/// A typing mistake must not save lessons in another project.
#[test]
fn an_unknown_word_ends_the_server_with_the_reason() {
    let dir = place();
    for (args, reason) in [
        (&["--rot", "one"][..], "Unknown option --rot for `oncebit mcp`. Did you mean --root?"),
        (&["one"], "Unexpected extra argument(s): one — `oncebit mcp` takes no arguments, only options.\nUsage: oncebit mcp [--root <path>]"),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
        let out = command.arg("mcp").args(args).current_dir(dir.path()).stdin(Stdio::null()).output().unwrap();
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.code() == Some(2) && error.contains(reason) && out.stdout.is_empty(), "{args:?}: {error}");
    }
}
