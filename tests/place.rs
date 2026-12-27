//! Where the rules of a project are, and that `.oncebit/` holds everything a project needs.
mod common;
mod repo;

use common::{TempDir, run};
use oncebit::lessons::graph::paths::{find_lessons_root, graph_file_path, lessons_paths};
use oncebit::lessons::graph::place::{Place, passed_over};
use oncebit::lessons::init::{ignores::ignore_runtime_files, init_lessons};
use oncebit::lessons::union::driver::{DriverStatus, attributes, ensure_merge_driver};
use oncebit::sys::fs;
use repo::Repo;

const OWN: &str = ".oncebit/lessons.json";
const HOST: &str = ".agentsmesh/lessons/lessons.json";

fn add(root: &str, rule: &str, file: &str) {
    let done = run(&["add", rule, "--topic", "t", "--topic-summary", "T.", "--file", file], root).unwrap();
    assert_eq!(done.exit, 0, "{done:?}");
}

#[test]
fn a_new_project_keeps_its_rules_in_its_own_folder() {
    let dir = TempDir::new();
    assert_eq!(Place::of(&dir.path()), Place::Own);
    add(&dir.path(), "Rule.", "src/a.ts");
    assert!(dir.read(OWN).contains("Rule.") && !fs::exists(&dir.join(".agentsmesh")));
    assert_eq!(find_lessons_root(&dir.path()), Some(dir.path()));
}

#[test]
fn a_project_of_agentsmesh_keeps_them_where_agentsmesh_looks() {
    let dir = TempDir::of_agentsmesh();
    add(&dir.path(), "Rule.", "src/a.ts");
    assert!(dir.read(HOST).contains("Rule.") && !fs::exists(&dir.join(".oncebit")));
}

/// Rules never move, whatever else changes in the project.
#[test]
fn rules_stay_where_they_are() {
    for (files, want) in [
        (&[HOST][..], Place::AgentsMesh),
        (&[".agentsmesh/lessons/config.json"], Place::AgentsMesh),
        (&[".agentsmesh/lessons/index.yaml"], Place::AgentsMesh),
        // A merge can take the graph away.
        (&[".agentsmesh/lessons/.gitkeep"], Place::AgentsMesh),
        (&[".agentsmesh/rules/a.md"], Place::Own),
        (&["agentsmesh.yaml", OWN], Place::Own),
        (&["agentsmesh.yaml", ".oncebit/config.json"], Place::Own),
        (&[HOST, OWN], Place::Own),
        // The links and the snapshot of the exact index are no rules.
        (&[HOST, ".oncebit/links.json", ".oncebit/cache/agentsmesh.idx"], Place::AgentsMesh),
        (&["agentsmesh.yaml", ".oncebit/links.json"], Place::AgentsMesh),
    ] {
        let dir = TempDir::new();
        files.iter().for_each(|file| drop(dir.write(file, "{}")));
        assert_eq!(Place::of(&dir.path()), want, "{files:?}");
        assert_eq!(passed_over(&dir.path()).is_some(), files == [HOST, OWN], "{files:?}");
    }
}

/// The rules are out of reach then. A second set of rules would hide that.
#[cfg(unix)]
#[test]
fn a_link_to_nowhere_still_belongs_to_agentsmesh() {
    for link in [".agentsmesh", ".agentsmesh/lessons"] {
        let dir = TempDir::new();
        let at = std::path::PathBuf::from(dir.join(link));
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(dir.join("gone"), &at).unwrap();
        assert_eq!(Place::of(&dir.path()), Place::AgentsMesh, "{link}");
    }
}

/// Oncebit came first, and AgentsMesh later. What the agents read must name the file that counts.
#[test]
fn the_files_for_agentsmesh_name_the_place_of_the_rules() {
    let dir = TempDir::new();
    add(&dir.path(), "Rule.", "src/a.ts");
    dir.write("agentsmesh.yaml", "version: 1\n");
    for _ in 0..2 {
        init_lessons(&dir.path(), None).unwrap();
        for file in [".agentsmesh/rules/_root.md", ".agentsmesh/skills/lessons/SKILL.md"] {
            let text = dir.read(file);
            assert!(text.contains(OWN) && !text.contains(HOST), "{file}: {text}");
        }
        assert_eq!(dir.read(".agentsmesh/rules/_root.md").matches("lessons-contract:start").count(), 1);
    }
}

#[test]
fn all_files_of_a_project_are_in_one_folder() {
    let dir = TempDir::new();
    let paths = lessons_paths(&dir.path());
    assert_eq!([paths.base, paths.graph.clone(), paths.config], [".oncebit", OWN, ".oncebit/config.json"].map(|name| dir.join(name)));
    assert_eq!(graph_file_path(&dir.path()), paths.graph);
    // Only AgentsMesh had an older form.
    assert_eq!(paths.index, dir.join(".agentsmesh/lessons/index.yaml"));
}

#[test]
fn git_ignores_what_belongs_to_one_computer() {
    let repo = Repo::new();
    repo.dir.write(".oncebit/config.json", "{}");
    assert_eq!(ignore_runtime_files(&repo.root()).unwrap(), true);
    assert_eq!(ignore_runtime_files(&repo.root()).unwrap(), false);
    assert!(!fs::exists(&repo.dir.join(".gitignore")));
    for name in ["recall-log.jsonl", "capture-log.jsonl", "outcome-log.jsonl", ".lessons.lock/owner", "lessons.json.12.tmp", "cache/agentsmesh.idx"] {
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
    let (file, line) = attributes(Place::Own);
    repo.dir.write(file, &format!("{line}\n"));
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
    let conflict = "<<<<<<< a\n{}\n=======\n{}\n>>>>>>> b\n";
    for (dir, graph, other) in [(TempDir::new(), OWN, HOST), (TempDir::of_agentsmesh(), HOST, OWN)] {
        dir.write(graph, conflict);
        for command in [&["query", "--file", "a"][..], &["validate"], &["topics"], &["resolve"]] {
            let done = run(command, &dir.path()).map_or_else(|error| error.message, |done| format!("{done:?}"));
            assert!(done.contains(graph) && !done.contains(other), "{command:?}: {done}");
        }
    }
}

/// Nobody should wonder why a rule is never shown: its file is there, and does not count.
#[test]
fn validate_names_the_file_that_does_not_count() {
    let dir = TempDir::of_agentsmesh();
    let findings = || format!("{:?}", run(&["validate"], &dir.path()).unwrap().lines);
    add(&dir.path(), "Old rule.", "a.ts");
    assert!(!findings().contains("TWO_PLACES"));
    dir.write(OWN, &dir.read(HOST));
    let said = findings();
    assert!(said.contains("TWO_PLACES") && said.contains(&format!("{OWN} counts")) && said.contains(HOST), "{said}");
}
