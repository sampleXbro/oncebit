//! Keeps the files that lessons write while they run out of Git.
use crate::lessons::error::Result;
use crate::lessons::graph::place;
use crate::sys::{git, git_files::ensure_gitignore_entries};

/// The three logs, the lock, what a stopped save leaves behind, and the snapshot of the exact index.
const OWN_FILES: [&str; 6] =
    ["recall-log.jsonl", "capture-log.jsonl", "outcome-log.jsonl", ".lessons.lock/", "*.tmp", "cache/"];
/// The file with these lines, relative to the project.
pub const IGNORE_FILE: &str = ".oncebit/.gitignore";

/// Adds what the file does not cover yet and tells whether it changed.
pub fn ignore_runtime_files(root: &str) -> Result<bool> {
    Ok(ensure_gitignore_entries(root, IGNORE_FILE, &OWN_FILES)?)
}

/// A line such as `.*` in an ignore file would keep the rules on this computer.
pub fn hidden_graph_warning(root: &str) -> Option<String> {
    let graph = place::graph();
    let is_hidden = git::run(root, &["check-ignore", "-q", "--", graph], None).ok();
    is_hidden.then(|| format!("Git ignores {graph}, so your team does not get the rules. `git check-ignore -v {graph}` shows the line that does it."))
}
