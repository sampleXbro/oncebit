//! What a host program can set for a run: the folder to work in, the folder of the rules and its own command.
mod common;
mod hosted;

use common::TempDir;
use hosted::{OWN, graph, place, run};
use std::path::Path;

fn payload(dir: &TempDir, below: &str) -> String {
    format!(
        r#"{{"session_id":"s","cwd":"{}","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{{"file_path":"src/a.ts"}}}}"#,
        dir.join(below)
    )
}

#[test]
fn every_command_can_work_in_another_folder() {
    let dir = place();
    for (args, want) in [
        (&["query", "--file", "src/a.ts", "--root", "../one"][..], "Rule first."),
        // In front of the command too, as a host puts it.
        (&["--root=../two", "query", "--file", "src/a.ts"], "Rule second."),
        (&["--root", "../two", "query", "--file", "src/a.ts"], "Rule second."),
        (&["--root=../two/src", "query", "--file", "a.ts"], "Rule second."),
        (&["topics", "--root", "../one"], "t"),
        (&["index", "query", "--project", "--file", "src/a.ts", "--root", "../one"], "[]"),
        (&["index", "validate", "--db", "own.oncebit", "--root", "../two"], "own.oncebit"),
    ] {
        let answer = run(&dir, "plain", args, "");
        assert!(format!("{}{}", answer.out, answer.err).contains(want), "{args:?}: {}{}", answer.out, answer.err);
    }
    assert_eq!(run(&dir, "plain", &["init", "--agent", "none", "--root", "../two"], "").exit, 0);
    assert!(Path::new(&dir.join("two/.oncebit/config.json")).exists() && !Path::new(&dir.join("plain/.oncebit")).exists());
}

#[test]
fn a_wrong_folder_is_refused_and_a_hook_stays_silent() {
    let dir = place();
    // Longer than a pipe holds: a hook that ends before it has read all of it breaks the pipe of the agent.
    let long = payload(&dir, "one") + &" ".repeat(200_000);
    for (args, reason) in [
        (&["--root", "missing"][..], "missing is not a folder"),
        (&["--root", "one/src/a.ts"], "one/src/a.ts is not a folder"),
        (&["--root"], "--root needs a value"),
        (&["--folder", "../rules"], "--folder"),
        (&["--folder", "/rules"], "--folder"),
        (&["--folder", "a/../b"], "--folder"),
        (&["--folder", ".git/rules"], "--folder"),
        (&["--folder", "a b"], "--folder"),
        (&["--as", "x; rm"], "--as"),
        (&["--as", "`x`"], "--as"),
    ] {
        let answer = run(&dir, ".", &[&["topics"], args].concat(), "");
        assert!(answer.exit == 2 && answer.err.contains(reason) && answer.out.is_empty(), "{args:?}: {}", answer.err);
        if args.len() == 2 {
            let hook = run(&dir, ".", &[&["hook"], args].concat(), &long);
            assert_eq!((hook.out.as_str(), hook.err.as_str(), hook.exit), ("", "", 0), "{args:?}");
        }
    }
}

