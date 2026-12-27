//! The exact index behind `oncebit index`, and what all commands share.
mod common;

use common::TempDir;
use oncebit::cli::{commands::{COMMANDS, INDEX}, parse::{Target, parse}, problem};
use std::{fs, process::{Command, Stdio}};

struct Sandbox(TempDir);

impl Sandbox {
    fn new() -> Self {
        Self(TempDir::new())
    }

    fn call(&self, args: &[&str], code: i32) -> String {
        self.call_in("", args, code).0
    }

    /// Runs in a sub-folder and returns stdout and stderr.
    fn call_in(&self, folder: &str, args: &[&str], code: i32) -> (String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_oncebit"))
            .args(args).current_dir(self.0.join(folder)).output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        let (stdout, stderr) = (text(out.stdout), text(out.stderr));
        assert_eq!(out.status.code(), Some(code), "{stderr}");
        (stdout, stderr)
    }

    fn write(&self, name: &str, text: &str) {
        self.0.write(name, text);
    }

    fn has(&self, name: &str) -> bool {
        fs::exists(self.0.join(name)).unwrap()
    }
}

#[test]
fn teach_round_trip_duplicate_and_lock() {
    let dir = Sandbox::new();
    let args = ["index", "add", "--id", "test", "--rule", "Retain \"x\".", "--evidence", "tests",
        "--file", "src/lib.rs", "--symbol", "render", "--check", "quote"];
    dir.call(&args, 0);
    dir.call(&args, 2);
    assert_eq!(dir.call(&["index", "validate"], 0).trim(), r#"{"lessons":1}"#);
    let text = dir.call(&["index", "query", "--check", "quote"], 0);
    assert!(text.contains(r#"Retain \"x\"."#));
    assert_eq!(dir.call(&["index", "query", "--file", "other.rs"], 0).trim(), "[]");
    let lock = dir.0.join("lessons.oncebit.lock");
    fs::write(&lock, "existing").unwrap();
    dir.call(&args, 2);
    assert_eq!(fs::read_to_string(lock).unwrap(), "existing");
}

#[test]
fn malformed_database_cannot_be_overwritten() {
    let dir = Sandbox::new();
    let p = dir.0.join("lessons.oncebit");
    fs::write(&p, "unrelated").unwrap();
    dir.call(&["index", "add", "--id", "a", "--rule", "b", "--check", "c", "--evidence", "d"], 2);
    assert_eq!(fs::read_to_string(&p).unwrap(), "unrelated");
    assert!(!dir.has("lessons.oncebit.lock"));
    let fields = ["--id", "a", "--rule", "b", "--check", "c"];
    let refused = |more: &[&str]| dir.call_in("", &[&["index", "add"], &fields[..], more].concat(), 2).1;
    assert!(refused(&["--evidence", "d", "--project"]).starts_with("✗ Unknown option --project for `oncebit index add`.\n"));
    assert_eq!(refused(&[]), "oncebit: --evidence is required\n");
    dir.call(&["index", "query", "--limit", "0"], 2);
    dir.call(&["index", "query", "--symbol", "orphan"], 2);
    dir.call(&["index", "query", "--unknown"], 2);
    dir.call(&["index", "validate", "--project"], 2);
}

#[test]
fn candidate_mode_cannot_accidentally_truncate_or_use_standalone_storage() {
    let dir = Sandbox::new();
    dir.call(&["index", "add", "--id", "test", "--rule", "Keep", "--evidence", "tests",
        "--file", "x", "--symbol", "render"], 0);
    dir.call(&["index", "candidates", "--file", "x", "--symbol", "render"], 2);
    dir.call(&["index", "candidates", "--limit", "3", "--file", "x"], 2);
    dir.call(&["index", "candidates", "--db", "lessons.oncebit"], 2);
    assert_eq!(dir.call_in("", &["index", "query", "--project", "--db", "lessons.oncebit", "--file", "x"], 2).1, "oncebit: choose --db or --project\n");
    assert!(dir.call(&["--help"], 0).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn a_sub_folder_uses_the_store_of_the_checkout() {
    let dir = Sandbox::new();
    dir.write(".git/HEAD", "");
    fs::create_dir_all(dir.0.join("src/deep")).unwrap();
    let teach = |folder: &str, id: &str| {
        dir.call_in(folder, &["index", "add", "--id", id, "--rule", "Keep", "--evidence", "tests", "--file", "src/a.rs"], 0);
    };
    teach("src/deep", "first");
    teach("", "second");
    teach("src", "third");
    assert!(!dir.has("src/lessons.oncebit") && !dir.has("src/deep/lessons.oncebit"));
    assert_eq!(dir.call(&["index", "validate"], 0).trim(), r#"{"lessons":3}"#);
    let hits = dir.call_in("src/deep", &["index", "query", "--file", "src/a.rs"], 0).0;
    assert_eq!(hits, dir.call(&["index", "query", "--file", "src/a.rs"], 0));
    // A store that a sub-folder has already stays the one used there.
    fs::copy(dir.0.join("lessons.oncebit"), dir.0.join("src/deep/lessons.oncebit")).unwrap();
    teach("src/deep", "fourth");
    assert_eq!(dir.call(&["index", "validate"], 0).trim(), r#"{"lessons":3}"#);
}

#[test]
fn a_store_above_the_checkout_is_not_used() {
    let dir = Sandbox::new();
    dir.write("lessons.oncebit", "oncebit-v1\n");
    dir.write("inner/.git/HEAD", "");
    let error = dir.call_in("inner", &["index", "validate"], 2).1;
    assert!(error.contains("no exact index here"), "{error}");
}

#[test]
fn errors_name_the_file() {
    let dir = Sandbox::new();
    let error = dir.call_in("", &["index", "query", "--db", "shop.oncebit", "--check", "x"], 2).1;
    assert!(error.starts_with("oncebit: cannot read shop.oncebit: "), "{error}");
    // Somebody who has only lessons never heard of a store.
    let hint = "oncebit: there is no exact index here, `oncebit index add` makes one. For lessons use `oncebit query` or \
        `oncebit validate`.\n";
    for args in [&["index", "query", "--check", "x"][..], &["index", "validate"]] {
        assert_eq!(dir.call_in("", args, 2).1, hint);
    }
    let error = dir.call_in("", &["index", "query", "--project", "--check", "x"], 2).1;
    assert_eq!(error, "oncebit: there are no rules here: no lessons.json in this folder or above it\n");
}

#[test]
fn agentsmesh_lessons_are_found_from_a_sub_folder_and_without_a_snapshot() {
    let dir = Sandbox::new();
    dir.write(".agentsmesh/lessons/lessons.json", r#"{
        "version": 2, "topics": { "t": { "summary": "T." } },
        "triggers": { "f": { "kind": "file_glob", "pattern": "src/a.rs" }, "g": { "kind": "file_glob", "pattern": "src/**" } },
        "lessons": {
            "exact": { "rule": "Exact\nrule.", "topics": ["t"], "triggers": ["f"], "evidence": ["pr-1"], "status": "active", "createdAt": "2026-01-01" },
            "broad": { "rule": "Broad.", "topics": ["t"], "triggers": ["g"], "evidence": [], "status": "active", "createdAt": "2026-01-01" }
        }
    }"#);
    dir.write(".oncebit/links.json", r#"[{ "id": "broad", "file": "src/b.rs", "symbol": "run", "check": "tests.b" }]"#);
    fs::create_dir_all(dir.0.join("src/deep")).unwrap();
    for folder in ["", "src/deep"] {
        let get = |args: &[&str]| dir.call_in(folder, args, 0).0.trim().to_string();
        assert_eq!(get(&["index", "query", "--project", "--file", "src/a.rs"]),
            r#"[{"id":"exact","reason":"file","rule":"Exact rule.","checks":[],"evidence":"pr-1"}]"#);
        assert_eq!(get(&["index", "candidates", "--file", "src/b.rs", "--symbol", "run", "--file", "src/a.rs"]), r#"["broad"]"#);
        assert_eq!(get(&["index", "query", "--project", "--check", "tests.b"]),
            r#"[{"id":"broad","reason":"check","rule":"Broad.","checks":["tests.b"],"evidence":null}]"#);
    }
    // The strict check still wants a snapshot.
    let error = dir.call_in("src", &["index", "validate", "--project"], 2).1;
    assert_eq!(error, "oncebit: no snapshot in .oncebit/cache/agentsmesh.idx yet, run the sync adapter\n");
}

#[test]
fn the_help_lists_every_command_once() {
    let dir = Sandbox::new();
    let help = dir.call(&["--help"], 0);
    for words in [&[][..], &["-h"], &["help"], &["lessons"], &["lessons", "--help"]] {
        assert_eq!(help, dir.call(words, 0), "{words:?}");
    }
    for command in COMMANDS {
        let lines = help.lines().filter(|line| line.split_whitespace().next() == Some(command.name) && line.contains(command.about));
        assert_eq!(lines.count(), 1, "{} in:\n{help}", command.name);
    }
    for old in ["lessons ", "journal", "teach", "recall ", "--lessons"] {
        assert!(!help.contains(&format!("  {old}")), "{old} in:\n{help}");
    }
    let index = dir.call(&["index"], 0);
    assert_eq!(index, dir.call(&["index", "--help"], 0));
    assert!(INDEX.iter().all(|command| index.contains(&format!("\n  {}", &command.name["index ".len()..]))), "{index}");
}

#[test]
fn every_command_explains_itself() {
    let dir = Sandbox::new();
    for command in COMMANDS.iter().chain(INDEX).filter(|command| command.name != "index") {
        let words: Vec<&str> = command.name.split(' ').collect();
        let help = dir.call(&[&words[..], &["--help"]].concat(), 0);
        assert_eq!(help, dir.call(&[&["help"], &words[..]].concat(), 0));
        assert!(help.starts_with(&format!("{}\n\nUsage: oncebit {}", command.about, command.name)), "{help}");
        for option in command.options {
            assert_eq!(help.contains(&format!("--{}", option.long)), option.is_shown(), "{} --{}:\n{help}", command.name, option.long);
        }
    }
}

/// The examples of the help are lines that work.
#[test]
fn the_examples_of_the_help_are_accepted() {
    for command in COMMANDS.iter().chain(INDEX).filter(|command| !command.example.is_empty()) {
        let words = split(command.example);
        let parsed = parse(&words[1..]);
        assert!(matches!(parsed.target, Target::Command(found) if found.name == command.name), "{}", command.example);
        assert_eq!(problem(command, &parsed), None, "{}", command.example);
    }
}

/// As a shell does it for text without backslashes.
fn split(line: &str) -> Vec<String> {
    let parts = line.split('"').enumerate();
    let mut words = vec![String::new()];
    for (at, part) in parts {
        let pieces: Vec<&str> = if at % 2 == 1 { vec![part] } else { part.split(' ').collect() };
        words.last_mut().unwrap().push_str(pieces[0]);
        words.extend(pieces[1..].iter().map(|piece| piece.to_string()));
    }
    words
}

#[test]
fn an_unknown_command_is_named_and_corrected() {
    let dir = Sandbox::new();
    let said = |words: &[&str]| dir.call_in("", words, 2);
    let end = "Run `oncebit --help` to see all commands.\n";
    assert_eq!(said(&["qeury"]), (String::new(), format!("✗ Unknown command: qeury. Did you mean `oncebit query`? {end}")));
    assert_eq!(said(&["learn"]), (String::new(), format!("✗ Unknown command: learn. {end}")));
    assert_eq!(said(&["index", "vaildate"]), (String::new(), format!("✗ Unknown command: index vaildate. Did you mean `oncebit index validate`? {end}")));
    assert_eq!(said(&["--nope"]), (String::new(), format!("✗ Unknown option --nope. {end}")));
    let json = said(&["learn", "--json"]).0;
    assert_eq!(json, format!("{{\"success\":false,\"command\":\"help\",\"error\":\"Unknown command: learn. {}\",\"data\":null}}\n", end.trim()));
}

#[test]
fn the_json_answer_names_the_command() {
    let dir = Sandbox::new();
    for (words, name) in [(&["topics", "-j"][..], "topics"), (&["list", "--json"], "list"), (&["lessons", "topics", "--json"], "lessons")] {
        assert!(dir.call(words, 0).starts_with(&format!("{{\"success\":true,\"command\":\"{name}\",")), "{words:?}");
    }
}

#[test]
fn the_version_is_only_a_number() {
    let dir = Sandbox::new();
    for words in [&["--version"][..], &["-V"], &["query", "-V"]] {
        assert_eq!(dir.call(words, 0), concat!(env!("CARGO_PKG_VERSION"), "\n"));
    }
}

/// A failure there would stop the agent or the merge.
#[test]
fn an_unknown_option_does_not_stop_a_hook() {
    let dir = Sandbox::new();
    assert_eq!(dir.call_in("", &["hook", "--from-a-later-version", "x"], 0), Default::default());
}

/// AgentsMesh recognizes a recall hook by the words `agentsmesh lessons hook`, so hooks.yaml holds
/// `oncebit agentsmesh lessons hook`.
#[test]
fn the_word_agentsmesh_in_front_changes_nothing() {
    let dir = Sandbox::new();
    dir.write(".agentsmesh/lessons/lessons.json", r#"{"version":2,"topics":{"a":{"summary":"About a."}},"triggers":{},"lessons":{}}"#);
    for args in [&["lessons", "topics", "--json"][..], &["show", "nothing"], &["lessons", "hook", "--help"]] {
        let code = i32::from(args.contains(&"show"));
        let long: Vec<&str> = std::iter::once("agentsmesh").chain(args.iter().copied()).collect();
        assert_eq!(dir.call_in("", &long, code), dir.call_in("", args, code));
    }
    assert!(dir.call(&["agentsmesh", "lessons", "topics"], 0).contains("About a."));
}

/// `oncebit --help | head -1` closes the pipe early.
#[test]
fn a_reader_that_is_gone_causes_no_crash() {
    let dir = Sandbox::new();
    dir.call(&["index", "add", "--id", "a", "--rule", "R.", "--evidence", "e", "--file", "a"], 0);
    dir.write(".agentsmesh/lessons/lessons.json", r#"{"version": 1, "topics": {}, "triggers": {}, "lessons": {}}"#);
    for args in [&["--help"][..], &["--version"], &["index", "validate"], &["index", "query", "--file", "a"], &["index", "candidates", "--file", "a"], &["index"], &["query", "--always"], &["topics", "--help"]] {
        let program = || Command::new(env!("CARGO_BIN_EXE_oncebit"));
        let mut reader = program().arg("--version").stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        let pipe = reader.stdin.take().unwrap();
        reader.wait().unwrap();
        let out = program().args(args).current_dir(dir.0.path()).stdout(pipe).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(0), ""), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_no_text_ends_no_command_with_a_panic() {
    use std::os::unix::ffi::OsStrExt;
    let dir = Sandbox::new();
    let odd = std::ffi::OsStr::from_bytes(b"\xff");
    for args in [&["index", "query", "--file"][..], &["index", "validate"], &["validate"], &[], &["topics"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_oncebit")).args(args).arg(odd).current_dir(dir.0.path()).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {said}");
        assert!(!said.contains("panicked"), "{said}");
    }
}
