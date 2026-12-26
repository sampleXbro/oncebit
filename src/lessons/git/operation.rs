//! Which Git operation is unfinished, to name the command that ends it.
use crate::js::text::trim;
use crate::sys::path::{join, resolve};
use crate::sys::{fs, git};

/// An operation that can stop on a conflict in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitOperation {
    Merge,
    Rebase,
    CherryPick,
    Revert,
    /// The repository has nothing unfinished.
    Idle,
}

impl GitOperation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
            Self::Idle => "none",
        }
    }
}

/// What Git leaves in its folder until the operation ends. A rebase comes first, because it can
/// leave the marks of a cherry-pick too.
const MARKS: [(&str, GitOperation); 5] = [
    ("rebase-merge", GitOperation::Rebase),
    ("rebase-apply", GitOperation::Rebase),
    ("CHERRY_PICK_HEAD", GitOperation::CherryPick),
    ("REVERT_HEAD", GitOperation::Revert),
    ("MERGE_HEAD", GitOperation::Merge),
];

/// The unfinished operation in the repository of `root`; `None` outside Git.
pub fn git_operation(root: &str) -> Option<GitOperation> {
    let found = git::run(root, &["rev-parse", "--git-dir"], None);
    let git_dir = found.ok().then(|| resolve(root, trim(&found.stdout)))?;
    let unfinished = MARKS.iter().find(|(name, _)| fs::exists(&join(&git_dir, name)));
    Some(unfinished.map_or(GitOperation::Idle, |(_, operation)| *operation))
}
