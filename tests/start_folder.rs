//! The folder a command starts in: one that is gone, and one with a backslash in its name.
#![cfg(unix)]
mod common;

use common::TempDir;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const GONE: &str = "ENOENT: process.cwd failed with error no such file or directory, the current working \
    directory was likely removed without changing the working directory, uv_cwd";

/// Start the program from a shell that is in `folder`, after `first`.
fn run(folder: &str, first: &str, args: &[&str]) -> Output {
    let mut shell = Command::new("sh");
    shell.args(["-c", &format!("{first} exec \"$0\" \"$@\""), env!("CARGO_BIN_EXE_oncebit")]).args(args);
    shell.current_dir(folder).env("HOME", env!("CARGO_TARGET_TMPDIR")).stdin(Stdio::null()).output().unwrap()
}

fn texts(output: &Output) -> (i32, String, String) {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (output.status.code().unwrap_or(-1), text(&output.stdout), text(&output.stderr))
}

#[test]
fn a_folder_that_is_gone_is_a_failure_and_never_the_root_folder() {
    let dir = TempDir::new();
    let gone = "mkdir -p gone && cd gone && rmdir ../gone &&";
    let add = ["lessons", "add", "Never saved.", "--topic", "t", "--new-topic", "--topic-summary", "T", "--trigger-kw", "x"];
    for args in [&["lessons", "topics"][..], &["lessons", "hook"], &["lessons", "nope"], &["init", "--lessons"], &["mcp"], &add] {
        assert_eq!(texts(&run(&dir.path(), gone, args)), (1, String::new(), format!("✗ {GONE}\n")), "{args:?}");
        let json = [args, &["--json"]].concat();
        let envelope = format!("{{\"success\":false,\"command\":\"{}\",\"error\":\"{GONE}\"}}\n", args[0]);
        assert_eq!(texts(&run(&dir.path(), gone, &json)), (1, envelope, String::new()), "{json:?}");
    }
    let (code, help, _) = texts(&run(&dir.path(), gone, &["lessons", "topics", "--help"]));
    assert!(code == 0 && help.starts_with("oncebit lessons topics"), "{help}");
    assert!(!Path::new("/.agentsmesh").exists());
}

#[test]
fn a_backslash_is_part_of_a_name() {
    let dir = TempDir::new();
    dir.write(r"a\b/src/x\y.ts", "");
    dir.write(r"a\b/src/z.ts", "");
    let project = dir.join(r"a\b");
    let add = ["lessons", "add", "Rule one.", "--topic", "t", "--new-topic", "--topic-summary", "T", "--trigger-file", "src/z.ts"];
    let (code, out, err) = texts(&run(&project, "", &add));
    assert_eq!(code, 0, "{out}{err}");
    assert!(Path::new(&project).join(".agentsmesh/lessons/lessons.json").is_file());
    assert!(!Path::new(&dir.join("a")).exists());
    assert_eq!(texts(&run(&project, "", &["lessons", "query", "--file", "src/z.ts"])).1, "Rule one.\n");
}
