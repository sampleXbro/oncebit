//! Which project the hook takes when the host names a folder that is not there or holds no lessons.
mod common;

use common::TempDir;
use oncebit::lessons::hook::project::first_project;
use std::io::Write;
use std::process::{Command, Stdio};

const GRAPH: &str = r#"{
    "version": 2, "topics": { "t": { "summary": "T." } },
    "triggers": { "f": { "kind": "file_glob", "pattern": "src/a.ts" } },
    "lessons": {
        "a": { "rule": "Keep the paths.", "topics": ["t"], "triggers": ["f"], "evidence": [], "status": "active", "createdAt": "2026-01-01" },
        "b": { "rule": "Keep the paths.", "topics": ["t"], "triggers": [], "evidence": [], "status": "active", "createdAt": "2026-01-01", "scope": "always" }
    }
}"#;

struct Place(TempDir);

impl Place {
    fn new() -> Self {
        let dir = TempDir::new();
        dir.write("project/.agentsmesh/lessons/lessons.json", GRAPH);
        dir.write("other/tmp/keep", "");
        Self(dir)
    }

    /// Whether the hook shows the lesson when it starts in `folder`.
    fn finds(&self, folder: &str, project_dir: Option<&str>, payload: &str) -> bool {
        let temp = self.0.join("other/tmp");
        let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
        command.args(["hook"]).current_dir(self.0.join(folder)).env("TMPDIR", &temp).env("TEMP", &temp);
        if let Some(dir) = project_dir {
            command.env("CLAUDE_PROJECT_DIR", self.0.join(dir));
        }
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(payload.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().contains("Keep the paths.")
    }
}

fn edit(cwd: &str) -> String {
    format!(r#"{{"hook_event_name":"PostToolUse","tool_name":"Edit","cwd":"{cwd}","tool_input":{{"file_path":"src/a.ts"}}}}"#)
}

#[test]
fn a_named_folder_that_does_not_exist_is_not_the_last_word() {
    let place = Place::new();
    // What Cursor sends on Windows, and what a container sends that knows the project by another path.
    let start = |folder: &str| format!(r#"{{"hook_event_name":"sessionStart","conversation_id":"c","workspace_roots":["{folder}"]}}"#);
    for payload in [start("/Q:/nowhere/x"), start("/workspaces/nowhere"), edit("/workspaces/nowhere")] {
        assert!(place.finds("project", None, &payload), "the folder of the process: {payload}");
        assert!(place.finds("other", Some("project"), &payload), "CLAUDE_PROJECT_DIR: {payload}");
        assert!(place.finds("project", Some("other"), &payload), "the folder after the variable: {payload}");
        assert!(!place.finds("other", None, &payload), "{payload}");
    }
}

#[test]
fn a_named_folder_without_lessons_gives_no_answer_except_on_windows() {
    let place = Place::new();
    let payload = edit(&place.0.join("other"));
    assert_eq!(place.finds("project", None, &payload), cfg!(windows));
    assert_eq!(place.finds("other", Some("project"), &payload), cfg!(windows));
    assert!(place.finds("other", None, &edit(&place.0.join("project"))));
}

#[test]
fn the_first_folder_with_a_project_counts() {
    let look = |folder: &str| folder.starts_with('+').then(|| folder.to_string());
    let find = |named, set, doubtful| first_project(named, set, |_| doubtful, look);
    // The named folder, else the variable, else the folder of the process (an empty text).
    for (named, set, sure, doubtful) in [
        (Some("+a"), Some("+b"), Some("+a"), Some("+a")),
        (Some("a"), Some("+b"), None, Some("+b")),
        (Some("a"), Some("b"), None, None),
        (Some("a"), None, None, None),
        (None, Some("+b"), Some("+b"), Some("+b")),
        (None, Some("b"), None, None),
    ] {
        assert_eq!(find(named, set, false).as_deref(), sure, "{named:?} {set:?}");
        assert_eq!(find(named, set, true).as_deref(), doubtful, "{named:?} {set:?}");
    }
    let seen = std::cell::RefCell::new(Vec::new());
    first_project(Some("a"), Some("b"), |_| true, |folder| -> Option<()> {
        seen.borrow_mut().push(folder.to_string());
        None
    });
    assert_eq!(seen.into_inner(), ["a", "b", ""]);
}
