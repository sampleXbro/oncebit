//! Saving a graph and the write barrier: what every writer of lessons goes through.
use oncebit::lessons::error::{ErrorKind, LessonsError, Result};
use oncebit::lessons::graph::lock::lessons_lock_path;
use oncebit::lessons::graph::mutate::mutate_graph;
use oncebit::lessons::graph::store::{load_graph, save_graph, try_load_graph};
use oncebit::lessons::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, serialize_graph};
use std::fs;

mod common;
use common::{TempDir, is_root};

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";

fn topic(graph: &mut Graph, id: &str) {
    graph.topics.insert(id, Topic { summary: format!("{id}.") });
}

fn lesson(graph: &mut Graph, trigger: &str, kind: TriggerKind, pattern: &str) {
    topic(graph, "t");
    graph.triggers.insert(trigger, Trigger { kind, pattern: pattern.into() });
    graph.lessons.insert("a-1", Lesson {
        rule: "A rule.".into(),
        rationale: None,
        topics: vec!["t".into()],
        triggers: vec![trigger.into()],
        evidence: Vec::new(),
        status: Status::Active,
        superseded_by: None,
        created_at: "2026-06-05".into(),
        always: false,
    });
}

/// A project whose graph has one lesson with this command pattern.
fn project(pattern: &str) -> TempDir {
    let dir = TempDir::new();
    let mut graph = Graph::default();
    lesson(&mut graph, "x", TriggerKind::CommandPattern, pattern);
    save_graph(&dir.path(), &graph).unwrap();
    dir
}

