//! Git stores links, so a cloned project can hold one in every place that Oncebit writes to. Every test makes one, and
//! Windows lets only some users do that.
#![cfg(unix)]
mod common;

use common::TempDir;
use oncebit::lessons::graph::{lock::acquire_lessons_lock, store::{load_graph, save_graph}};
use oncebit::lessons::init::init_lessons;
use oncebit::sys::fs;
use std::os::unix::fs::symlink;
use std::process::{Command, Stdio};

const LESSONS: &str = "proj/.agentsmesh/lessons";

/// A project with one lesson and, next to it, a folder that nothing may touch.
fn project() -> TempDir {
    let dir = TempDir::new();
    dir.write("outside/file", "mine\n");
    dir.write("proj/agentsmesh.yaml", "version: 1\n");
    dir.write("proj/keep", "");
    // The checkout ends here, also when the temporary folder lies in another one.
    dir.write("proj/.git/keep", "");
    let added = run(&dir, &["add", "Rule.", "--topic", "t", "--topic-summary", "T.", "--keyword", "word"]);
    assert_eq!(added.0, Some(0), "{}", added.1);
    dir
}

/// The exit code and all output.
fn run(dir: &TempDir, args: &[&str]) -> (Option<i32>, String) {
    run_at_home(dir, "/nonexistent", args)
}

fn run_at_home(dir: &TempDir, home: &str, args: &[&str]) -> (Option<i32>, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_oncebit"))
        .args(args)
        .current_dir(dir.join("proj"))
        .envs([("ONCEBIT_TELEMETRY", "1".to_string()), ("TMPDIR", dir.join("proj")), ("HOME", home.to_string())])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (done.status.code(), String::from_utf8_lossy(&[done.stdout, done.stderr].concat()).into_owned())
}

/// Puts a link in place of `at`, which is the name of a file in the project.
fn link(dir: &TempDir, target: &str, at: &str) {
    let path = dir.join(&format!("proj/{at}"));
    fs::remove_all(&path).unwrap();
    fs::make_parent(&path).unwrap();
    symlink(dir.join(target), path).unwrap();
}

fn nothing_outside_changed(dir: &TempDir, what: &str) {
    assert_eq!(fs::list_dir(&dir.join("outside")).unwrap(), ["file"], "{what}");
    assert_eq!(dir.read("outside/file"), "mine\n", "{what}");
}

#[test]
fn a_log_that_is_a_link_is_not_written() {
    let dir = project();
    for target in ["outside/file", "outside/new", "proj/keep"] {
        for log in ["recall-log.jsonl", "capture-log.jsonl"] {
            link(&dir, target, &format!(".agentsmesh/lessons/{log}"));
        }
        assert!(run(&dir, &["query", "--keyword", "word"]).1.contains("Rule."));
        assert_eq!(run(&dir, &["add", "Rule.", "--topic", "t", "--keyword", target]).0, Some(0));
        nothing_outside_changed(&dir, target);
        assert_eq!(dir.read("proj/keep"), "");
    }
    fs::remove_all(&dir.join(&format!("{LESSONS}/recall-log.jsonl"))).unwrap();
    run(&dir, &["query", "--keyword", "word"]);
    assert_eq!(dir.read(&format!("{LESSONS}/recall-log.jsonl")).lines().count(), 1);
}

#[test]
fn setup_writes_nothing_through_a_link_out_of_the_project() {
    let places = [
        ".agentsmesh/lessons/config.json",
        ".agentsmesh/hooks.yaml",
        ".agentsmesh/rules/_root.md",
        ".agentsmesh/skills/lessons/SKILL.md",
        ".agentsmesh/skills/lessons",
        ".agentsmesh/skills",
        ".agentsmesh/rules",
    ];
    for place in places {
        for target in ["outside/file", "outside/new", "outside"] {
            let dir = project();
            link(&dir, target, place);
            let (code, said) = run(&dir, &["init", "--json"]);
            nothing_outside_changed(&dir, &format!("{place} -> {target}"));
            // What is there already stays, so nothing would be written.
            let stays = place.ends_with("config.json") && target != "outside/new" || place.ends_with("hooks.yaml") && target == "outside/file";
            assert_eq!(code, Some(if stays { 0 } else { 1 }), "{place} -> {target}: {said}");
            let is_file = place.contains("json") || place.contains("yaml") || place.ends_with("md");
            // Nothing can be made below a file, and a folder cannot be read. No link is to blame there.
            let other_cause = if is_file { target == "outside" } else { target == "outside/file" };
            if !stays {
                assert!(said.contains(if other_cause && is_file { "EISDIR" } else { place }), "{said}");
                assert_eq!(said.contains("out of the checkout"), !other_cause, "{said}");
            }
        }
    }
}

