//! `oncebit mcp`: which folder the server works in.
use super::flags::{Flags, string};
use crate::lessons::graph::paths::{find_lessons_project_root, find_lessons_root};
use crate::sys::path::{from_system, resolve};
use crate::sys::{env, fs};

/// The folder of `--root`, else `cwd`. A client may start the server anywhere. Claude Code names the project in
/// `CLAUDE_PROJECT_DIR`, which counts when `cwd` has no lessons. A typing mistake must not end in another project.
pub(super) fn served_folder(flags: &Flags, cwd: String) -> Result<String, String> {
    let full = |folder: &str| resolve(&cwd, &from_system(folder));
    if let Some(root) = string(flags, "root") {
        let folder = full(root);
        return if fs::is_dir(&folder) { Ok(folder) } else { Err(format!("--root: {folder} is not a folder")) };
    }
    let named = || env::var("CLAUDE_PROJECT_DIR").filter(|dir| !dir.is_empty()).map(|dir| full(&dir));
    let project = |dir: &String| fs::is_dir(dir) && find_lessons_project_root(dir).is_some();
    let other = if find_lessons_root(&cwd).is_none() { named().filter(project) } else { None };
    Ok(other.unwrap_or(cwd))
}
