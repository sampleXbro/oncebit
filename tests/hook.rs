//! Answers of the recall hook to lists of payloads, against AgentsMesh.
mod common;

use common::{Report, TempDir, golden, list, steps_to_top, text};
use oncebit::js::{Json, date, parse_json, to_json};
use oncebit::lessons::hook::{HookResult, build_recall_hook_output, notices::is_older_version};
use oncebit::sys::env::now_ms;
use std::io::Write;
use std::process::{Command, Stdio};

fn long_text() -> String {
    vec!["é𝒳"; 630].join(" ")
}

/// Puts in what the exporter left open: the folder, the long text and times before now.
fn fill(text: &str, root: &str) -> String {
    let text = text.replace("{root}", root).replace("{long}", &long_text());
    let mut parts = text.split("{ago:");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (minutes, rest) = part.split_once('}').unwrap();
        out.push_str(&date::iso(now_ms() - minutes.parse::<i64>().unwrap() * 60_000));
        out.push_str(rest);
    }
    out
}

/// The rows a run added to a log, without their times. How far the project is from the top of the disk
/// differs by machine.
fn added_rows(dir: &TempDir, name: &str, before: &str) -> Vec<Json> {
    let path = format!("{LESSONS}/{name}");
    if !std::path::Path::new(&dir.join(&path)).exists() {
        return Vec::new();
    }
    let known = before.lines().count();
    let up = steps_to_top(&dir.path());
    dir.read(&path).replace(&dir.path(), "{root}").replace(&format!("{up}etc/"), "{top}/etc/").lines().skip(known).map(without_time).collect()
}

fn without_time(row: &str) -> Json {
    let Ok(Json::Obj(mut fields)) = parse_json(row) else { panic!("not a row: {row}") };
    fields.remove("ts");
    Json::Obj(fields)
}

/// An error keeps `…` for each word with a path. With a space in the temp folder one path has several of them.
fn one_word_for_the_folder(rows: &str, root: &str) -> String {
    let words: Vec<&str> = root.split(' ').collect();
    let shown: Vec<&str> = words.iter().map(|word| if word.contains('/') { "…" } else { word }).collect();
    rows.replace(&shown.join(" "), "…")
}

const LESSONS: &str = ".agentsmesh/lessons";

/// One test for everything that touches files, because it moves the temp folder of this process.
#[test]
fn payloads_get_the_same_answers_and_leave_the_same_logs() {
    let sandbox = TempDir::new();
    std::env::set_var(if cfg!(windows) { "TEMP" } else { "TMPDIR" }, sandbox.path());
    let mut report = Report::default();
    let golden = golden("hook");
    let (contents, outputs) = (golden.get("contents").unwrap(), list(&golden, "outputs"));
    for run in list(&golden, "runs") {
        let dir = TempDir::new();
        let root = dir.path();
        let files = run.get("files").and_then(Json::as_obj).unwrap();
        let content = |path: &str| files.get(path).map_or("", |name| text(contents.get(text(name)).unwrap()));
        for path in files.keys() {
            dir.write(path, &fill(content(path), &root));
        }
        let calls = list(run, "calls");
        for (at, (call, want)) in calls.iter().zip(list(run, "answers")).enumerate() {
            let want = want.as_arr().unwrap();
            let got = build_recall_hook_output(&fill(text(call), &root), &root);
            let output = got.output.replace(&root, "{root}").replace(&long_text(), "{long}");
            let expected = text(&outputs[want[0].as_num().unwrap() as usize]);
            let case = format!("{} {}", to_json(run.get("files").unwrap()), to_json(&Json::Arr(calls[..=at].to_vec())));
            report.check(case, (output.as_str(), f64::from(got.exit)), (expected, want[1].as_num().unwrap()));
        }
        for (key, name) in [("outcomes", "outcome-log.jsonl"), ("recalls", "recall-log.jsonl")] {
            let got = Json::Arr(added_rows(&dir, name, content(&format!("{LESSONS}/{name}"))));
            let shown = |rows: &Json| one_word_for_the_folder(&to_json(rows), &root);
            report.check((key, to_json(run)), shown(&got), shown(run.get(key).unwrap()));
        }
    }
}

#[test]
fn versions_have_the_same_order() {
    let mut report = Report::default();
    let golden = golden("hook");
    let versions: Vec<&str> = list(&golden, "versions").iter().map(text).collect();
    let older: Vec<Vec<&str>> = list(&golden, "older").iter().map(|pair| pair.as_arr().unwrap().iter().map(text).collect()).collect();
    for a in &versions {
        for b in &versions {
            report.check((a, b), is_older_version(a, b), older.contains(&vec![a, b]));
        }
    }
}

/// Sends bytes to the hook, spelled as in hooks.yaml, and gives the exit code and what it printed.
fn send(dir: &TempDir, flags: &[&str], input: &[u8]) -> (Option<i32>, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    command.args(["agentsmesh", "lessons", "hook"]).args(flags).current_dir(dir.path()).env("TMPDIR", dir.path()).env("TEMP", dir.path());
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // A program that stopped early would break this pipe.
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    (output.status.code(), String::from_utf8(output.stdout).unwrap())
}

#[test]
fn the_command_prints_the_answer_and_exits_with_its_code() {
    let dir = TempDir::new();
    dir.write(".agentsmesh/lessons/config.json", "{}");
    let failure = br#"{"sessionId":"s1","toolName":"bash","toolArgs":{"command":"npm test"},"error":"boom"}"#;
    let (exit, output) = send(&dir, &[], failure);
    assert_eq!(exit, Some(2));
    assert!(output.starts_with("{\"additionalContext\":\"A tool call just failed.") && output.ends_with("}\n"), "{output}");
    assert_eq!(send(&dir, &[], failure).0, Some(2), "the second failure gets the stronger reminder");
    assert_eq!(send(&dir, &[], failure), (Some(0), String::new()));
    let nothing = "{\"success\":true,\"command\":\"lessons\",\"data\":{\"output\":\"\"}}\n";
    assert_eq!(send(&dir, &["--json"], failure), (Some(0), nothing.into()));
}

#[test]
fn input_that_is_too_long_is_read_to_its_end_and_dropped() {
    let dir = TempDir::new();
    dir.write(".agentsmesh/lessons/config.json", "{}");
    let sized = |bytes: usize| {
        let text = r#"{"hook_event_name":"PostToolUseFailure","pad":""}"#;
        text.replace(r#""}"#, &format!(r#"{}"}}"#, "x".repeat(bytes - text.len()))).into_bytes()
    };
    assert_eq!(send(&dir, &[], &sized(1_000_001)), (Some(0), String::new()));
    assert_eq!(send(&dir, &[], &sized(5_000_000)), (Some(0), String::new()));
    assert!(send(&dir, &[], &sized(1_000_000)).1.contains("A tool call just failed."));
}

#[test]
fn odd_payloads_give_no_answer() {
    let root = TempDir::new().path();
    let deep = "[".repeat(100_000);
    for raw in ["", "{", "null", "[]", "5", "\"x\"", "{}", deep.as_str()] {
        assert_eq!(build_recall_hook_output(raw, &root), HookResult::default(), "{raw:.20}");
    }
}
