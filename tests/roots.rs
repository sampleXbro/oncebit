//! Which folder counts as the project.
mod common;

use common::TempDir;
use oncebit::lessons::graph::paths::{find_lessons_project_root, find_lessons_root, lessons_activated, resolve_lessons_root};

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";

#[test]
fn the_nearest_lessons_win_inside_one_checkout() {
    let dir = TempDir::new();
    dir.write(".git", "gitdir: elsewhere");
    dir.write("agentsmesh.yaml", "");
    dir.write("a/b/file.ts", "");
    let deep = dir.join("a/b");
    assert_eq!(resolve_lessons_root(&deep), dir.path(), "the config folder without lessons");
    assert_eq!(find_lessons_root(&deep), None);
    dir.write(&format!("a/{GRAPH}"), "{}");
    assert_eq!(find_lessons_root(&deep), Some(dir.join("a")));
    dir.write(&format!("a/b/{GRAPH}"), "{}");
    assert_eq!(resolve_lessons_root(&deep), deep);
    assert!(!lessons_activated(&deep));
    dir.write("a/b/.agentsmesh/lessons/config.json", "{}");
    assert!(lessons_activated(&deep));
}

#[test]
fn a_nested_checkout_ignores_the_lessons_above_it() {
    let dir = TempDir::new();
    dir.write(GRAPH, "{}");
    dir.write("nested/.git/HEAD", "");
    dir.write("nested/src/x.ts", "");
    assert_eq!(find_lessons_root(&dir.join("nested/src")), None);
    assert_eq!(find_lessons_project_root(&dir.join("nested/src")), Some(dir.join("nested")));
}

#[test]
fn a_folder_outside_any_project_is_its_own_root() {
    let dir = TempDir::new();
    dir.write("plain/x", "");
    assert_eq!(find_lessons_project_root(&dir.join("plain")), None);
    assert_eq!(resolve_lessons_root(&dir.join("plain")), dir.join("plain"));
}
