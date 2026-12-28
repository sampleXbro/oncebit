//! Projects with rules in the usual folder and in one of a host.
#![allow(dead_code)]
use crate::common::TempDir;
use oncebit::js::stringify::ascii_json;
use std::io::Write;
use std::process::{Command, Stdio};

pub const OWN: &str = ".host/rules";

pub struct Answer {
    pub out: String,
    pub err: String,
    pub exit: i32,
}

/// Runs the program in the folder `below` with this text on standard input.
pub fn run(dir: &TempDir, below: &str, args: &[&str], input: &str) -> Answer {
    run_at_home(dir, below, args, input, "no-home")
}

/// The same, with this folder as the home folder.
pub fn run_at_home(dir: &TempDir, below: &str, args: &[&str], input: &str, home: &str) -> Answer {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    command.args(args).current_dir(dir.join(below)).env("TMPDIR", dir.join("tmp")).env("TEMP", dir.join("tmp"));
    command.env("HOME", dir.join(home)).env("USERPROFILE", dir.join(home));
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let done = child.wait_with_output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    Answer { out: text(done.stdout), err: text(done.stderr), exit: done.status.code().unwrap() }
}

/// A part of an answer as `hook` prints it: Windows gets ASCII alone.
pub fn printed(text: &str) -> String {
    if cfg!(windows) { ascii_json(text) } else { text.into() }
}

pub fn graph(rule: &str) -> String {
    format!(
        r#"{{"version":2,"topics":{{"t":{{"summary":"S."}}}},"triggers":{{"f":{{"kind":"file_glob","pattern":"src/*.ts"}}}},"lessons":{{"{rule}":{{"rule":"Rule {rule}.","topics":["t"],"triggers":["f"],"evidence":[],"status":"active","createdAt":"2026-01-01"}}}}}}"#
    )
}

/// Two projects with a rule each, one with a rule in a folder of a host too, and a folder without any.
pub fn place() -> TempDir {
    let dir = TempDir::new();
    dir.write("one/.oncebit/lessons.json", &graph("first"));
    dir.write(&format!("one/{OWN}/lessons.json"), &graph("hosted"));
    dir.write("two/.oncebit/lessons.json", &graph("second"));
    for name in ["one/src/a.ts", "two/src/a.ts", "plain/src/a.ts", "tmp/keep"] {
        dir.write(name, "");
    }
    dir
}
