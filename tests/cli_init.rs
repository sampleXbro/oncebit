//! `oncebit init` as a program: its options, what it tells, and where it does nothing.
mod common;

use common::TempDir;
use std::process::Command;

struct Sandbox(TempDir);

impl Sandbox {
    fn new() -> Self {
        Self(TempDir::new())
    }

    /// Returns stdout and stderr.
    fn call(&self, args: &[&str], code: i32) -> (String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_oncebit")).args(args).current_dir(self.0.path()).output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        let (stdout, stderr) = (text(out.stdout), text(out.stderr));
        assert_eq!(out.status.code(), Some(code), "{stderr}");
        (stdout, stderr)
    }

    fn has(&self, name: &str) -> bool {
        std::fs::exists(self.0.join(name)).unwrap()
    }
}

/// Rules for agents and scripts of older versions still have these.
#[test]
fn init_takes_the_options_of_older_versions() {
    let dir = Sandbox::new();
    for flags in [&[][..], &["--lessons"], &["--lessons", "--yes"], &["--targets", "claude-code,cursor"], &["--targets=claude-code"], &["--all-targets"]] {
        dir.call(&[&["init"], flags].concat(), 0);
    }
    let refused = dir.call(&["init", "--lessons", "--global"], 2);
    assert_eq!(refused, (String::new(), "✗ --global does not exist here: the rules belong to a project. Run `oncebit init` in its folder.\n".into()));
    assert!(dir.call(&["init", "--nope"], 2).1.contains("Unknown option --nope"));
}

/// The next step has to be one that works in this project.
#[test]
fn init_names_the_next_step() {
    let dir = Sandbox::new();
    dir.0.write(".git/HEAD", "");
    let said = |args: &[&str]| {
        let (stdout, stderr) = dir.call(args, 0);
        stdout + &stderr
    };
    let none = said(&["init"]);
    assert!(none.contains("oncebit init --agent claude") && none.contains("/docs/lessons.md#use-the-mcp-server"), "{none}");
    let both = said(&["init", "-a", "codex", "-a", "claude-code"]);
    assert!(both.contains("ready for Claude Code and Codex. The rules are in .oncebit/lessons.json.") && both.contains("/hooks"), "{both}");
    let again = said(&["init", "--agent", "codex, claude"]);
    assert!(again.contains("Everything is up to date for Claude Code and Codex.") && !again.contains("Created"), "{again}");
    for said in [none, both, again] {
        assert!(!said.contains("agentsmesh"), "{said}");
    }
    dir.0.write("agentsmesh.yaml", "version: 1\ntargets: [claude-code]\n");
    let host = said(&["init", "--agent", "claude"]);
    assert!(host.contains("run `agentsmesh generate`") && host.contains("`--agent` changes nothing here"), "{host}");
}

#[test]
fn init_refuses_what_it_does_not_know() {
    let dir = Sandbox::new();
    for (agents, why) in [("claud", "Did you mean claude?"), ("vim", "Use claude, codex, cursor, gemini, copilot"), ("none,claude", "Unknown agent \"none\"")] {
        let (_, said) = dir.call(&["init", "--agent", agents], 2);
        assert!(said.contains(why) && !dir.has(".oncebit"), "{said}");
    }
    dir.call(&["init", "--agent", "none"], 0);
    assert!(dir.has(".oncebit/config.json"));
}

/// The settings of an agent in the home folder count for every project.
#[test]
fn init_leaves_the_home_folder_alone() {
    let dir = Sandbox::new();
    dir.0.write(".claude/settings.json", "{}");
    let out = Command::new(env!("CARGO_BIN_EXE_oncebit")).arg("init").current_dir(dir.0.path()).envs([("HOME", dir.0.path()), ("USERPROFILE", dir.0.path())]).output().unwrap();
    assert!(out.status.code() == Some(2) && String::from_utf8_lossy(&out.stderr).contains("home folder"), "{out:?}");
    assert!(!dir.has(".oncebit") && dir.0.read(".claude/settings.json") == "{}");
}