/// `init` runs again after every update, and a shared file that is up to date is no reason to stop.
#[test]
fn setup_does_not_mind_a_link_when_there_is_nothing_to_write() {
    let dir = project();
    assert_eq!(run(&dir, &["init"]).0, Some(0));
    let files = ["lessons/config.json", "hooks.yaml", "rules/_root.md", "skills/lessons/SKILL.md"].map(|file| format!(".agentsmesh/{file}"));
    let files = files.into_iter().chain([".gitignore", ".gitattributes"].map(String::from));
    let shared: Vec<String> = files.enumerate().map(|(i, file)| {
        let text = dir.read(&format!("proj/{file}"));
        dir.write(&format!("shared/{i}"), &text);
        link(&dir, &format!("shared/{i}"), &file);
        text
    }).collect();
    let (code, said) = run(&dir, &["init"]);
    assert_eq!(code, Some(0), "{said}");
    for (i, text) in shared.iter().enumerate() {
        assert_eq!(dir.read(&format!("shared/{i}")), *text);
    }
}

/// In a repository with several projects they may share their rules.
#[test]
fn setup_may_write_to_another_folder_of_the_same_checkout() {
    let dir = project();
    fs::remove_all(&dir.join("proj/.git")).unwrap();
    dir.write(".git/config", "[core]\n");
    dir.write("other/.git", "gitdir: elsewhere\n");
    dir.write("shared/_root.md", "# Shared\n");
    link(&dir, "shared", ".agentsmesh/rules");
    let home = run_at_home(&dir, &dir.path(), &["init"]);
    assert!(home.0 == Some(1) && home.1.contains("out of the checkout"), "a home folder is no checkout: {}", home.1);
    assert_eq!(dir.read("shared/_root.md"), "# Shared\n");
    let (code, said) = run(&dir, &["init"]);
    assert_eq!(code, Some(0), "{said}");
    assert!(dir.read("shared/_root.md").contains("# Shared") && dir.read("shared/_root.md").contains("oncebit query"));
    // The files of Git may name programs to start, so no project file may lead there.
    for (target, text) in [(".git/config", "[core]\n"), ("other/.git", "gitdir: elsewhere\n")] {
        link(&dir, target, ".agentsmesh/rules/_root.md");
        let (code, said) = run(&dir, &["init"]);
        assert!(code == Some(1) && said.contains("_root.md out of the checkout"), "{said}");
        assert_eq!(dir.read(target), text);
    }
}

/// The project may be opened through a link, and then the folders above the link are not the ones above the project.
#[test]
fn the_checkout_is_the_one_of_the_real_folder() {
    let dir = project();
    dir.write("elsewhere/.git/keep", "");
    symlink(dir.join("proj"), dir.join("elsewhere/link")).unwrap();
    fs::remove_all(&dir.join("proj/.git")).unwrap();
    init_lessons(&dir.join("elsewhere/link"), None).unwrap();
    assert!(dir.read("proj/.agentsmesh/rules/_root.md").contains("oncebit query"));
    link(&dir, "elsewhere/new", ".agentsmesh/rules/_root.md");
    dir.write("elsewhere/new", "mine\n");
    assert!(init_lessons(&dir.join("elsewhere/link"), None).unwrap_err().message.contains("out of the checkout"));
    assert_eq!(dir.read("elsewhere/new"), "mine\n");
}

/// It may never end, and a terminal waits for the user.
#[test]
fn a_device_behind_a_link_is_not_read() {
    let dir = project();
    link(&dir, "", ".agentsmesh/rules/_root.md");
    for place in [".agentsmesh/rules/_root.md", ".agentsmesh/lessons/lessons.json"] {
        let path = dir.join(&format!("proj/{place}"));
        fs::remove_all(&path).unwrap();
        symlink("/dev/zero", path).unwrap();
    }
    for (args, code) in [(&["query", "--keyword", "word"][..], 0), (&["init"], 1), (&["validate"], 1)] {
        let (ended, said) = run(&dir, args);
        assert!(ended == Some(code) && said.contains("not a regular file"), "{args:?}: {said}");
    }
}

/// Saving puts a new file in place of the link, with the text from behind it.
#[test]
fn no_text_from_outside_gets_into_the_ignore_file() {
    for name in [".gitignore", ".gitattributes"] {
        let dir = project();
        fs::remove_all(&dir.join("proj/.gitignore")).unwrap();
        link(&dir, "outside/file", name);
        let (code, said) = run(&dir, &["add", "Other.", "--topic", "t", "--keyword", "other"]);
        assert_eq!(code, Some(0), "{said}");
        let (code, said) = run(&dir, &["init"]);
        assert!(code == Some(1) && said.contains(name) && said.contains("out of the checkout"), "{said}");
        assert!(fs::is_link(&dir.join(&format!("proj/{name}"))));
        nothing_outside_changed(&dir, name);
    }
}

