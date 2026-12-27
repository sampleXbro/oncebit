//! Whether a file glob that matches nothing on disk can match again.
use super::get_glob_matcher;
use super::scan::is_glob;
use crate::lessons::git::history::PathHistory;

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
    let mut removed = history.removed.iter().filter(|(_, new)| new.is_some() || !is_glob(pattern));
    if history.tracked.iter().any(|path| matcher.test(path, None)) {
        MissingGlobState::Live
    } else if removed.any(|(old, _)| matcher.test(old, None)) {
        MissingGlobState::Dead
    } else {
        MissingGlobState::Pending
    }
}
