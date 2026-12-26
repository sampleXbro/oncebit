//! Node.js and others may start a program with pipes that do not block. "Nothing there yet" and "no room yet" are
//! no end of the data then.
#![cfg(unix)]
mod common;

use common::TempDir;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
const LIST: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;

/// Two ends of a pipe. The one of the program does not block.
fn pipe() -> (Stdio, UnixStream) {
    let (theirs, ours) = UnixStream::pair().unwrap();
    theirs.set_nonblocking(true).unwrap();
    (OwnedFd::from(theirs).into(), ours)
}

fn program(dir: &TempDir, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    command.args(args).current_dir(dir.path()).envs([("TMPDIR", dir.path()), ("HOME", "/nonexistent".to_string())]).stderr(Stdio::null());
    command
}

/// The program with its input and output. The command is gone then, and with it the copies of the pipes.
fn start(dir: &TempDir, args: &[&str]) -> (Child, UnixStream, UnixStream) {
    let ((stdin, input), (stdout, output)) = (pipe(), pipe());
    (program(dir, args).stdin(stdin).stdout(stdout).spawn().unwrap(), input, output)
}

fn add_lesson(dir: &TempDir, rule: &str, more: &[&str]) {
    let args = ["lessons", "add", rule, "--topic", "t", "--topic-summary", "T.", "--new-topic"];
    let done = program(dir, &[&args, more].concat()).stdin(Stdio::null()).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stdout));
}

/// The exit code, or a failure when the program does not end.
fn exit_code(child: &mut Child) -> Option<i32> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        if start.elapsed() > Duration::from_secs(20) {
            child.kill().unwrap();
            panic!("the program does not end");
        }
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_hook_waits_for_its_payload() {
    let dir = TempDir::new();
    add_lesson(&dir, "Keep it.", &["--trigger-file", "src/*.ts"]);
    let (mut child, mut input, mut output) = start(&dir, &["lessons", "hook"]);
    let payload = r#"{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/a.ts"}}"#;
    for part in [&payload[..40], &payload[40..]] {
        sleep(Duration::from_millis(100));
        input.write_all(part.as_bytes()).unwrap();
    }
    drop(input);
    let mut answer = String::new();
    output.read_to_string(&mut answer).unwrap();
    assert!(answer.contains("Keep it."), "{answer:?}");
    assert_eq!(exit_code(&mut child), Some(0));
}

