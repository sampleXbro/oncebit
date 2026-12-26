//! Whether a file glob that matches nothing on disk can match again.
use super::get_glob_matcher;
use super::scan::is_glob;
use crate::lessons::git::history::PathHistory;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingGlobState {
    /// Matches a tracked path: deleted from disk, not yet by a commit.
    Live,
    /// The history removed what it matched. Only this state may be detached.
    Dead,
    /// No proof: the path may be new, ignored or on another branch.
    Pending,
}

/// A wildcard glob is dead only when its files were renamed away. Deleted ones are a class of
/// files that come and go, like the changesets of each release.
pub fn missing_glob_state(pattern: &str, history: Option<&PathHistory>) -> MissingGlobState {
    let (Some(matcher), Some(history)) = (get_glob_matcher(pattern), history) else {
        return MissingGlobState::Pending;
    };
    let any = |paths: &HashSet<String>| paths.iter().any(|path| matcher.test(path, None));
    if any(&history.tracked) {
        MissingGlobState::Live
    } else if any(&history.renamed_away) || (!is_glob(pattern) && any(&history.deleted)) {
        MissingGlobState::Dead
    } else {
        MissingGlobState::Pending
    }
}