fn names(dir: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn add_topic(root: &str, id: &str) -> Result<()> {
    mutate_graph(root, None, |graph| {
        topic(graph, id);
        Ok(())
    })
}

#[test]
fn saves_the_sorted_text_and_leaves_no_other_file() {
    let dir = project(r"\bgit push\b");
    let graph = load_graph(&dir.path()).unwrap();
    assert_eq!(dir.read(GRAPH), serialize_graph(&graph));
    save_graph(&dir.path(), &graph).unwrap();
    assert_eq!(names(&dir.join(".agentsmesh/lessons")), ["lessons.json"]);
}

#[test]
fn a_change_is_stored_in_the_current_version() {
    let dir = project("npm test");
    let old = dir.read(GRAPH).replace("\"version\": 2", "\"version\": 1");
    dir.write(GRAPH, &old);
    let got = mutate_graph(&dir.path(), None, |graph| {
        topic(graph, "t2");
        Ok("done")
    });
    assert_eq!(got, Ok("done"));
    let graph = load_graph(&dir.path()).unwrap();
    assert_eq!((graph.version, graph.topics.len()), (2, 2));
    assert_eq!(names(&dir.join(".agentsmesh/lessons")), ["lessons.json"], "the lock is given back");
}

#[test]
fn the_first_change_makes_the_graph() {
    let dir = TempDir::new();
    assert_eq!(try_load_graph(&dir.path()), Ok(None));
    add_topic(&dir.path(), "t").unwrap();
    assert!(load_graph(&dir.path()).unwrap().topics.contains_key("t"));
}

#[test]
fn only_new_errors_stop_a_change() {
    let dir = project("(");
    add_topic(&dir.path(), "t2").unwrap();
    let before = dir.read(GRAPH);
    let refused = mutate_graph(&dir.path(), None, |graph| {
        lesson(graph, "worse", TriggerKind::CommandPattern, r"(a)\1");
        Ok(())
    });
    let error = refused.unwrap_err();
    let ErrorKind::WriteRefused(findings) = &error.kind else { panic!("{error:?}") };
    assert_eq!(findings.iter().map(|f| f.code).collect::<Vec<_>>(), ["UNSAFE_TRIGGER_PATTERN"]);
    assert!(error.message.starts_with("Refused to save the lessons graph: this change would add UNSAFE_TRIGGER_PATTERN: "));
    assert!(error.message.ends_with(". Nothing was written.") && !error.message.contains(".."), "{error}");
    assert_eq!(dir.read(GRAPH), before);
}

#[test]
fn a_failed_change_writes_nothing_and_gives_the_lock_back() {
    let dir = project("npm test");
    let before = dir.read(GRAPH);
    let failed = mutate_graph(&dir.path(), None, |graph| -> Result<()> {
        topic(graph, "lost");
        Err(LessonsError::unknown_lesson("nope"))
    });
    assert_eq!(failed.unwrap_err().code(), Some("UNKNOWN_LESSON"));
    assert_eq!(dir.read(GRAPH), before);
    add_topic(&dir.path(), "next").unwrap();
}

#[test]
fn a_writer_that_lost_the_lock_saves_nothing() {
    let dir = project("npm test");
    let lock = lessons_lock_path(&dir.path());
    let got = mutate_graph(&dir.path(), None, |graph| {
        fs::remove_dir_all(&lock).unwrap();
        fs::create_dir_all(format!("{lock}/owner-second")).unwrap();
        fs::write(format!("{lock}/holder.json"), format!("{{\"pid\":{},\"started\":1,\"token\":\"second\"}}", std::process::id())).unwrap();
        let mut second = Graph::default();
        topic(&mut second, "second");
        save_graph(&dir.path(), &second)?;
        topic(graph, "stalled");
        Ok(())
    });
    assert_eq!(got.unwrap_err().message,
        "lost the lessons lock while writing (the process was paused longer than the 60 s stale window?); \
         nothing was saved — retry the command");
    let topics: Vec<String> = load_graph(&dir.path()).unwrap().topics.iter().map(|(id, _)| id.to_string()).collect();
    assert_eq!(topics, ["second"]);
    assert!(fs::metadata(format!("{lock}/owner-second")).is_ok(), "the other writer gives its lock back itself");
}

#[test]
fn writers_wait_for_each_other() {
    let dir = project("npm test");
    let root = dir.path();
    std::thread::scope(|scope| {
        for writer in 0..5 {
            let root = &root;
            scope.spawn(move || (0..4).for_each(|n| add_topic(root, &format!("w{writer}-{n}")).unwrap()));
        }
    });
    assert_eq!(load_graph(&root).unwrap().topics.len(), 21);
}

/// Saving `\ud83d` alone would store another character, so such a graph is never written.
#[test]
fn a_graph_with_broken_unicode_is_not_changed() {
    let dir = project("npm test");
    let text = dir.read(GRAPH).replace("A rule.", "A \\ud83d rule.");
    dir.write(GRAPH, &text);
    assert!(load_graph(&dir.path()).is_ok(), "reading still works");
    let error = add_topic(&dir.path(), "t2").unwrap_err();
    assert_eq!(error.message,
        ".agentsmesh/lessons/lessons.json holds half of a Unicode pair (such as \\ud83d), which oncebit cannot keep, \
         so nothing was saved. Correct that text first.");
    assert_eq!(dir.read(GRAPH), text);
}

#[cfg(unix)]
#[test]
fn the_file_mode_is_kept_and_a_read_only_graph_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    if is_root() {
        return;
    }
    let dir = project("npm test");
    let path = dir.join(GRAPH);
    let set = |mode| fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    let mode = || fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    set(0o600);
    add_topic(&dir.path(), "t2").unwrap();
    assert_eq!(mode(), 0o600);
    set(0o444);
    let before = dir.read(GRAPH);
    assert_eq!(add_topic(&dir.path(), "t3").unwrap_err().message,
        ".agentsmesh/lessons/lessons.json is read-only, so nothing was saved. Make it writable \
         (chmod u+w .agentsmesh/lessons/lessons.json) to change lessons.");
    assert_eq!((mode(), dir.read(GRAPH)), (0o444, before));
    assert_eq!(names(&dir.join(".agentsmesh/lessons")), ["lessons.json"]);
}
