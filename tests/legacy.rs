//! The import of the old YAML and Markdown store against answers of AgentsMesh.
mod common;

use common::{Report, TempDir, golden, list, symlink, text};
use oncebit::js::{Json, to_json, to_json_pretty};
use oncebit::lessons::capture::add::{AddInput, AddOptions, AddTriggers, add_into};
use oncebit::lessons::graph::mutate::mutate_graph;
use oncebit::lessons::graph::store::{load_graph, save_graph};
use oncebit::lessons::graph::{Graph, lock::acquire_lessons_lock};
use oncebit::lessons::legacy::{Existing, ImportOptions, Imported, auto_migrate::maybe_auto_migrate, import_legacy};
use oncebit::lessons::legacy::{parse::parse_index, rules::parse_rules};
use oncebit::sys::path::{join, relative};
use std::{fs, sync::Barrier, thread, time::Duration};

const BASE: &str = ".agentsmesh/lessons";

#[test]
fn rules_are_the_ones_of_the_host() {
    let mut report = Report::default();
    for case in list(&golden("legacy"), "rules") {
        let [markdown, want] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let got = match parse_rules(text(markdown)) {
            Ok(rules) => Json::Arr(rules.iter().map(|rule| Json::strings([&rule.text].into_iter().chain(&rule.evidence))).collect()),
            Err(line) => Json::from(line),
        };
        report.check(markdown, got, want.clone());
    }
}

/// JSON has no endless numbers, so the golden file names them.
fn with_endless_numbers(value: &Json) -> Json {
    match value {
        Json::Str(name) if name == "<inf>" => Json::Num(f64::INFINITY),
        Json::Str(name) if name == "<-inf>" => Json::Num(f64::NEG_INFINITY),
        Json::Arr(items) => Json::Arr(items.iter().map(with_endless_numbers).collect()),
        Json::Obj(fields) => Json::Obj(fields.iter().map(|(name, item)| (name, with_endless_numbers(item))).collect()),
        other => other.clone(),
    }
}

#[test]
fn an_index_is_refused_with_the_texts_of_the_host() {
    let mut report = Report::default();
    for case in list(&golden("legacy"), "index") {
        let case = case.as_arr().unwrap();
        let got = parse_index(&with_endless_numbers(&case[0])).err().map(|error| error.message);
        report.check(&case[0], got, case.get(1).map(to_json_pretty));
    }
}

/// A project with an old store. The names of the golden file are seen from its lessons folder.
struct Project {
    _sandbox: TempDir,
    root: String,
}

impl Project {
    fn new(store: &Json) -> Self {
        let sandbox = TempDir::new();
        sandbox.write("project/agentsmesh.yaml", "version: 1\n");
        let project = Self { root: sandbox.join("project"), _sandbox: sandbox };
        project.add(store);
        project
    }

    /// `{root}` in a text is the project folder.
    fn add(&self, store: &Json) {
        for (name, content) in store.get("files").and_then(Json::as_obj).unwrap().iter() {
            fs::write(self.place(name), text(content).replace("{root}", &self.root)).unwrap();
        }
        for (name, target) in store.get("links").and_then(Json::as_obj).into_iter().flat_map(|links| links.iter()) {
            symlink(text(target), self.place(name));
        }
    }

    fn at(&self, name: &str) -> String {
        join(&join(&self.root, BASE), name)
    }

    fn place(&self, name: &str) -> String {
        let path = self.at(name);
        fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        path
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.at(name)).ok()
    }

    /// Every name in the project but the settings of AgentsMesh; links are not followed.
    fn names(&self) -> Vec<String> {
        let (mut names, mut folders) = (Vec::new(), vec![self.root.clone()]);
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).unwrap().map(Result::unwrap) {
                let path = join(&folder, &entry.file_name().to_string_lossy());
                names.push(relative(&self.at(""), &path));
                if entry.file_type().unwrap().is_dir() {
                    folders.push(path);
                }
            }
        }
        names.retain(|name| !name.ends_with("agentsmesh.yaml"));
        names.sort();
        names
    }

    /// Whether every file of the store that is still there has its first content.
    fn is_unchanged(&self, store: &Json) -> bool {
        let same = |name: &str, content: &Json| self.read(name).is_none_or(|now| now == text(content).replace("{root}", &self.root));
        store.get("files").and_then(Json::as_obj).unwrap().iter().all(|(name, content)| name == "lessons.json" || same(name, content))
    }
}

fn existing(mode: &str) -> Existing {
    match mode {
        "refuse" => Existing::Refuse,
        "plain" => Existing::RefuseFilled,
        "force" => Existing::Replace,
        "merge" => Existing::Merge,
        other => panic!("{other}"),
    }
}

/// Imports the store and tells the result in the words of the golden file.
fn import(store: &Json, mode: &str) -> Vec<String> {
    let project = Project::new(store);
    let (names, graph) = (project.names(), project.read("lessons.json"));
    let options = ImportOptions { migrated_at: "2026-06-05", existing: existing(mode), keep_old_store: false };
    let mut said = match import_legacy(&project.root, &options) {
        Err(error) => {
            assert_eq!((project.names(), project.read("lessons.json")), (names, graph), "a refused import changed files");
            vec![error.message.replace(&project.root, "{root}")]
        }
        Ok(report) => {
            assert_eq!(report.graph_path, project.at("lessons.json"));
            let Imported { topics, lessons, triggers } = report.imported;
            let deleted = report.deleted_paths.iter().map(|path| relative(&project.at(""), path));
            vec![
                to_json(&Json::Arr([topics, lessons, triggers].map(Json::from).to_vec())),
                to_json(&Json::strings(deleted)), to_json(&Json::strings(project.names())), project.read("lessons.json").unwrap(),
            ]
        }
    };
    if !project.is_unchanged(store) {
        said.push("other files have changed".into());
    }
    said
}

