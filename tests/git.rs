//! Git helpers on a real repository in a temp folder.
mod common;
mod repo;

use common::TempDir;
use oncebit::lessons::git::{history::scan_path_history, project_files::{list_project_files, list_up_to}};
use oncebit::sys::git;
use repo::Repo;
use std::collections::HashSet;
use std::time::Duration;

fn names(items: &[&str]) -> HashSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn history_tells_deleted_from_renamed() {
    let repo = Repo::new();
    let dir = &repo.dir;
    assert_eq!(scan_path_history(&dir.path()), None, "no commit yet");
    dir.write("src/old name.ts", "a long enough body to be seen as the same file\nsecond line\n");
    dir.write("gone.md", "bye\n");
    dir.write("kept/é.txt", "stays\n");
    repo.commit("x");
    std::fs::rename(dir.join("src/old name.ts"), dir.join("src/new.ts")).unwrap();
    std::fs::remove_file(dir.join("gone.md")).unwrap();
    repo.commit("x");
    std::fs::remove_file(dir.join("kept/é.txt")).unwrap();
    let history = scan_path_history(&dir.path()).unwrap();
    assert_eq!(history.tracked, names(&["src/new.ts", "kept/é.txt"]));
    let mut removed = history.removed;
    removed.sort();
    assert_eq!(removed, [("gone.md".to_string(), None), ("src/old name.ts".to_string(), Some("src/new.ts".to_string()))]);
    let below = scan_path_history(&dir.join("src")).unwrap();
    assert_eq!(below.removed, [("old name.ts".to_string(), Some("new.ts".to_string()))], "paths are relative to the project");
}

#[test]
fn project_files_skip_git_and_packages_but_keep_build_output() {
    let repo = Repo::new();
    let dir = &repo.dir;
    for name in ["a.ts", "dist/b.js", "node_modules/p/c.js", "x/node_modules/d.js", ".hidden/e"] {
        dir.write(name, "");
    }
    let files = list_project_files(&dir.path()).unwrap();
    assert_eq!(files.paths, names(&["a.ts", "dist/b.js", ".hidden/e"]));
    assert!(files.history().is_none(), "no commit yet");
    assert!(list_up_to(&dir.path(), 2).is_none(), "an incomplete list is no list");
    assert!(list_project_files(&dir.join("missing")).is_none());
}

#[test]
fn a_slow_or_missing_git_folder_fails_quietly() {
    let dir = TempDir::new();
    assert_ne!(git::run(&dir.path(), &["rev-parse", "HEAD"], None).status, 0);
    assert_eq!(git::run(&dir.join("missing"), &["status"], None).status, -1);
    let slow = git::run(&dir.path(), &["-c", "alias.nap=!sleep 5", "nap"], Some(Duration::from_millis(50)));
    assert_eq!(slow.status, -1);
}