#[test]
fn the_server_waits_for_the_next_line_and_for_a_slow_client() {
    let dir = TempDir::new();
    let (mut child, mut input, output) = start(&dir, &["mcp"]);
    let mut answers = BufReader::new(output).lines().map(Result::unwrap);
    for _ in 0..2 {
        sleep(Duration::from_millis(100));
        writeln!(input, "{PING}").unwrap();
        assert_eq!(answers.next().unwrap(), r#"{"result":{},"jsonrpc":"2.0","id":1}"#);
    }
    // The longer it waits, the less often it looks, but never less than about 20 times in a second.
    sleep(Duration::from_millis(1700));
    let asked = Instant::now();
    writeln!(input, "{PING}").unwrap();
    assert!(answers.next().is_some() && asked.elapsed() < Duration::from_millis(700), "{:?}", asked.elapsed());
    // Together more than any pipe holds.
    input.write_all(format!("{LIST}\n").repeat(100).as_bytes()).unwrap();
    drop(input);
    sleep(Duration::from_millis(300));
    let lists: Vec<String> = answers.collect();
    assert!(lists[0].ends_with(r#""jsonrpc":"2.0","id":2}"#), "{}", lists[0]);
    assert!(lists.len() == 100 && lists.iter().all(|list| *list == lists[0]), "{} answers", lists.len());
    assert_eq!(exit_code(&mut child), Some(0));
}

/// A project whose lessons are more text than any pipe holds.
fn large_project() -> TempDir {
    let dir = TempDir::new();
    let lesson = |i: usize| format!(
        r#""l{i}":{{"rule":"{}","topics":["t"],"triggers":["w"],"evidence":[],"status":"active","createdAt":"2026-01-01"}}"#,
        format!("word{i} ").repeat(300)
    );
    dir.write(".agentsmesh/lessons/lessons.json", &format!(
        r#"{{"version":2,"lessons":{{{}}},"topics":{{"t":{{"summary":"T."}}}},"triggers":{{"w":{{"kind":"keyword","pattern":"word"}}}}}}"#,
        (0..600).map(lesson).collect::<Vec<_>>().join(",")
    ));
    dir
}

const SHOW: [&str; 4] = ["lessons", "show", "t", "--json"];

#[test]
fn a_command_waits_for_a_slow_reader() {
    let dir = large_project();
    let whole = program(&dir, &SHOW).stdin(Stdio::null()).output().unwrap();
    assert!(whole.stdout.len() > 1_000_000, "{}", whole.stdout.len());
    let (mut child, _input, mut output) = start(&dir, &SHOW);
    sleep(Duration::from_millis(300));
    let mut slow = Vec::new();
    output.read_to_end(&mut slow).unwrap();
    assert!(slow == whole.stdout, "{} of {} bytes", slow.len(), whole.stdout.len());
    assert_eq!(exit_code(&mut child), Some(0));
}

/// A reader that has seen enough is fine. Any other failure means that the answer is lost, as on a full disk. This
/// socket takes only short messages.
#[test]
fn output_that_cannot_be_written_is_a_failure() {
    let dir = large_project();
    let run = |args: &[&str], stdout: Stdio| {
        let done = program(&dir, args).stdin(Stdio::null()).stdout(stdout).stderr(Stdio::piped()).output().unwrap();
        (done.status.code(), String::from_utf8(done.stderr).unwrap())
    };
    let (theirs, _ours) = UnixDatagram::pair().unwrap();
    let (code, said) = run(&SHOW, OwnedFd::from(theirs).into());
    assert!(code == Some(1) && said.contains("cannot write the output"), "{code:?}: {said}");
    assert_eq!(said.lines().count(), 1, "{said}");
    // The server answers a call from another thread than the rest.
    let long = "x".repeat(1_000_000);
    for request in [
        format!(r#"{{"jsonrpc":"2.0","id":"{long}","method":"ping"}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{long}"}}}}"#),
    ] {
        let (theirs, _ours) = UnixDatagram::pair().unwrap();
        let mut server = program(&dir, &["mcp"]);
        let mut server = server.stdin(Stdio::piped()).stdout(OwnedFd::from(theirs)).spawn().unwrap();
        // An open input, so only the lost answer can end the server.
        let mut input = server.stdin.take().unwrap();
        writeln!(input, "{request}").unwrap();
        assert_eq!(exit_code(&mut server), Some(1), "{}", &request[..60]);
    }
    let (theirs, ours) = UnixStream::pair().unwrap();
    drop(ours);
    assert_eq!(run(&SHOW, OwnedFd::from(theirs).into()), (Some(0), String::new()));
}

/// Git gives files to the merge driver, but a person may give it the output of a command.
#[test]
fn the_merge_driver_reads_from_a_pipe() {
    let dir = TempDir::new();
    add_lesson(&dir, "Theirs.", &["--trigger-kw", "word"]);
    let theirs = dir.read(".agentsmesh/lessons/lessons.json");
    dir.write("ours.json", r#"{"version":2,"lessons":{},"topics":{},"triggers":{}}"#);
    let mut child = program(&dir, &["lessons", "merge-driver", "/dev/null", "ours.json", "/dev/stdin"]).stdin(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(theirs.as_bytes()).unwrap();
    assert_eq!(exit_code(&mut child), Some(0));
    assert_eq!(dir.read("ours.json"), theirs);
}

#[test]
fn the_exact_index_reports_lost_output_with_its_own_code() {
    let dir = TempDir::new();
    let record = |i: usize| format!("lesson\tl{i}\t{}\nfile\tsrc/a.rs\n", "word ".repeat(1500));
    dir.write("lessons.oncebit", &format!("oncebit-v1\n{}", (0..100).map(record).collect::<String>()));
    let args = ["recall", "--file", "src/a.rs", "--limit", "100"];
    let whole = program(&dir, &args).stdin(Stdio::null()).stderr(Stdio::piped()).output().unwrap();
    assert!(whole.stdout.len() > 500_000, "{}", String::from_utf8_lossy(&whole.stderr));
    let (theirs, _ours) = UnixDatagram::pair().unwrap();
    let done = program(&dir, &args).stdin(Stdio::null()).stdout(OwnedFd::from(theirs)).stderr(Stdio::piped()).output().unwrap();
    let said = String::from_utf8(done.stderr).unwrap();
    assert!(done.status.code() == Some(2) && said.contains("cannot write the output"), "{:?}: {said}", done.status.code());
}

/// Its input may stay open for ever, for example when another program holds the pipe too.
#[test]
fn the_server_ends_when_nobody_reads_its_answers() {
    let dir = TempDir::new();
    for line in [PING, r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"x"}}"#] {
        let (mut child, mut input, output) = start(&dir, &["mcp"]);
        drop(output);
        writeln!(input, "{line}").unwrap();
        assert_eq!(exit_code(&mut child), Some(0), "{line}");
    }
}
