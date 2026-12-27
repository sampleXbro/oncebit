//! What one hook call may do before its answer. A project that is in use for months has a large graph and thousands of log
//! rows, so these numbers must not grow with them. They are counts and no times, so the computer does not matter.
mod common;

use common::TempDir;
use oncebit::js::{Json, date, to_json};
use oncebit::lessons::hook::build_recall_hook_output;
use oncebit::lessons::work::{self, Work};
use oncebit::sys::env::now_ms;

const LESSONS: usize = 60;
const ROWS: usize = 5000;

fn object(fields: &[(&str, Json)]) -> Json {
    Json::object(fields.iter().map(|(key, value)| (*key, Some(value.clone()))))
}

/// Lesson `l-N` is for the file `src/N.ts`; the first four also for a command.
fn graph() -> String {
    let trigger = |kind: &str, pattern: String| object(&[("kind", kind.into()), ("pattern", pattern.into())]);
    let mut triggers: Vec<(String, Json)> = (0..LESSONS).map(|i| (format!("t-{i}"), trigger("file_glob", format!("src/{i}.ts")))).collect();
    triggers.push(("t-cmd".into(), trigger("command_pattern", "^deploy".into())));
    let lesson = |i: usize| {
        let mut own = vec![format!("t-{i}")];
        own.extend((i < 4).then(|| "t-cmd".to_string()));
        let rule = format!("Rule {i} about the green installer and its {i} paths.");
        object(&[
            ("rule", rule.into()), ("topics", Json::strings(["t"])), ("triggers", Json::strings(own)), ("evidence", Json::Arr(Vec::new())),
            ("status", "active".into()), ("createdAt", "2026-01-01".into()),
        ])
    };
    let map = |items: Vec<(String, Json)>| Json::Obj(items.into_iter().collect());
    to_json(&object(&[
        ("version", Json::Num(2.0)), ("topics", object(&[("t", object(&[("summary", "s".into())]))])), ("triggers", map(triggers)),
        ("lessons", map((0..LESSONS).map(|i| (format!("l-{i}"), lesson(i))).collect())),
    ]))
}

/// Deliveries of every lesson, for each of these actions two equal failures, and many failures of other sessions.
fn log(failed: &[&str]) -> String {
    let ts = Json::from(date::iso(now_ms() - 60_000));
    let row = |i: usize| {
        let (kind, key) = (("kind", "delivered".into()), ("contextKey", format!("file:src/{}.ts", i % LESSONS).into()));
        object(&[("ts", ts.clone()), kind, ("lessonId", format!("l-{}", i % LESSONS).into()), key, ("rank", Json::Num(0.0)), ("session", "s".into())])
    };
    let failure = |key: &str, session: &str| object(&[("ts", ts.clone()), ("kind", "failure".into()), ("contextKey", key.into()), ("errorClass", "e".into()), ("session", session.into())]);
    let old = (0..ROWS / 5).map(|_| failure("file:src/30.ts", "old"));
    let rows = old.chain((0..ROWS).map(row)).chain(failed.iter().flat_map(|key| [failure(key, "s"), failure(key, "s")]));
    rows.map(|row| to_json(&row) + "\n").collect()
}

/// One call in a new project, and the work for it. A first call fills the small caches.
fn call(tool: &str, input: &[(&str, Json)], failed: &[&str]) -> (String, Work) {
    let dir = TempDir::new();
    dir.write(".agentsmesh/lessons/lessons.json", &graph());
    let send = |tool: &str, input: Json| {
        let payload = [("hook_event_name", "PreToolUse".into()), ("session_id", "s".into()), ("tool_name", tool.into()), ("tool_input", input)];
        build_recall_hook_output(&to_json(&object(&payload)), &dir.path()).output
    };
    send("Edit", object(&[("file_path", "src/0.ts".into())]));
    dir.write(".agentsmesh/lessons/outcome-log.jsonl", &log(failed));
    work::take();
    let output = if tool.is_empty() {
        let payload = [("hook_event_name", "UserPromptSubmit".into()), ("session_id", "s2".into()), ("prompt", input[0].1.clone())];
        build_recall_hook_output(&to_json(&object(&payload)), &dir.path()).output
    } else {
        send(tool, object(input))
    };
    (output, work::take())
}

/// One test, because it moves the temp folder of this process.
#[test]
fn a_call_does_only_the_work_that_it_needs() {
    let sandbox = TempDir::new();
    std::env::set_var(if cfg!(windows) { "TEMP" } else { "TMPDIR" }, sandbox.path());
    let others = ["cmd:make", "file:src/20.ts", "cmd:git status"];
    let rows_of_one = ROWS.div_ceil(LESSONS) + 2 * others.len();

    let (output, work) = call("Bash", &[("command", "ls -la".into())], &others);
    assert_eq!((output.as_str(), work), ("", Work { logs_read: 1, ..Work::default() }), "a command that nothing matches");

    let (output, work) = call("Bash", &[("command", "ls -la".into())], &["cmd:ls"]);
    assert_eq!((output.as_str(), work), ("", Work { logs_read: 1, rows_parsed: 2, ..Work::default() }), "one that failed before");

    let (output, work) = call("Edit", &[("file_path", "src/5.ts".into())], &others);
    assert!(output.contains("[l-5]"), "{output}");
    let want = Work { logs_read: 1, logs_written: 1, rows_parsed: rows_of_one + 1, graphs_read: 1, rules_counted: LESSONS, globs_parsed: 1 };
    assert_eq!(work, want, "an edit: its deliveries, the failures, the first failure once more, and one glob");

    let (output, work) = call("Bash", &[("command", "deploy now".into())], &others);
    assert_eq!((output.matches("- [l-").count(), work.logs_written), (3, 1), "all but the one that was shown before, in one write: {output}");

    let (output, work) = call("Bash", &[("command", "deploy now".into())], &["cmd:deploy now"]);
    assert!(output.contains("RECURRENT FAILURE"), "{output}");
    assert_eq!((work.graphs_read, work.rules_counted), (1, 2 * LESSONS), "a warning, and a recall of the other rules");

    let patch: String = (1..9).map(|i| format!("*** Update File: src/{i}.ts\n+green\n")).collect();
    let (output, work) = call("apply_patch", &[("patch", patch.into())], &others);
    assert!(output.contains("[l-1]"), "{output}");
    assert_eq!((work.logs_read, work.graphs_read, work.rules_counted), (1, 1, LESSONS), "a patch of 8 files");

    let (output, work) = call("", &[("prompt", "a green installer please".into())], &others);
    assert!(output.contains("[l-0]"), "{output}");
    assert_eq!((work.logs_read, work.graphs_read, work.rules_counted), (1, 1, LESSONS), "a prompt");
}
