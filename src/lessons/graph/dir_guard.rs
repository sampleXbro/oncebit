//! Keeps what we write inside the project. Git stores links, so a cloned repository can point
//! `.agentsmesh/lessons`, or `.agentsmesh` itself, anywhere.
use super::paths::lessons_paths;
use crate::lessons::error::{LessonsError, Result};
use crate::sys::{contain::resolves_inside_root, fs, path::to_slash};

pub fn lessons_dir_inside_project(root: &str) -> bool {
    resolves_inside_root(root, &lessons_paths(root).base)
}

/// Fails unless lessons may be written, locked or set up in this project.
pub fn assert_lessons_dir_inside_project(root: &str) -> Result<()> {
    if lessons_dir_inside_project(root) {
        return Ok(());
    }
    let base = lessons_paths(root).base;
    let place = fs::real_path(&base).map_or_else(|_| "a path that does not exist".into(), |real| to_slash(&real));
    Err(LessonsError::coded("LESSONS_DIR_OUTSIDE_PROJECT", format!(
        "{} resolves to {place}, outside the project {}. oncebit only writes lessons inside the project; \
         replace the link with a real folder.",
        to_slash(&base), to_slash(root)
    )))
}
