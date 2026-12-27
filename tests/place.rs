//! Where the rules of a project are, and that `.oncebit/` holds everything a project needs.
mod common;
mod repo;

use common::{TempDir, run};
use oncebit::lessons::graph::paths::{find_lessons_root, graph_file_path, lessons_paths};
use oncebit::lessons::graph::place;
use oncebit::lessons::init::ignores::ignore_runtime_files;
use oncebit::lessons::union::driver::{ATTRIBUTE, ATTRIBUTES_FILE, DriverStatus, ensure_merge_driver};
use oncebit::sys::fs;
use repo::Repo;

const OWN: &str = ".oncebit/lessons.json";

fn add(root: &str, rule: &str, file: &str) {
    let done = run(&["add", rule, "--topic", "t", "--topic-summary", "T.", "--file", file], root).unwrap();
    assert_eq!(done.exit, 0, "{done:?}");
}

#[test]
fn a_project_keeps_its_rules_in_its_own_folder() {
    let dir = TempDir::new();
    add(&dir.path(), "Rule.", "src/a.ts");
    assert!(dir.read(OWN).contains("Rule."));
    assert_eq!(fs::list_dir(&dir.path()).unwrap(), [".oncebit"]);
    assert_eq!(find_lessons_root(&dir.path()), Some(dir.path()));
}

#[test]
fn only_rules_and_settings_make_a_project() {
    for (file, want) in [
        (OWN, true),
        (".oncebit/config.json", true),
        // The links and the snapshot of the exact index are no rules.
        (".oncebit/links.json", false),
        (".oncebit/cache/project.idx", false),
    ] {
        let dir = TempDir::new();
        dir.write(file, "{}");
        assert_eq!(place::is_used(&dir.path()), want, "{file}");
    }
}

#[test]
fn all_files_of_a_project_are_in_one_folder() {
    let dir = TempDir::new();
    let paths = lessons_paths(&dir.path());
    assert_eq!([paths.base, paths.graph.clone(), paths.config], [".oncebit", OWN, ".oncebit/config.json"].map(|name| dir.join(name)));
    assert_eq!(graph_file_path(&dir.path()), paths.graph);
}

#[test]
fn git_ignores_what_belongs_to_one_computer() {
    let repo = Repo::new();
    repo.dir.write(".oncebit/config.json", "{}");
    assert_eq!(ignore_runtime_files(&repo.root()).unwrap(), true);
    assert_eq!(ignore_runtime_files(&repo.root()).unwrap(), false);
    assert!(!fs::exists(&repo.dir.join(".gitignore")));
    for name in ["recall-log.jsonl", "capture-log.jsonl", "outcome-log.jsonl", ".lessons.lock/owner", "lessons.json.12.tmp", "cache/project.idx"] {
        repo.dir.write(&format!(".oncebit/{name}"), "");
    }
    for name in [OWN, ".oncebit/links.json"] {
        repo.dir.write(name, "{}");
    }
    repo.git(&["add", "-A"]);
    let listed = repo.git(&["ls-files"]);
    assert_eq!(listed.lines().collect::<Vec<_>>(), [".oncebit/.gitignore", ".oncebit/config.json", OWN, ".oncebit/links.json"]);
}

/// Two branches add a rule each, and Git merges them with the driver that `.oncebit/.gitattributes` names.
#[test]
fn git_merges_the_rules_of_two_branches() {
    let repo = Repo::new();
    repo.dir.write(ATTRIBUTES_FILE, &format!("{ATTRIBUTE}\n"));
    add(&repo.root(), "First.", "a.ts");
    assert!(matches!(ensure_merge_driver(&repo.root()).status, DriverStatus::Configured | DriverStatus::Failed { .. }));
    // The test may not have the program on PATH, so it is named with its place.
    repo.git(&["config", "merge.oncebit.driver", &format!("'{}' merge-driver %O %A %B %P", env!("CARGO_BIN_EXE_oncebit"))]);
    repo.commit("base");
    for side in ["left", "right"] {
        repo.git(&["checkout", "-q", "-b", side, "main"]);
        add(&repo.root(), &format!("Of the {side} side."), &format!("{side}.ts"));
        repo.commit(side);
    }
    repo.git(&["merge", "-q", "--no-edit", "left"]);
    let merged = repo.dir.read(OWN);
    assert!(["First.", "Of the left side.", "Of the right side."].iter().all(|rule| merged.contains(rule)), "{merged}");
}

/// Messages name the file that a person has to look at.
#[test]
fn messages_name_the_place() {
    let dir = TempDir::new();
    dir.write(OWN, "<<<<<<< a\n{}\n=======\n{}\n>>>>>>> b\n");
    for command in [&["query", "--file", "a"][..], &["validate"], &["topics"], &["resolve"]] {
        let done = run(command, &dir.path()).map_or_else(|error| error.message, |done| format!("{done:?}"));
        assert!(done.contains(OWN), "{command:?}: {done}");
    }
}