#[test]
fn a_hook_with_a_folder_works_there_whatever_the_payload_names() {
    let dir = place();
    let ask = |root: &str, below: &str| run(&dir, ".", &["hook", "--root", root], &payload(&dir, below)).out;
    assert!(ask("two", "two").contains("Rule second."));
    // The path of the payload starts from its own folder, so it is no file of this project.
    assert_eq!(ask("two", "one"), "");
    assert_eq!(ask("plain", "one"), "");
    let without = format!(r#"{{"tool_input":{{"file_path":"{}"}}}}"#, dir.join("one/src/a.ts"));
    assert!(run(&dir, "plain", &["hook", "--root", "../one"], &without).out.contains("Rule first."));
}

#[test]
fn the_rules_can_lie_in_a_folder_of_the_host() {
    let dir = place();
    let host = ["--folder=.host/rules", "--as=host rules"];
    let ask = |args: &[&str], input: &str| run(&dir, "one", &[&host, args].concat(), input);
    let shown = ask(&["query", "--file", "src/a.ts"], "").out;
    assert!(shown.contains("Rule hosted.") && !shown.contains("Rule first."), "{shown}");
    assert!(ask(&["hook"], &payload(&dir, "one")).out.contains("Rule hosted."));
    // The rules of the two folders are no repetition of each other.
    assert!(run(&dir, "one", &["hook"], &payload(&dir, "one")).out.contains("Rule first."));
    assert_eq!(ask(&["add", "Keep the paths.", "--topic", "t", "--keyword", "paths"], "").exit, 0);
    assert!(dir.read("one/.host/rules/lessons.json").contains("Keep the paths."));
    assert!(!dir.read("one/.oncebit/lessons.json").contains("Keep the paths."));
    dir.write("one/.host/rules/links.json", r#"[{"id":"hosted","check":"tests.a"}]"#);
    assert_eq!(ask(&["index", "candidates", "--check", "tests.a"], "").out.trim(), r#"["hosted"]"#);
}

#[test]
fn a_new_folder_of_a_host_gets_everything_that_belongs_to_the_rules() {
    let dir = TempDir::new();
    dir.write("tmp/keep", "");
    dir.write("new/.git/HEAD", "");
    let made = run(&dir, "new", &["init", "--agent", "none", "--folder", "a/rules/", "--as", "host rules"], "");
    assert_eq!(made.exit, 0, "{}", made.err);
    let mut files: Vec<String> = std::fs::read_dir(dir.join("new/a/rules")).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    assert_eq!(files, [".gitattributes", ".gitignore", "config.json", "lessons.json"]);
    assert!(!Path::new(&dir.join("new/.oncebit")).exists());
    assert!(made.out.contains("host rules query --file <path>") && !made.out.contains("oncebit query"), "{}", made.out);
    // An agent would start Oncebit without the settings of the host.
    let agent = run(&dir, "new", &["init", "--agent", "claude", "--folder", "a/rules"], "");
    assert!(agent.exit == 2 && agent.err.contains("--agent none"), "{}", agent.err);
}

#[test]
fn texts_name_the_command_of_the_host() {
    let dir = place();
    dir.write("broken/.host/rules/lessons.json", "<<<<<<< ours\n");
    let host = ["--folder", OWN, "--as", "host rules"];
    for (below, args, want) in [
        ("one", &["show", "nothing"][..], "Run `host rules topics` to list topics"),
        ("one", &["frob"], "Run `host rules --help` to see all commands."),
        ("one", &["show", "--frob"], "Usage: host rules show <topic|rule-id>"),
        ("one", &["help", "show"], "host rules show build"),
        ("one", &["help"], "Usage: host rules <command> [options]"),
        ("one", &["help", "index"], "Usage: host rules index <command>"),
        ("broken", &["topics"], "`host rules resolve`"),
    ] {
        let answer = run(&dir, below, &[&host, args].concat(), "");
        let said = format!("{}{}", answer.out, answer.err);
        assert!(said.contains(want) && !said.contains("`oncebit ") && !said.contains("Usage: oncebit"), "{args:?}: {said}");
    }
    let failed = r#"{"session_id":"n","hook_event_name":"PostToolUseFailure","tool_name":"Bash","tool_input":{"command":"make"},"error":"error: no rule to make target"}"#;
    let nudge = run(&dir, "one", &[&["hook"][..], &host].concat(), failed).out;
    assert!(nudge.contains("host rules add ") && !nudge.contains("oncebit add"), "{nudge}");
}

/// A rule may tell about Oncebit, and nobody changes the words of a user.
#[test]
fn the_text_of_a_rule_stays_as_it_is() {
    let dir = place();
    dir.write("one/.host/rules/lessons.json", &graph("first").replace("Rule first.", "Run `oncebit validate` first."));
    let answer = run(&dir, "one", &["query", "--file", "src/a.ts", "--folder", OWN, "--as", "host rules"], "");
    assert!(answer.out.contains("Run `oncebit validate` first."), "{}", answer.out);
}

/// Without a command of a host the texts name one that works.
#[test]
fn a_folder_alone_is_part_of_the_command_in_the_texts() {
    let dir = place();
    let answer = run(&dir, "one", &["show", "nothing", "--folder", OWN], "");
    assert!(answer.err.contains("Run `oncebit --folder=.host/rules topics` to list topics"), "{}", answer.err);
    assert_eq!(run(&dir, "one", &["--folder=.host/rules", "topics"], "").exit, 0);
    let usual = run(&dir, "one", &["show", "nothing", "--folder", "./.oncebit/"], "");
    assert!(usual.err.contains("Run `oncebit topics` to list topics"), "{}", usual.err);
}

#[test]
fn the_server_serves_the_folder_of_the_host() {
    let dir = place();
    let ask = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"lessons_query","arguments":{"file":"src/a.ts"}}}"#;
    let answer = run(&dir, "plain", &["mcp", "--root", "../one", "--folder", OWN], &format!("{ask}\n"));
    assert!(answer.out.contains("Rule hosted.") && !answer.out.contains("Rule first."), "{}", answer.out);
}
