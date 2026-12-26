//! The command line of the exact index, and what all commands share.
mod common;

use common::TempDir;
use std::{fs, process::Command};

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
    let args = ["teach", "--id", "test", "--rule", "Retain \"x\".", "--evidence", "tests",
        "--file", "src/lib.rs", "--symbol", "render", "--check", "quote"];
    dir.call(&args, 0);
    dir.call(&args, 2);
    assert_eq!(dir.call(&["validate"], 0).trim(), r#"{"lessons":1}"#);
    let text = dir.call(&["recall", "--check", "quote"], 0);
    assert!(text.contains(r#"Retain \"x\"."#));
    assert_eq!(dir.call(&["recall", "--file", "other.rs"], 0).trim(), "[]");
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
    dir.call(&["teach", "--id", "a", "--rule", "b", "--check", "c", "--evidence", "d"], 2);
    assert_eq!(fs::read_to_string(&p).unwrap(), "unrelated");
    assert!(!dir.has("lessons.oncebit.lock"));
    dir.call(&["teach", "--agentsmesh"], 2);
    dir.call(&["recall", "--limit", "0"], 2);
    dir.call(&["recall", "--symbol", "orphan"], 2);
    dir.call(&["recall", "--unknown"], 2);
    dir.call(&["validate", "--agentsmesh"], 2);
}

#[test]
fn candidate_mode_cannot_accidentally_truncate_or_use_standalone_storage() {
    let dir = Sandbox::new();
    dir.call(&["teach", "--id", "test", "--rule", "Keep", "--evidence", "tests",
        "--file", "x", "--symbol", "render"], 0);
    dir.call(&["candidates", "--file", "x", "--symbol", "render"], 2);
    dir.call(&["candidates", "--agentsmesh", "--limit", "3", "--file", "x"], 2);
    dir.call(&["candidates", "--agentsmesh", "--db", "lessons.oncebit"], 2);
    assert!(dir.call(&["--help"], 0).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn a_sub_folder_uses_the_store_of_the_checkout() {
    let dir = Sandbox::new();
    dir.write(".git/HEAD", "");
    fs::create_dir_all(dir.0.join("src/deep")).unwrap();
    let teach = |folder: &str, id: &str| {
        dir.call_in(folder, &["teach", "--id", id, "--rule", "Keep", "--evidence", "tests", "--file", "src/a.rs"], 0);
    };
    teach("src/deep", "first");
    teach("", "second");
    teach("src", "third");
    assert!(!dir.has("src/lessons.oncebit") && !dir.has("src/deep/lessons.oncebit"));
    assert_eq!(dir.call(&["validate"], 0).trim(), r#"{"lessons":3}"#);
    let hits = dir.call_in("src/deep", &["recall", "--file", "src/a.rs"], 0).0;
    assert_eq!(hits, dir.call(&["recall", "--file", "src/a.rs"], 0));
    // A store that a sub-folder has already stays the one used there.
    fs::copy(dir.0.join("lessons.oncebit"), dir.0.join("src/deep/lessons.oncebit")).unwrap();
    teach("src/deep", "fourth");
    assert_eq!(dir.call(&["validate"], 0).trim(), r#"{"lessons":3}"#);
}

#[test]
fn a_store_above_the_checkout_is_not_used() {
    let dir = Sandbox::new();
    dir.write("lessons.oncebit", "oncebit-v1\n");
    dir.write("inner/.git/HEAD", "");
    let error = dir.call_in("inner", &["validate"], 2).1;
    assert!(error.contains("cannot read") && error.contains("lessons.oncebit"), "{error}");
}

#[test]
fn errors_name_the_file() {
    let dir = Sandbox::new();
    let error = dir.call_in("", &["recall", "--check", "x"], 2).1;
    assert!(error.starts_with("oncebit: cannot read ") && error.contains("lessons.oncebit: "), "{error}");
    let error = dir.call_in("", &["recall", "--agentsmesh", "--check", "x"], 2).1;
    assert_eq!(error, "oncebit: no AgentsMesh lessons here: .agentsmesh/lessons/lessons.json is not in this folder or above it\n");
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
        assert_eq!(get(&["recall", "--agentsmesh", "--file", "src/a.rs"]),
            r#"[{"id":"exact","reason":"file","rule":"Exact rule.","checks":[],"evidence":"pr-1"}]"#);
        assert_eq!(get(&["candidates", "--agentsmesh", "--file", "src/b.rs", "--symbol", "run", "--file", "src/a.rs"]), r#"["broad"]"#);
        assert_eq!(get(&["recall", "--agentsmesh", "--check", "tests.b"]),
            r#"[{"id":"broad","reason":"check","rule":"Broad.","checks":["tests.b"],"evidence":null}]"#);
    }
    // The strict check still wants a snapshot.
    let error = dir.call_in("src", &["validate", "--agentsmesh"], 2).1;
    assert!(error.contains("agentsmesh.idx"), "{error}");
}

#[test]
fn help_names_both_halves_of_the_program() {
    let dir = Sandbox::new();
    let help = dir.call(&["--help"], 0);
    assert_eq!(help, dir.call(&[], 0));
    for command in ["lessons", "init --lessons", "mcp", "teach", "recall", "candidates", "validate"] {
        assert!(help.contains(&format!("\n  oncebit {command}")), "{command} is missing in:\n{help}");
    }
    let unknown = dir.call_in("", &["learn"], 2);
    let expected = "oncebit: expected lessons, init, mcp, teach, recall, candidates or validate\n";
    assert_eq!(unknown, (String::new(), expected.to_string()));
}

/// Scripts pass them to AgentsMesh, which does not look at them when a project exists.
#[test]
fn init_takes_the_flags_of_agentsmesh() {
    let dir = Sandbox::new();
    for flags in [&["--yes"][..], &["--targets", "claude-code,cursor"], &["--targets=claude-code"], &["--all-targets"]] {
        let said = dir.call(&[&["init", "--lessons"], flags].concat(), 0);
        assert!(said.contains("Lessons subsystem ready"), "{flags:?}: {said}");
    }
    let refused = dir.call_in("", &["init", "--lessons", "--global"], 1);
    assert_eq!(refused, (String::new(), "✗ --lessons is project-mode only. Lessons live in the project tree.\n".into()));
    assert!(dir.call_in("", &["init", "--lessons", "--global", "--nope"], 2).1.contains("Unknown flag --nope"));
}

/// AgentsMesh recognizes a recall hook by the words `agentsmesh lessons hook`, so hooks.yaml holds
/// `oncebit agentsmesh lessons hook`.
#[test]
fn the_word_agentsmesh_in_front_changes_nothing() {
    let dir = Sandbox::new();
    dir.write(".agentsmesh/lessons/lessons.json", r#"{"version":2,"topics":{"a":{"summary":"About a."}},"triggers":{},"lessons":{}}"#);
    for args in [["lessons", "topics", "--json"], ["lessons", "show", "nothing"], ["lessons", "hook", "--help"]] {
        let code = i32::from(args[1] == "show");
        let long: Vec<&str> = std::iter::once("agentsmesh").chain(args).collect();
        assert_eq!(dir.call_in("", &long, code), dir.call_in("", &args, code));
    }
    assert!(dir.call(&["agentsmesh", "lessons", "topics"], 0).contains("About a."));
    dir.call(&["agentsmesh", "validate"], 2);
}

/// `oncebit --help | head -1` closes the pipe early.
#[cfg(unix)]
#[test]
fn a_reader_that_is_gone_causes_no_crash() {
    let dir = Sandbox::new();
    dir.call(&["teach", "--id", "a", "--rule", "R.", "--evidence", "e", "--file", "a"], 0);
    dir.write(".agentsmesh/lessons/lessons.json", r#"{"version": 1, "topics": {}, "triggers": {}, "lessons": {}}"#);
    for args in [&["--help"][..], &["--version"], &["validate"], &["recall", "--file", "a"], &["candidates", "--agentsmesh", "--file", "a"], &["lessons"], &["lessons", "--help"]] {
        let mut reader = Command::new("true").stdin(std::process::Stdio::piped()).spawn().unwrap();
        let pipe = reader.stdin.take().unwrap();
        reader.wait().unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_oncebit")).args(args).current_dir(dir.0.path()).stdout(pipe).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(0), ""), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_no_text_ends_no_command_with_a_panic() {
    use std::os::unix::ffi::OsStrExt;
    let dir = Sandbox::new();
    let odd = std::ffi::OsStr::from_bytes(b"\xff");
    for args in [&["recall", "--file"][..], &["validate"], &[], &["lessons", "topics"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_oncebit")).args(args).arg(odd).current_dir(dir.0.path()).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {said}");
        assert!(!said.contains("panicked"), "{said}");
    }
}

#[test]
fn init_says_when_agentsmesh_generate_cannot_run_yet() {
    let hint = "No agentsmesh.yaml here, so `agentsmesh generate` cannot run yet. Run `agentsmesh init` first";
    let dir = Sandbox::new();
    for _ in 0..2 {
        assert!(dir.call_in("", &["init", "--lessons"], 0).1.contains(hint));
    }
    dir.write("agentsmesh.yaml", "version: 1\ntargets: [claude-code]\n");
    let (stdout, stderr) = dir.call_in("", &["init", "--lessons"], 0);
    assert!(!stdout.contains(hint) && !stderr.contains(hint), "{stderr}");
}
