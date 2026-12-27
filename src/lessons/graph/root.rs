//! Finds the project a folder belongs to.
use crate::sys::path::{dirname, join};
use crate::sys::{env, fs};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootKind {
    Lessons,
    /// The file of a host marks it.
    Marked,
    Git,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocatedRoot {
    pub root: String,
    pub kind: RootKind,
}

/// Walks up from `start` to the nearest folder with lessons, else to the nearest marked one, else to the top of the Git
/// checkout. A checkout never uses the lessons of a folder above it, and the home folder is never a project: its graph
/// would apply everywhere.
pub fn locate_project_root(start: &str, has_lessons: impl Fn(&str) -> bool, is_marked: impl Fn(&str) -> bool) -> Option<LocatedRoot> {
    let stops = env::home_dirs();
    let mut dir = start.to_string();
    let mut marked = None;
    loop {
        if env::is_home(&stops, &dir) {
            return marked;
        }
        if has_lessons(&dir) {
            return Some(LocatedRoot { root: dir, kind: RootKind::Lessons });
        }
        if marked.is_none() && is_marked(&dir) {
            marked = Some(LocatedRoot { root: dir.clone(), kind: RootKind::Marked });
        }
        // A file in worktrees and submodules.
        if fs::exists(&join(&dir, ".git")) {
            return marked.or(Some(LocatedRoot { root: dir, kind: RootKind::Git }));
        }
        let parent = dirname(&dir);
        if parent == dir {
            return marked;
        }
        dir = parent;
    }
}

pub fn is_home_directory(dir: &str) -> bool {
    env::is_home(&env::home_dirs(), &env::absolute(dir))
}
