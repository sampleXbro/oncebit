//! Finds the project a folder belongs to.
use crate::sys::path::{dirname, join, resolve};
use crate::sys::{env, fs};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootKind {
    Lessons,
    Config,
    Git,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocatedRoot {
    pub root: String,
    pub kind: RootKind,
}

/// Walks up from `start` to the nearest folder with lessons, else the nearest one with
/// `agentsmesh.yaml`, else the top of the Git checkout. A checkout never uses the lessons of a
/// folder above it, and the home folder is never a project: its graph would apply everywhere.
pub fn locate_project_root(start: &str, has_lessons: impl Fn(&str) -> bool) -> Option<LocatedRoot> {
    let stops = env::home_dirs();
    let mut config: Option<String> = None;
    let mut dir = start.to_string();
    loop {
        if stops.contains(&dir) {
            break;
        }
        if has_lessons(&dir) {
            return Some(LocatedRoot { root: dir, kind: RootKind::Lessons });
        }
        if config.is_none() && fs::exists(&join(&dir, "agentsmesh.yaml")) {
            config = Some(dir.clone());
        }
        // A file in worktrees and submodules.
        if fs::exists(&join(&dir, ".git")) {
            return Some(match config {
                Some(root) => LocatedRoot { root, kind: RootKind::Config },
                None => LocatedRoot { root: dir, kind: RootKind::Git },
            });
        }
        let parent = dirname(&dir);
        if parent == dir {
            break;
        }
        dir = parent;
    }
    config.map(|root| LocatedRoot { root, kind: RootKind::Config })
}

pub fn is_home_directory(dir: &str) -> bool {
    env::home_dirs().contains(&resolve(&env::cwd(), dir))
}
