//! A Git repository in a temp folder that knows nothing of the settings of the user.
#![allow(dead_code)]
use crate::common::TempDir;
use oncebit::sys::git::{self, GitResult};
use std::io::Write;
use std::process::{Command, Stdio};

pub const GRAPH: &str = ".agentsmesh/lessons/lessons.json";
/// The line of a project of AgentsMesh.
pub const ATTRIBUTE: &str = ".agentsmesh/lessons/lessons.json merge=agentsmesh-lessons";

pub struct Repo {
    pub dir: TempDir,
}

impl Repo {
    pub fn new() -> Self {
        let repo = Self { dir: TempDir::new() };
        repo.git(&["init", "-q", "--initial-branch=main"]);
        repo
    }

    pub fn root(&self) -> String {
        self.dir.path()
    }

    pub fn try_git(&self, args: &[&str]) -> GitResult {
        git::run(&self.root(), args, None)
    }

    pub fn git(&self, args: &[&str]) -> String {
        let result = self.try_git(args);
        assert!(result.ok(), "git {args:?}: {}{}", result.stdout, result.stderr);
        result.stdout
    }

    /// Runs a command of Git that reads its input.
    pub fn feed(&self, args: &[&str], input: &str) -> String {
        let mut git = Command::new("git");
        let mut child = git.args(args).current_dir(self.root()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "git {args:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
    }

    /// A setting of this repository only.
    pub fn setting(&self, key: &str) -> Option<String> {
        let found = self.try_git(&["config", "--local", "--get", key]);
        found.ok().then(|| found.stdout.trim_end_matches('\n').to_string())
    }
}
