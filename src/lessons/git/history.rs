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
    /// What the commits of HEAD deleted, or renamed to the second name. Newest first, a name can come again.
    pub removed: Vec<(String, Option<String>)>,
}

impl PathHistory {
    /// The tracked file that `path` became, through all later renames. Nothing after a deletion: a file that has the
    /// name again can be another one.
    pub fn successor(&self, path: &str) -> Option<&str> {
        // The last file with this name counts. From there on it is followed in the order of time.
        let last = self.removed.iter().position(|(old, _)| old == path)?;
        let mut name = path;
        for (old, new) in self.removed[..=last].iter().rev() {
            if old == name {
                name = new.as_deref()?;
            }
        }
        self.tracked.get(name).filter(|found| found.as_str() != path).map(String::as_str)
    }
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
        PathHistory { tracked, removed: parse_removals(&log.stdout) }
    })
}

/// A status, then one path for a deletion or the old and the new path for a rename.
fn parse_removals(out: &str) -> Vec<(String, Option<String>)> {
    let mut removed = Vec::new();
    let mut tokens = out.split('\0');
    while let Some(status) = tokens.next() {
        let mut path = || tokens.next().filter(|path| !path.is_empty()).map(str::to_string);
        match status.chars().next() {
            Some('D') => removed.extend(path().map(|old| (old, None))),
            Some('R') => removed.extend(path().map(|old| (old, path()))),
            _ => {}
        }
    }
    removed
}