/// A message about its first mistake would show a part of the file.
#[test]
fn an_index_of_the_old_store_outside_the_lessons_folder_is_not_read() {
    for merge in [false, true] {
        for (target, at) in [("outside/index.yaml", "index.yaml"), ("outside", "")] {
            let dir = TempDir::new();
            dir.write("outside/index.yaml", "password: [secret\n");
            dir.write("proj/keep", "");
            link(&dir, target, format!(".agentsmesh/lessons/{at}").trim_end_matches('/'));
            let (code, said) = run(&dir, if merge { &["import", "--merge"] } else { &["import"] });
            assert_eq!(code, Some(1), "{said}");
            assert!(said.contains("lessons") && said.contains("outside") && !said.contains("secret"), "{said}");
            assert_eq!(fs::list_dir(&dir.join("outside")).unwrap(), ["index.yaml"]);
        }
    }
}

/// With rules in `.oncebit/`, the old store still lies in `.agentsmesh/lessons/`, so that folder counts.
#[test]
fn an_old_store_outside_the_project_is_not_read_beside_our_own_folder() {
    for args in [&["import"][..], &["import", "--merge"], &["topics"]] {
        let dir = TempDir::new();
        dir.write("outside/index.yaml", "password: [secret\n");
        dir.write("proj/.oncebit/config.json", "{}\n");
        link(&dir, "outside", ".agentsmesh/lessons");
        let (code, said) = run(&dir, args);
        assert_eq!(code, Some(1), "{said}");
        assert!(said.contains("outside .agentsmesh/lessons/") && !said.contains("secret"), "{said}");
        assert_eq!(fs::list_dir(&dir.join("outside")).unwrap(), ["index.yaml"]);
        assert_eq!(fs::list_dir(&dir.join("proj/.oncebit")).unwrap(), ["config.json"]);
    }
}

#[test]
fn setup_may_write_through_a_link_that_stays_inside() {
    let dir = project();
    dir.write("proj/shared/_root.md", "# Mine\n");
    link(&dir, "proj/shared", ".agentsmesh/rules");
    let (code, said) = run(&dir, &["init"]);
    assert_eq!(code, Some(0), "{said}");
    assert!(dir.read("proj/shared/_root.md").contains("# Mine"));
}

/// The name of the file beside the graph is no secret: it holds the number of the process.
#[test]
fn a_link_with_the_name_of_a_new_file_is_not_followed() {
    let dir = project();
    let path = dir.join("proj/some.txt");
    symlink(dir.join("outside/file"), fs::temp_name(&path)).unwrap();
    fs::replace_text(&path, "new").unwrap();
    assert_eq!(dir.read("proj/some.txt"), "new");
    nothing_outside_changed(&dir, "temp name");
    assert!(!fs::is_link(&path) && !fs::is_link(&fs::temp_name(&path)));
    let (root, graph) = (dir.join("proj"), dir.join(&format!("{LESSONS}/lessons.json")));
    let lessons = load_graph(&root).unwrap();
    symlink(dir.join("outside/file"), fs::temp_name(&graph)).unwrap();
    save_graph(&root, &lessons).unwrap();
    assert!(load_graph(&root).unwrap() == lessons && !fs::is_link(&graph));
    nothing_outside_changed(&dir, "temp name of the graph");
}

#[test]
fn a_lock_that_is_a_link_changes_nothing_outside() {
    for target in ["outside", "outside/new", "outside/file"] {
        let dir = project();
        link(&dir, target, ".agentsmesh/lessons/.lessons.lock");
        let taken = acquire_lessons_lock(&dir.join("proj"), Some(0));
        drop(taken);
        nothing_outside_changed(&dir, target);
    }
}

/// Without AgentsMesh a setup writes into the files of the agents. The other agent is connected anyway.
#[test]
fn no_agent_is_connected_through_a_link_out_of_the_project() {
    let places = [".claude", ".claude/settings.json", ".claude/skills", ".claude/skills/oncebit/SKILL.md", "CLAUDE.md"];
    for place in places {
        for target in ["outside/file", "outside/new", "outside"] {
            let dir = project();
            fs::remove_all(&dir.join("proj/agentsmesh.yaml")).unwrap();
            link(&dir, target, place);
            let (code, said) = run(&dir, &["init", "--agent", "claude", "--agent", "codex"]);
            nothing_outside_changed(&dir, &format!("{place} -> {target}"));
            // A `CLAUDE.md` that leads nowhere counts as none, and then Claude Code reads the shared file.
            let is_none = place == "CLAUDE.md" && target == "outside/new";
            assert!(code == Some(0) && (is_none || said.contains("Left ") && said.contains(place)), "{place} -> {target}: {said}");
            assert!(dir.read("proj/.codex/hooks.json").contains("oncebit hook"));
        }
    }
}
