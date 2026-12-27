//! How `oncebit index add` writes the store: other writers, a crashed one, rights and folders.
mod common;

use common::{TempDir, dead_pid, mode, set_mode};
use oncebit::sys::env::{host_name, now_ms};
use oncebit::sys::{fs, lock::state::Holder};
use std::process::{Child, Command, Stdio};

fn start(dir: &TempDir, id: &str, store: &str) -> Child {
    Command::new(env!("CARGO_BIN_EXE_oncebit"))
        .args(["index", "add", "--db", store, "--id", id, "--rule", "Keep", "--evidence", "tests", "--file", "src/a.rs"])
        .current_dir(dir.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// The exit code and stderr.
fn end(child: Child) -> (Option<i32>, String) {
    let out = child.wait_with_output().unwrap();
    (out.status.code(), String::from_utf8(out.stderr).unwrap())
}

fn teach(dir: &TempDir, id: &str) -> (Option<i32>, String) {
    end(start(dir, id, "lessons.oncebit"))
}

fn lessons(dir: &TempDir) -> usize {
    oncebit::Index::parse(&dir.read("lessons.oncebit")).unwrap().len()
}

const DONE: (Option<i32>, String) = (Some(0), String::new());

#[test]
fn writers_at_the_same_time_wait_for_each_other() {
    let dir = TempDir::new();
    let all: Vec<Child> = (0..8).map(|n| start(&dir, &format!("rule-{n}"), "lessons.oncebit")).collect();
    for child in all {
        assert_eq!(end(child), DONE);
    }
    assert_eq!(lessons(&dir), 8);
    assert_eq!(fs::list_dir(&dir.path()).unwrap(), ["lessons.oncebit"]);
}

#[test]
fn what_a_crashed_writer_left_is_taken_over() {
    let dir = TempDir::new();
    let holder = Holder {
        pid: f64::from(dead_pid()),
        started: now_ms() as f64,
        hostname: Some(host_name().into()),
        token: Some("t".into()),
        // Without it WSL takes the holder for a process of Windows.
        proc_start: (!cfg!(windows)).then(|| "0".into()),
    };
    dir.write("lessons.oncebit.lock/holder.json", &holder.to_json());
    std::fs::create_dir(dir.join("lessons.oncebit.lock/owner-t")).unwrap();
    dir.write("lessons.oncebit.tmp", "oncebit-v1\nhalf of a");
    assert_eq!(teach(&dir, "a"), DONE);
    assert_eq!(lessons(&dir), 1);
    assert_eq!(fs::list_dir(&dir.path()).unwrap(), ["lessons.oncebit"]);
}

#[test]
fn a_read_only_store_is_refused_and_leaves_no_lock() {
    let dir = TempDir::new();
    assert_eq!(teach(&dir, "a"), DONE);
    let before = dir.read("lessons.oncebit");
    let store = dir.join("lessons.oncebit");
    let old = std::fs::metadata(&store).unwrap().permissions();
    let mut closed = old.clone();
    closed.set_readonly(true);
    std::fs::set_permissions(&store, closed).unwrap();
    if !fs::is_writable(&store) {
        let (code, error) = teach(&dir, "b");
        assert_eq!(code, Some(2), "{error}");
        assert!(error.contains("lessons.oncebit is read-only, so nothing was saved"), "{error}");
    }
    std::fs::set_permissions(&store, old).unwrap();
    assert_eq!(dir.read("lessons.oncebit"), before);
    assert_eq!(fs::list_dir(&dir.path()).unwrap(), ["lessons.oncebit"]);
    assert_eq!(teach(&dir, "b"), DONE);
}

#[test]
fn a_store_without_its_folder_or_with_a_wrong_name_makes_nothing() {
    let dir = TempDir::new();
    for (store, reason) in [
        ("missing/lessons.oncebit", "its folder does not exist"),
        ("lessons.json", "the name of a store must end in .oncebit"),
        (".", "the name of a store must end in .oncebit"),
    ] {
        let (code, error) = end(start(&dir, "a", store));
        assert!(code == Some(2) && error.contains(reason), "{store}: {error}");
    }
    assert!(fs::list_dir(&dir.path()).unwrap().is_empty());
    dir.write("folder.oncebit/keep", "");
    let (code, error) = end(start(&dir, "a", "folder.oncebit"));
    assert!(code == Some(2) && error.contains("refusing to replace non-regular file"), "{error}");
    assert_eq!(fs::list_dir(&dir.path()).unwrap(), ["folder.oncebit"]);
}

#[test]
fn a_lock_file_of_an_older_version_is_left_to_the_user() {
    let dir = TempDir::new();
    dir.write("lessons.oncebit.lock", "existing");
    let (code, error) = teach(&dir, "a");
    assert!(code == Some(2) && error.contains("cannot acquire") && error.contains("lessons.oncebit.lock is a file"), "{error}");
    assert!(!error.contains("agentsmesh"), "{error}");
    assert_eq!(dir.read("lessons.oncebit.lock"), "existing");
}

#[test]
fn a_new_store_has_the_mode_of_every_new_file_and_an_old_one_keeps_its_own() {
    if cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    let (usual, store) = (dir.write("usual", ""), dir.join("lessons.oncebit"));
    assert_eq!(teach(&dir, "a"), DONE);
    assert_eq!(mode(&store), mode(&usual));
    set_mode(&store, 0o640);
    assert_eq!(teach(&dir, "b"), DONE);
    assert_eq!(mode(&store), 0o640);
}
