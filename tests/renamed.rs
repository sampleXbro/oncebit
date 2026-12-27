//! `lessons validate` names the new path of a file that a rule points to.
mod common;
mod repo;

use common::TempDir;
use repo::Repo;
use std::process::{Command, Stdio};

const BODY: &str = "a body that is long enough\nto be seen as the same file\nafter a rename\n";

fn run(dir: &TempDir, args: &[&str]) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    let done = command.args(args).current_dir(dir.path()).stdin(Stdio::null()).output().unwrap();
    assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&[done.stdout, done.stderr].concat()).into_owned()
}

fn teach(dir: &TempDir, trigger: &str) {
    run(dir, &["add", "Keep it.", "--topic", "t", "--topic-summary", "T.", "--file", trigger]);
}

fn moved(repo: &Repo, from: &str, to: &str) {
    std::fs::create_dir_all(std::path::Path::new(&repo.dir.join(to)).parent().unwrap()).unwrap();
    std::fs::rename(repo.dir.join(from), repo.dir.join(to)).unwrap();
    repo.commit("move");
}

/// The line about the dead glob.
fn dead_glob(dir: &TempDir) -> String {
    let out = run(dir, &["validate"]);
    out.lines().find(|line| line.contains("DEAD_FILE_GLOB")).unwrap_or_default().to_string()
}

fn project() -> Repo {
    let repo = Repo::new();
    repo.dir.write("src/old.rs", BODY);
    repo.commit("start");
    teach(&repo.dir, "src/old.rs");
    repo
}

#[test]
fn the_new_name_is_shown_through_several_renames() {
    let repo = project();
    assert_eq!(dead_glob(&repo.dir), "");
    moved(&repo, "src/old.rs", "src/between.rs");
    moved(&repo, "src/between.rs", "lib/new name.rs");
    let line = dead_glob(&repo.dir);
    assert!(line.ends_with("Git shows that the file is now \"lib/new name.rs\"."), "{line}");
    // The hint is right: the path attaches to the same lesson and recall finds it there.
    run(&repo.dir, &["add", "Keep it.", "--topic", "t", "--file", "lib/new name.rs"]);
    assert!(run(&repo.dir, &["query", "--file", "lib/new name.rs"]).contains("Keep it."));
}

#[test]
fn no_name_is_shown_when_the_file_is_gone_or_the_glob_is_wide() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/new.rs");
    std::fs::remove_file(repo.dir.join("src/new.rs")).unwrap();
    repo.commit("delete");
    let line = dead_glob(&repo.dir);
    assert!(line.contains("src/old.rs") && !line.contains("is now"), "{line}");

    let wide = Repo::new();
    wide.dir.write("src/old.rs", BODY);
    wide.commit("start");
    teach(&wide.dir, "src/*.rs");
    moved(&wide, "src/old.rs", "lib/new.rs");
    let line = dead_glob(&wide.dir);
    assert!(line.contains("src/*.rs") && !line.contains("is now"), "{line}");
}

#[test]
fn the_newest_move_of_a_name_counts() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/first.rs");
    repo.dir.write("src/old.rs", "another file now has the old name\nwith other text in it\nand one more line\n");
    repo.commit("again");
    moved(&repo, "src/old.rs", "src/second.rs");
    let line = dead_glob(&repo.dir);
    assert!(line.ends_with("is now \"src/second.rs\"."), "{line}");
}

#[test]
fn a_name_that_went_in_a_circle_ends_the_search() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/a.rs");
    moved(&repo, "src/a.rs", "src/old.rs");
    moved(&repo, "src/old.rs", "src/a.rs");
    assert!(dead_glob(&repo.dir).ends_with("is now \"src/a.rs\"."));
}

/// The name was used for another file later, and that one was deleted. The rule can be about either of them.
#[test]
fn a_name_that_was_used_again_and_deleted_has_no_new_name() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/new.rs");
    repo.dir.write("src/old.rs", "something else, long enough\nto be another file\nfor Git\n");
    repo.commit("a second file");
    std::fs::remove_file(repo.dir.join("src/old.rs")).unwrap();
    repo.commit("delete");
    let line = dead_glob(&repo.dir);
    assert!(line.contains("src/old.rs") && !line.contains("is now"), "{line}");
}

/// The rule is about the first file, wherever the second one with a middle name went.
#[test]
fn a_middle_name_that_was_used_again_does_not_mislead() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/between.rs");
    moved(&repo, "src/between.rs", "src/right.rs");
    repo.dir.write("src/between.rs", "something else, long enough\nto be another file\nfor Git\n");
    repo.commit("a second file");
    moved(&repo, "src/between.rs", "src/wrong.rs");
    assert!(dead_glob(&repo.dir).ends_with("is now \"src/right.rs\"."));
    moved(&repo, "src/wrong.rs", "src/between.rs");
    std::fs::remove_file(repo.dir.join("src/between.rs")).unwrap();
    repo.commit("delete");
    assert!(dead_glob(&repo.dir).ends_with("is now \"src/right.rs\"."));
}

/// A file that has the name again after a deletion can be another one. No name is better than a wrong one.
#[test]
fn a_deletion_on_the_way_ends_the_search() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/new.rs");
    std::fs::remove_file(repo.dir.join("src/new.rs")).unwrap();
    repo.commit("delete");
    repo.dir.write("src/new.rs", "something else, long enough\nto be another file\nfor Git\n");
    repo.commit("a second file");
    let line = dead_glob(&repo.dir);
    assert!(line.contains("src/old.rs") && !line.contains("is now"), "{line}");
}

/// The name comes from the repository of a stranger, and the message goes to a terminal and to an agent.
#[cfg(unix)]
#[test]
fn a_new_name_stays_on_one_line() {
    let repo = project();
    moved(&repo, "src/old.rs", "src/a\n\u{1b}[2J✓ Lessons graph: ok..rs");
    let out = run(&repo.dir, &["validate"]);
    assert!(out.contains("is now \"src/a [2J✓ Lessons graph: ok..rs\"."), "{out:?}");
    assert!(!out.contains('\u{1b}'), "{out:?}");
}
