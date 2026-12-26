//! Keeps the files that lessons write while they run out of Git.
use crate::lessons::error::Result;
use crate::sys::git_files::ensure_gitignore_entries;

/// The three logs, the lock and what a stopped save leaves behind.
const RUNTIME_FILES: [&str; 5] = [
    ".agentsmesh/lessons/recall-log.jsonl",
    ".agentsmesh/lessons/capture-log.jsonl",
    ".agentsmesh/lessons/outcome-log.jsonl",
    ".agentsmesh/lessons/.lessons.lock/",
    ".agentsmesh/lessons/*.tmp",
];

/// Adds what `.gitignore` does not cover yet and tells whether it changed.
pub fn ignore_runtime_files(root: &str) -> Result<bool> {
    Ok(ensure_gitignore_entries(root, &RUNTIME_FILES)?)
}
