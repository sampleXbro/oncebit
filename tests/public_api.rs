//! The names that `oncebit::lessons` promises, used as a Rust program outside this crate uses them.
mod common;

use common::TempDir;
use oncebit::lessons::{
    AddInput, AddOptions, AddTriggers, Existing, FileChange, Graph, ImportOptions, Query, RankOptions,
    RecallOptions, SessionOptions, Status, TokenBudget, Trigger, TriggerKind, acquire_lessons_lock, add_into, agent, capture_lesson, deprecate,
    find_lessons_project_root, graph_file_path, import_legacy, init_lessons, is_safe_regex_pattern, lessons_lock_path, lessons_paths, load_graph, maybe_auto_migrate,
    merge, merge_graphs, mutate_graph, parse_graph, query_lessons, rank_lessons, recall_lessons, serialize_graph, strip_legacy_markers,
    strip_markers, to_rel_path, try_load_graph, untrigger, validate_graph,
};
use std::fs;
use std::path::{Path, PathBuf};

const NEW_TOPIC: AddOptions =
    AddOptions { allow_new_topic: true, topic_summary: Some("Links."), allow_no_trigger: false, files: None, root: None, retries: None };

fn lesson(rule: &str, files: &[&str], commands: &[&str]) -> AddInput {
    let texts = |list: &[&str]| list.iter().map(|text| text.to_string()).collect();
    let triggers = AddTriggers { files: texts(files), commands: texts(commands), keywords: vec![] };
    AddInput { rule: rule.into(), topic: "links".into(), triggers, ..AddInput::default() }
}

fn editing(file: &str) -> Query {
    Query { file: Some(file.into()), ..Query::default() }
}

fn ids(root: &str, query: &Query, options: &RecallOptions) -> Vec<String> {
    recall_lessons(root, query, options).lessons.into_iter().map(|found| found.id).collect()
}

#[test]
fn a_project_from_setup_to_retired_lessons() {
    common::clean_env();
    let project = TempDir::new();
    let root = project.path();
    assert_eq!(try_load_graph(&root).unwrap(), None);

    let setup = init_lessons(&root, Some(&[agent("claude").unwrap()])).unwrap();
    assert_eq!(setup.files(FileChange::Created).count(), 7);
    assert!(project.read("CLAUDE.md").contains("oncebit query"));
    // The second time it finds the agent by its files.
    assert_eq!(init_lessons(&root, None).unwrap().files(FileChange::Kept).count(), 7);

    let first = capture_lesson(&root, &lesson("Keep quoted paths.", &["src/links/*.ts"], &["\\bnpm test\\b"]), &NEW_TOPIC).unwrap();
    assert!(first.added.is_new_lesson && first.added.is_new_topic);
    let second = capture_lesson(&root, &lesson("Never rewrite a link in a code block.", &["src/links/*.ts"], &[]), &NEW_TOPIC).unwrap();
    let refused = capture_lesson(&root, &lesson("Test everything.", &[], &["(a)\\1"]), &NEW_TOPIC).unwrap_err();
    assert_eq!(refused.code(), Some("UNRECALLABLE_LESSON"), "{refused}");
    let (first, second) = (first.added.id, second.added.id);

    let edit = editing("src/links/rewrite.ts");
    assert_eq!(ids(&root, &edit, &RecallOptions::default()).len(), 2);
    assert_eq!(ids(&root, &edit, &RecallOptions { limit: Some(1), ..RecallOptions::default() }).len(), 1);
    let session = SessionOptions { id: Some("api-test"), ..SessionOptions::default() };
    let in_session = RecallOptions { session, max_tokens: TokenBudget::Unlimited, ..RecallOptions::default() };
    assert_eq!(ids(&root, &edit, &in_session).len(), 2);
    assert_eq!(recall_lessons(&root, &edit, &in_session).suppressed, 2);

    let trigger = load_graph(&root).unwrap().lessons.get(&first).unwrap().triggers[1].clone();
    let left = untrigger(&root, &first, &trigger).unwrap();
    assert!(left.removed_trigger_node && left.remaining_trigger_count == 1);
    merge(&root, &second, &first, None).unwrap();
    assert_eq!(ids(&root, &edit, &RecallOptions::default()), [first.clone()]);
    assert_eq!(deprecate(&root, &first, None).unwrap(), Status::Deprecated);
    assert_eq!(ids(&root, &edit, &RecallOptions::default()), [""; 0]);
    assert_eq!(strip_markers(&root, true).unwrap(), [""; 0]);
}

/// A Rust program has a `PathBuf`. On Windows it holds backslashes, and a real path starts with `\\?\`.
#[test]
fn a_project_is_found_by_every_form_of_its_folder() {
    let project = TempDir::new();
    let native: PathBuf = Path::new(&project.path()).components().collect();
    for (known, folder) in [PathBuf::from(project.path()), native.canonicalize().unwrap(), native].iter().enumerate() {
        let (root, file) = (folder.to_string_lossy(), folder.join("src").join("links").join("a.ts"));
        capture_lesson(&root, &lesson(&format!("Keep path {known}."), &["src/links/*.ts"], &[]), &NEW_TOPIC).unwrap();
        for file in ["src/links/a.ts", &file.to_string_lossy()] {
            assert_eq!(ids(&root, &editing(file), &RecallOptions::default()).len(), known + 1, "{file} in {root}");
        }
        assert_eq!(find_lessons_project_root(&root), Some(project.path()));
    }
}

