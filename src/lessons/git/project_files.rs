//! The files on disk, for judging whether a file glob can still match.
use super::history::{PathHistory, scan_path_history};
use crate::sys::path::from_system;
use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::Path;

/// Build output stays in: a glob for a built, ignored file is alive.
const SKIP_DIRS: [&str; 2] = [".git", "node_modules"];

/// A limit, so a strange tree cannot run away.
const MAX_FILES: usize = 200_000;

#[derive(Debug)]
pub struct ProjectFiles {
    /// Project-relative paths.
    pub paths: HashSet<String>,
    root: Option<String>,
    history: OnceCell<Option<PathHistory>>,
}

impl ProjectFiles {
    /// A fixed list with known history, or `None` for no evidence.
    pub fn new(paths: HashSet<String>, history: Option<PathHistory>) -> Self {
        Self { paths, root: None, history: OnceCell::from(history) }
    }

    /// Git evidence, read at the first call; `None` means nothing can be proven gone.
    pub fn history(&self) -> Option<&PathHistory> {
        self.history.get_or_init(|| scan_path_history(self.root.as_deref()?)).as_ref()
    }
}

/// Every file below `root`, or `None` when the list would be incomplete.
pub fn list_project_files(root: &str) -> Option<ProjectFiles> {
    list_up_to(root, MAX_FILES)
}

pub fn list_up_to(root: &str, max_files: usize) -> Option<ProjectFiles> {
    let mut paths = HashSet::new();
    let mut folders = vec![(Path::new(root).to_path_buf(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in std::fs::read_dir(folder).ok()? {
            let entry = entry.ok()?;
            let name = from_system(entry.file_name());
            let kind = entry.file_type().ok()?;
            if kind.is_dir() && !SKIP_DIRS.contains(&name.as_str()) {
                folders.push((entry.path(), format!("{prefix}{name}/")));
            } else if kind.is_file() {
                paths.insert(format!("{prefix}{name}"));
                if paths.len() > max_files {
                    return None;
                }
            }
        }
    }
    Some(ProjectFiles { paths, root: Some(root.to_string()), history: OnceCell::new() })
}