#[test]
fn a_store_is_imported_as_by_the_host() {
    let mut report = Report::default();
    for store in list(&golden("legacy"), "stores") {
        if cfg!(windows) && store.get("links").is_some() {
            continue;
        }
        for result in list(store, "results") {
            let want = match result.get("error") {
                // Windows says that a file inside a file is missing, where Unix refuses the path. Node.js does the same.
                Some(error) if cfg!(windows) && common::field(store, "name") == Some("a file inside") => {
                    vec![text(error).replace("Legacy topic file path is outside .agentsmesh/lessons/:", "Legacy topic file is missing:")]
                }
                Some(error) => vec![text(error).to_string()],
                None => {
                    let [counts, deleted, left, graph] = ["counts", "deleted", "left", "graph"].map(|key| result.get(key).unwrap());
                    vec![to_json(counts), to_json(deleted), to_json(left), to_json_pretty(graph) + "\n"]
                }
            };
            for mode in list(result, "modes").iter().map(text) {
                report.check((mode, store.get("name"), store.get("files")), import(store, mode), want.clone());
            }
        }
    }
}

#[test]
fn a_date_of_the_command_must_exist() {
    let empty = TempDir::of_agentsmesh().path();
    let mut report = Report::default();
    for case in list(&golden("legacy"), "dates") {
        let [date, exit, error] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let got = common::run(&["import", &format!("--migrated-at={}", text(date))], &empty).unwrap();
        report.check(date, (Json::Num(got.exit.into()), got.error.as_deref()), (exit.clone(), error.as_str()));
    }
}

/// A store of the golden file.
fn named(name: &str) -> Json {
    let golden = golden("legacy");
    list(&golden, "stores").iter().find(|store| common::field(store, "name") == Some(name)).unwrap().clone()
}

#[test]
fn the_first_use_imports_a_store_and_only_then() {
    let project = Project::new(&named("the example"));
    assert_eq!(maybe_auto_migrate(&project.root), Ok(true));
    let graph = load_graph(&project.root).unwrap();
    assert_eq!((graph.topics.len(), graph.lessons.len(), graph.triggers.len()), (2, 5, 7));
    assert_eq!(project.names(), ["", "..", "journal.md", "lessons.json"]);
    // A store beside a graph waits for an import by hand.
    project.add(&named("the example"));
    assert_eq!(maybe_auto_migrate(&project.root), Ok(false));
    assert!(project.read("index.yaml").is_some());
    assert_eq!(load_graph(&project.root), Ok(graph));

    let empty = TempDir::new();
    assert_eq!(maybe_auto_migrate(&empty.path()), Ok(false));
    assert_eq!(fs::read_dir(empty.path()).unwrap().count(), 0);
}

#[test]
fn a_first_capture_keeps_the_old_lessons() {
    let project = Project::new(&named("the example"));
    let input = AddInput {
        rule: "A brand new rule.".into(),
        topic: "alpha-rules".into(),
        triggers: AddTriggers { files: vec!["src/new/**/*.ts".into()], ..AddTriggers::default() },
        ..AddInput::default()
    };
    let added = mutate_graph(&project.root, None, |graph| add_into(graph, &input, &AddOptions::default())).unwrap();
    let graph = load_graph(&project.root).unwrap();
    assert_eq!(graph.lessons.len(), 6);
    assert_eq!(graph.lessons.get(&added.id).unwrap().rule, input.rule);
    assert_eq!(graph.topics.keys().collect::<Vec<_>>(), ["alpha-rules", "beta-rules"]);
}

#[test]
fn adding_a_store_again_brings_nothing_new() {
    let store = named("the example");
    let project = Project::new(&store);
    let options = ImportOptions { migrated_at: "2026-06-06", existing: Existing::Merge, keep_old_store: false };
    import_legacy(&project.root, &options).unwrap();
    let graph = project.read("lessons.json");
    project.add(&store);
    let again = import_legacy(&project.root, &options).unwrap();
    assert_eq!(again.imported, Imported { topics: 2, lessons: 0, triggers: 0 });
    assert_eq!(project.read("lessons.json"), graph);
}

#[test]
fn a_graph_made_while_waiting_for_the_lock_stays() {
    let project = Project::new(&named("the example"));
    let lock = acquire_lessons_lock(&project.root, None).unwrap();
    thread::scope(|scope| {
        let waiting = scope.spawn(|| maybe_auto_migrate(&project.root));
        thread::sleep(Duration::from_millis(100));
        save_graph(&project.root, &Graph::default()).unwrap();
        drop(lock);
        assert_eq!(waiting.join().unwrap(), Ok(false));
    });
    assert_eq!(load_graph(&project.root), Ok(Graph::default()));
    assert!(project.read("index.yaml").is_some());
}

/// An index without topics gives an empty graph, which looks like no graph at all.
#[test]
fn one_of_many_first_users_imports() {
    for (name, lessons) in [("the example", 5), ("an index without topics", 0)] {
        let project = Project::new(&named(name));
        let start = Barrier::new(4);
        let done: Vec<bool> = thread::scope(|scope| {
            let users: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| {
                    start.wait();
                    maybe_auto_migrate(&project.root).unwrap()
                }))
                .collect();
            users.into_iter().map(|user| user.join().unwrap()).collect()
        });
        assert_eq!(done.iter().filter(|imported| **imported).count(), 1, "{name}");
        assert_eq!(load_graph(&project.root).unwrap().lessons.len(), lessons, "{name}");
        assert!(project.read("index.yaml").is_none(), "{name}");
    }
}
