//! The paths Git tracks and the ones its history removed.
use crate::sys::git;
use std::collections::HashSet;
use std::time::Duration;

/// A slower scan reads as unknown, never as removed.
const GIT_SCAN_TIMEOUT: Duration = Duration::from_secs(3);

/// Project-relative paths.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathHistory {
    /// In the index, so alive even when missing from disk.
    pub tracked: HashSet<String>,
    /// Deleted by a commit that HEAD contains.
    pub deleted: HashSet<String>,
    /// The old names of renamed files.
    pub renamed_away: HashSet<String>,
}

/// No path filter here: it would turn a rename out of the filter into a plain deletion.
const LOG_ARGS: [&str; 10] = [
    "log", "HEAD", "--relative", "-M", "--diff-filter=DR", "--name-status", "-z", "--no-color",
    "--no-show-signature", "--pretty=format:",
];

/// `None` means unknown: not a Git folder, no commit yet, or Git failed or took too long.
pub fn scan_path_history(root: &str) -> Option<PathHistory> {
    let tracked = git::run(root, &["ls-files", "-z"], Some(GIT_SCAN_TIMEOUT));
    if !tracked.ok() {
        return None;
    }
    let log = git::run(root, &LOG_ARGS, Some(GIT_SCAN_TIMEOUT));
    log.ok().then(|| {
        let tracked = tracked.stdout.split('\0').filter(|path| !path.is_empty()).map(str::to_string).collect();
        let (deleted, renamed_away) = parse_removals(&log.stdout);
        PathHistory { tracked, deleted, renamed_away }
    })
}

/// A status, then one path for a deletion or the old and the new path for a rename.
fn parse_removals(out: &str) -> (HashSet<String>, HashSet<String>) {
    let (mut deleted, mut renamed_away) = (HashSet::new(), HashSet::new());
    let mut tokens = out.split('\0');
    while let Some(status) = tokens.next() {
        let target = match status.chars().next() {
            Some('D') => &mut deleted,
            Some('R') => &mut renamed_away,
            _ => continue,
        };
        if let Some(path) = tokens.next().filter(|path| !path.is_empty()) {
            target.insert(path.to_string());
        }
        if status.starts_with('R') {
            tokens.next();
        }
    }
    (deleted, renamed_away)
}
