//! Merges of the graph with real Git repositories, and their texts and states against recorded answers.
mod common;
mod repo;

use common::{Report, TempDir, golden, list, text};
use oncebit::lessons::git::operation::{GitOperation, git_operation};
use oncebit::lessons::union::textual::{whole_file_conflict, write_textual_merge};
use repo::Repo;

fn operation(repo: &Repo) -> &'static str {
    git_operation(&repo.root()).unwrap().name()
}

#[test]
fn unfinished_operations_have_the_same_names() {
    let golden = golden("merge");
    let repo = Repo::new();
    let mut report = Report::default();
    for case in list(&golden, "operations") {
        let [marks, want] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let marks: Vec<&str> = marks.as_arr().unwrap().iter().map(text).collect();
        marks.iter().for_each(|mark| drop(repo.dir.write(&format!(".git/{mark}"), "")));
        report.check(&marks, operation(&repo), text(want));
        marks.iter().for_each(|mark| std::fs::remove_file(repo.dir.join(&format!(".git/{mark}"))).unwrap());
    }
}

/// Two branches that change one line in different ways; `main` is checked out.
fn clash() -> Repo {
    let repo = Repo::new();
    for (branch, content) in [("main", "base\n"), ("feature", "theirs\n"), ("main", "ours\n")] {
        if branch == "feature" {
            repo.git(&["checkout", "-q", "-b", branch]);
        } else if content == "ours\n" {
            repo.git(&["checkout", "-q", branch]);
        }
        repo.dir.write("file", content);
        repo.commit(content);
    }
    repo
}

#[test]
fn a_stopped_operation_is_named_until_it_ends() {
    assert_eq!(git_operation(&TempDir::new().path()), None);
    let repo = clash();
    for (start, name, abort) in [
        (&["merge", "feature"][..], "merge", "merge"),
        (&["rebase", "feature"], "rebase", "rebase"),
        (&["rebase", "--apply", "feature"], "rebase", "rebase"),
        (&["cherry-pick", "feature"], "cherry-pick", "cherry-pick"),
        (&["revert", "--no-edit", "HEAD~"], "revert", "revert"),
    ] {
        if name == "revert" {
            repo.dir.write("file", "more\n");
            repo.commit("more");
        }
        assert!(!repo.try_git(start).ok(), "{start:?} stops");
        assert_eq!(operation(&repo), name, "{start:?}");
        repo.git(&[abort, "--abort"]);
        assert_eq!(operation(&repo), "none", "{start:?}");
    }
}

#[test]
fn a_worktree_and_a_sub_folder_have_their_own_state() {
    let repo = clash();
    repo.dir.write("packages/app/x", "");
    repo.commit("app");
    let tree = TempDir::new();
    repo.git(&["worktree", "add", "-q", &tree.join("tree"), "feature"]);
    assert!(!repo.try_git(&["merge", "feature"]).ok());
    assert_eq!(git_operation(&repo.dir.join("packages/app")), Some(GitOperation::Merge));
    assert_eq!(git_operation(&tree.join("tree")), Some(GitOperation::Idle));
}

#[test]
fn whole_files_become_one_conflict() {
    let golden = golden("merge");
    let mut report = Report::default();
    for case in list(&golden, "conflicts") {
        let [base, ours, theirs, want] = case.as_arr().unwrap() else { panic!("{case:?}") };
        report.check((base, ours, theirs), whole_file_conflict(text(base), text(ours), text(theirs)).as_str(), text(want));
    }
}

/// What our file holds after a line merge of these three.
fn line_merge(base: Option<&str>, ours: &str, theirs: &str) -> String {
    let dir = TempDir::new();
    if let Some(base) = base {
        dir.write("base", base);
    }
    dir.write("ours", ours);
    dir.write("theirs", theirs);
    write_textual_merge(&dir.join("base"), &dir.join("ours"), &dir.join("theirs")).unwrap();
    dir.read("ours")
}

#[test]
fn a_line_merge_keeps_both_sides_and_their_ancestor() {
    let merged = line_merge(Some("1\n2\n3\n4\n5\n"), "0\n1\n2\n3\n4\nfive\n", "1\n2\n3\n4\nFIVE\n");
    assert_eq!(merged, "0\n1\n2\n3\n4\n<<<<<<< this branch\nfive\n||||||| common ancestor\n5\n=======\nFIVE\n>>>>>>> incoming branch\n");
    assert_eq!(line_merge(Some("1\n2\n3\n4\n5\n"), "one\n2\n3\n4\n5\n", "1\n2\n3\n4\nfive\n"), "one\n2\n3\n4\nfive\n", "nothing clashes");
}

#[test]
fn a_file_that_git_cannot_merge_becomes_one_conflict() {
    // Git refuses a file that is not text, and one that is not there.
    assert_eq!(line_merge(Some("old"), "a\0", "b\n"), whole_file_conflict("old", "a\0", "b\n"));
    assert_eq!(line_merge(None, "mine", "yours\n"), whole_file_conflict("", "mine", "yours\n"));
}
