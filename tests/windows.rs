//! What Windows does in its own way. The tests end early elsewhere, so that every line compiles on every system.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json};
use oncebit::lessons::graph::store::{load_graph, save_graph};
use oncebit::sys::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const GRAPH: &str = r#"{
    "version": 2, "topics": { "t": { "summary": "T." } },
    "triggers": { "f": { "kind": "file_glob", "pattern": "src/a.ts" } },
    "lessons": { "a": { "rule": "Не меняй файл — 规则 🚀", "topics": ["t"], "triggers": ["f"], "evidence": [], "status": "active", "createdAt": "2026-01-01" } }
}"#;

/// Opens a file as programs do that share it with nobody, and closes it a moment later. `Start-Sleep` would load a module
/// first, which can take longer than anybody waits for a file.
const HOLD: &str = "$file = [IO.File]::Open($env:HELD, 'Open', 'Read', 'None'); [Console]::Out.WriteLine('held'); \
    [Threading.Thread]::Sleep(100); $file.Close()";

fn powershell(script: &str) -> Command {
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    command
}

/// Runs `call` while another program has the file at `path` open.
fn while_held<T>(path: &str, call: impl FnOnce() -> T) -> T {
    let mut holder = powershell(HOLD).env("HELD", path).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = String::new();
    BufReader::new(holder.stdout.take().unwrap()).read_line(&mut said).unwrap();
    assert_eq!(said.trim(), "held");
    let result = call();
    holder.wait().unwrap();
    result
}

#[test]
fn a_file_that_another_program_has_open_is_read_and_replaced_a_moment_later() {
    if !cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    let path = dir.write(".agentsmesh/lessons/lessons.json", GRAPH);
    let graph = while_held(&path, || load_graph(&dir.path())).unwrap();
    assert!(while_held(&path, || fs::is_writable(&path)), "busy is not read-only");
    while_held(&path, || save_graph(&dir.path(), &graph)).unwrap();
    assert_eq!(load_graph(&dir.path()), Ok(graph));
    assert_eq!(fs::list_dir(&dir.join(".agentsmesh/lessons")).unwrap(), ["lessons.json"]);
}

/// Windows PowerShell 5.1 reads the output of programs in the code page of the console.
#[test]
fn the_hook_answers_through_powershell_without_a_wrong_letter() {
    if !cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    dir.write(".agentsmesh/lessons/lessons.json", GRAPH);
    dir.write("tmp/keep", "");
    let payload = r#"{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src\\a.ts"}}"#;
    let mut hook = powershell("$answer = & $env:PROGRAM lessons hook; $answer; exit $LASTEXITCODE")
        .env("PROGRAM", env!("CARGO_BIN_EXE_oncebit"))
        .env("TEMP", dir.join("tmp"))
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    hook.stdin.take().unwrap().write_all(payload.as_bytes()).unwrap();
    let out = hook.wait_with_output().unwrap();
    assert!(out.status.success() && out.stdout.is_ascii(), "{out:?}");
    let answer = parse_json(String::from_utf8(out.stdout).unwrap().trim()).unwrap();
    let text = answer.get("hookSpecificOutput").and_then(|said| said.get("additionalContext")).and_then(Json::as_str);
    assert!(text.is_some_and(|text| text.contains("Не меняй файл — 规则 🚀")), "{answer:?}");
}
