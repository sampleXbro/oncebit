//! A client for `oncebit mcp`: starts the program in a temp folder and talks to it line by line.
#![allow(dead_code)]
use crate::common::TempDir;
use std::io::{BufRead, BufReader, Lines, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// Sent after a line: calls are answered in order, so everything before its answer belongs to the line.
const END: &str = r#"{"jsonrpc":"2.0","id":"end","method":"tools/call","params":{"name":"end"}}"#;

pub struct Server {
    child: Child,
    input: Option<ChildStdin>,
    output: Lines<BufReader<ChildStdout>>,
}

impl Server {
    /// A server that works in `below` this folder. Its home and its temp folder are there too.
    pub fn start(folder: &TempDir, below: &str) -> Self {
        for name in [below, "home", "tmp"] {
            std::fs::create_dir_all(folder.join(name)).unwrap();
        }
        let mut child = Command::new(env!("CARGO_BIN_EXE_oncebit"))
            .arg("mcp")
            .current_dir(folder.join(below))
            .envs(["HOME", "USERPROFILE"].map(|name| (name, folder.join("home"))))
            .envs(["TMPDIR", "TMP", "TEMP"].map(|name| (name, folder.join("tmp"))))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let output = BufReader::new(child.stdout.take().unwrap()).lines();
        Self { input: child.stdin.take(), output, child }
    }

    /// Fails when the server does not read any more.
    pub fn send(&mut self, text: &str) -> std::io::Result<()> {
        self.input.as_mut().unwrap().write_all(text.as_bytes())
    }

    /// The answers to one line.
    pub fn ask(&mut self, line: &str) -> Vec<String> {
        self.send(&format!("{line}\n{END}\n")).unwrap();
        let end = |answer: &String| !answer.ends_with(r#","id":"end"}"#);
        self.output.by_ref().map(Result::unwrap).take_while(end).collect()
    }

    /// Close the input; the answers that were left and the exit code.
    pub fn finish(mut self) -> (Vec<String>, Option<i32>) {
        drop(self.input.take());
        let rest = self.output.by_ref().map(Result::unwrap).collect();
        (rest, self.child.wait().unwrap().code())
    }
}