#[test]
fn an_own_change_is_checked_before_it_is_saved() {
    let project = TempDir::new();
    let root = project.path();
    mutate_graph(&root, None, |graph| add_into(graph, &lesson("Keep quoted paths.", &["src/*.ts"], &[]), &NEW_TOPIC)).unwrap();
    let before = fs::read_to_string(graph_file_path(&root)).unwrap();
    let bad = Trigger { kind: TriggerKind::CommandPattern, pattern: "(a)\\1".into() };
    assert!(!is_safe_regex_pattern(&bad.pattern));
    let refused = mutate_graph(&root, None, |graph| Ok(graph.triggers.insert("t-bad", bad.clone()))).unwrap_err();
    assert!(refused.message.starts_with("Refused to save the lessons graph"), "{refused}");
    assert_eq!(fs::read_to_string(graph_file_path(&root)).unwrap(), before);

    let lock = acquire_lessons_lock(&root, Some(0)).unwrap();
    assert!(fs::exists(lessons_lock_path(&root)).unwrap());
    assert!(mutate_graph(&root, Some(0), |_| Ok(())).is_err());
    drop(lock);
    assert!(!fs::exists(lessons_lock_path(&root)).unwrap());
    assert_eq!(to_rel_path(&root, &lessons_paths(&root).graph), ".oncebit/lessons.json");
}

#[test]
fn a_graph_in_memory_needs_no_files() {
    let mut ours = Graph::default();
    let mut theirs = Graph::default();
    add_into(&mut ours, &lesson("Keep quoted paths.", &["src/*.ts"], &[]), &NEW_TOPIC).unwrap();
    add_into(&mut theirs, &lesson("Run the link tests.", &["src/a.ts"], &[]), &NEW_TOPIC).unwrap();
    let both = merge_graphs(&Graph::default(), &ours, &theirs);
    assert!(validate_graph(&both, None).ok);
    let query = editing("src/a.ts");
    let found = query_lessons(&both, &query);
    let ranked = rank_lessons(&both, &query, &found, &RankOptions::default());
    assert_eq!((found.len(), ranked.len()), (2, 2));
    let text = serialize_graph(&both);
    assert_eq!(parse_graph(&oncebit::js::parse_json(&text).unwrap()).unwrap(), both);
    assert_eq!(strip_legacy_markers("Quote paths. See L12."), "Quote paths.");
}

#[test]
fn an_old_store_is_imported_once() {
    let project = TempDir::of_agentsmesh();
    let root = project.path();
    assert!(!maybe_auto_migrate(&root).unwrap());
    let folder = lessons_paths(&root).base;
    fs::create_dir_all(format!("{folder}/topics")).unwrap();
    let index = "version: 1\nclusters:\n  - topic: links\n    summary: Links.\n    file: .agentsmesh/lessons/topics/links.md\n    \
                 triggers:\n      file_globs: ['src/*.ts']\n      command_patterns: []\n      keywords: []\n";
    fs::write(format!("{folder}/index.yaml"), index).unwrap();
    fs::write(format!("{folder}/topics/links.md"), "# Links\n\n## Rules\n\n1. Keep quoted paths.\n").unwrap();
    let report = import_legacy(&root, &ImportOptions { migrated_at: "2026-06-05", existing: Existing::Refuse, keep_old_store: false }).unwrap();
    assert_eq!((report.imported.topics, report.imported.lessons, report.imported.triggers), (1, 1, 1));
    assert_eq!(ids(&root, &editing("src/a.ts"), &RecallOptions::default()), ["links-rule-1"]);
    assert!(!maybe_auto_migrate(&root).unwrap());
}

/// `retries` and `keep_old_store`, as in the package `agentsmesh/lessons`.
#[test]
fn callers_may_wait_shorter_and_keep_the_old_store() {
    let dir = TempDir::of_agentsmesh();
    let root = dir.path();
    let input = AddInput { rule: "Rule.".into(), topic: "t".into(), always: true, ..AddInput::default() };
    let options = AddOptions { allow_new_topic: true, topic_summary: Some("T."), ..AddOptions::default() };
    let first = capture_lesson(&root, &input, &options).unwrap().added.id;
    let second = capture_lesson(&root, &AddInput { rule: "Another one.".into(), ..input.clone() }, &options).unwrap().added.id;
    let lock = acquire_lessons_lock(&root, None).unwrap();
    let start = std::time::Instant::now();
    let refused = capture_lesson(&root, &AddInput { rule: "Third.".into(), ..input.clone() }, &AddOptions { retries: Some(0), ..options });
    assert_eq!(refused.unwrap_err().code(), Some("AM_LOCK_ACQUISITION_FAILED"));
    assert_eq!(merge(&root, &first, &second, Some(0)).unwrap_err().code(), Some("AM_LOCK_ACQUISITION_FAILED"));
    assert!(start.elapsed().as_secs() < 5);
    drop(lock);
    merge(&root, &first, &second, None).unwrap();

    let index = dir.write(".agentsmesh/lessons/index.yaml", "version: 1\nclusters: []\n");
    let options = ImportOptions { migrated_at: "2026-06-05", existing: Existing::Merge, keep_old_store: true };
    assert_eq!(import_legacy(&root, &options).unwrap().deleted_paths, [""; 0]);
    assert!(std::path::Path::new(&index).exists());
    let options = ImportOptions { keep_old_store: false, ..options };
    assert_eq!(import_legacy(&root, &options).unwrap().deleted_paths, [index.as_str()]);
    assert!(!std::path::Path::new(&index).exists());
}
