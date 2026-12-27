//! Keeps the files that lessons write while they run out of Git.
use crate::lessons::error::Result;
use crate::lessons::graph::place::Place;
use crate::sys::{git, git_files::ensure_gitignore_entries};

/// The three logs, the lock, what a stopped save leaves behind, and the snapshot of the exact index.
const OWN_FILES: [&str; 6] =
    ["recall-log.jsonl", "capture-log.jsonl", "outcome-log.jsonl", ".lessons.lock/", "*.tmp", "cache/"];
/// AgentsMesh makes the same lines.
const FILES_OF_AGENTSMESH: [&str; 5] = [
    ".agentsmesh/lessons/recall-log.jsonl",
    ".agentsmesh/lessons/capture-log.jsonl",
    ".agentsmesh/lessons/outcome-log.jsonl",
    ".agentsmesh/lessons/.lessons.lock/",
    ".agentsmesh/lessons/*.tmp",
];

/// The file with these lines, relative to the project.
pub fn ignore_file(place: Place) -> &'static str {
    match place {
        Place::Own => ".oncebit/.gitignore",
        Place::AgentsMesh => ".gitignore",
    }
}

/// Adds what the file does not cover yet and tells whether it changed.
pub fn ignore_runtime_files(root: &str) -> Result<bool> {
    let place = Place::of(root);
    let entries = if place == Place::Own { &OWN_FILES[..] } else { &FILES_OF_AGENTSMESH };
    Ok(ensure_gitignore_entries(root, ignore_file(place), entries)?)
}

/// A line such as `.*` in an ignore file would keep the rules on this computer.
pub fn hidden_graph_warning(root: &str) -> Option<String> {
    let graph = Place::of(root).graph();
    let is_hidden = git::run(root, &["check-ignore", "-q", "--", graph], None).ok();
    is_hidden.then(|| format!("Git ignores {graph}, so your team does not get the rules. `git check-ignore -v {graph}` shows the line that does it."))
}
