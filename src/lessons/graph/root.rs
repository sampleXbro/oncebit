//! Finds the project a folder belongs to.
use crate::sys::path::{dirname, join};
use crate::sys::{env, fs};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootKind {
    Lessons,
    Git,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocatedRoot {
    pub root: String,
    pub kind: RootKind,
}

/// Walks up from `start` to the nearest folder with lessons, else to the top of the Git checkout. A checkout never uses
/// the lessons of a folder above it, and the home folder is never a project: its graph would apply everywhere.
pub fn locate_project_root(start: &str, has_lessons: impl Fn(&str) -> bool) -> Option<LocatedRoot> {
    let stops = env::home_dirs();
    let mut dir = start.to_string();
    loop {
        if env::is_home(&stops, &dir) {
            return None;
        }
        if has_lessons(&dir) {
            return Some(LocatedRoot { root: dir, kind: RootKind::Lessons });
        }
        // A file in worktrees and submodules.
        if fs::exists(&join(&dir, ".git")) {
            return Some(LocatedRoot { root: dir, kind: RootKind::Git });
        }
        let parent = dirname(&dir);
        if parent == dir {
            return None;
        }
        dir = parent;
    }
}

pub fn is_home_directory(dir: &str) -> bool {
    env::is_home(&env::home_dirs(), &env::absolute(dir))
}
