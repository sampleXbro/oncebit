//! Setting the merge driver up, and the search for programs that Git can start. Both read PATH, so
//! these tests run one at a time.
mod common;
mod repo;

use common::{Report, TempDir, field, golden, list, symlink, text};
use oncebit::js::{Json, parse_json, to_json};
use oncebit::lessons::graph::place;
use oncebit::lessons::union::driver::{DriverSetup, DriverStatus, ensure_merge_driver};
use oncebit::sys::launcher::{command_launcher_exists, command_program, local_bin_exists};
use repo::{ATTRIBUTE, GRAPH, Repo};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

const DRIVER: &str = "merge.agentsmesh-lessons.driver";
const NAME: &str = "merge.agentsmesh-lessons.name";
const OURS: &str = "if command -v oncebit >/dev/null 2>&1; then oncebit merge-driver %O %A %B %P; \
    else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi";
/// What older versions of this program set.
const OLD: [&str; 2] = [
    "oncebit lessons merge-driver %O %A %B",
    "if command -v oncebit >/dev/null 2>&1; then oncebit lessons merge-driver %O %A %B; \
        else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi",
];
const BARE: &str = "agentsmesh lessons merge-driver %O %A %B";
const NPX: &str = "npx --no --offline agentsmesh lessons merge-driver %O %A %B";

/// PATH holds what a test asks for until this value is dropped.
struct SearchPath {
    before: String,
    /// The folders with Git and with the shell that it starts a driver with.
    git: Vec<String>,
    _link: TempDir,
    _alone: MutexGuard<'static, ()>,
}

impl SearchPath {
    fn alone() -> Self {
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        // A failed test must not fail the others.
        let alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let (before, link) = (std::env::var("PATH").unwrap(), TempDir::new());
        let shell = if cfg!(windows) { Some(folder_alone(&before, "sh")) } else { None };
        Self { git: std::iter::once(git_alone(&before, &link)).chain(shell).collect(), before, _link: link, _alone: alone }
    }

    /// These folders, and one with Git.
    fn set(&self, folders: &[&str]) {
        std::env::set_var("PATH", std::env::join_paths(folders.iter().copied().chain(self.git.iter().map(String::as_str))).unwrap());
    }
}

fn has(dir: &Path, name: &str) -> bool {
    [name.to_string(), format!("{name}.exe")].iter().any(|file| dir.join(file).is_file())
}

/// A folder with this program and without those of these tests.
fn folder_alone(path: &str, program: &str) -> String {
    let others = ["oncebit", "agentsmesh", "npx"];
    let found = std::env::split_paths(path).find(|dir| has(dir, program) && !others.iter().any(|name| has(dir, name)));
    found.unwrap_or_else(|| panic!("no folder with {program} alone")).to_str().unwrap().to_string()
}

/// On Linux `npx` is often beside Git, so `spare` gets a link to it.
fn git_alone(path: &str, spare: &TempDir) -> String {
    if cfg!(windows) {
        return folder_alone(path, "git");
    }
    let folder = std::env::split_paths(path).find(|dir| has(dir, "git")).expect("git on PATH");
    symlink(folder.join("git"), spare.join("git"));
    spare.path()
}

impl Drop for SearchPath {
    fn drop(&mut self) {
        std::env::set_var("PATH", &self.before);
    }
}

/// A repository whose attributes ask for the driver, and a folder of programs.
struct Place {
    path: SearchPath,
    repo: Repo,
    tools: TempDir,
}

impl Place {
    fn new() -> Self {
        let place = Self { path: SearchPath::alone(), repo: Repo::new(), tools: TempDir::new() };
        place.repo.dir.write("agentsmesh.yaml", "version: 1\n");
        place.repo.dir.write(".gitattributes", &format!("{ATTRIBUTE}\n"));
        place
    }

    /// Only these programs are installed.
    fn with(&self, programs: &[&str]) {
        let _ = std::fs::remove_dir_all(self.tools.path());
        programs.iter().for_each(|program| drop(self.tools.write(program, "")));
        self.path.set(&[&self.tools.path()]);
    }

    fn setup(&self) -> DriverSetup {
        ensure_merge_driver(&self.repo.root())
    }
}

fn done(status: DriverStatus, command: &str) -> DriverSetup {
    DriverSetup { place: place::Place::AgentsMesh, status, command: command.into() }
}

fn not_on_path() -> DriverSetup {
    let reason = "`oncebit` is not installed on PATH (npx and package-script bin folders do not count), so git could \
                  not start the driver; install oncebit on PATH";
    done(DriverStatus::Failed { reason: reason.into() }, OURS)
}

#[test]
fn nothing_happens_without_a_repository_that_asks_for_the_driver() {
    let place = Place::new();
    place.with(&["oncebit"]);
    assert_eq!(ensure_merge_driver(&TempDir::of_agentsmesh().path()), done(DriverStatus::Skipped, OURS));
    for other in ["", "*.json merge=union\n", ".agentsmesh/lessons/lessons.json merge\n"] {
        place.repo.dir.write(".gitattributes", other);
        assert_eq!(place.setup(), done(DriverStatus::Skipped, OURS), "{other:?}");
    }
    assert_eq!(place.repo.setting(DRIVER), None);
}

#[test]
fn a_clone_gets_the_driver_once() {
    let place = Place::new();
    place.with(&["oncebit"]);
    assert_eq!(place.setup(), done(DriverStatus::Configured, OURS));
    assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(OURS));
    assert_eq!(place.repo.setting(NAME).as_deref(), Some("oncebit union of both branches"));
    assert_eq!(place.setup(), done(DriverStatus::Unchanged, OURS));
    // The driver in place stays, whatever PATH holds in this shell. Only a missing name comes back.
    place.repo.git(&["config", "--unset", NAME]);
    place.with(&[]);
    assert_eq!(place.setup(), done(DriverStatus::Unchanged, OURS));
    assert_eq!(place.repo.setting(NAME).as_deref(), Some("oncebit union of both branches"));
}

/// The old command leaves our side without a mark when the program is gone, so it goes also where Git could not start the new one.
#[test]
fn the_command_of_an_older_version_is_replaced() {
    let place = Place::new();
    for (programs, old) in [&["oncebit"][..], &[]].into_iter().zip(OLD).chain([&["oncebit"][..], &[]].into_iter().zip(OLD.into_iter().rev())) {
        place.repo.git(&["config", DRIVER, old]);
        place.with(programs);
        assert_eq!(place.setup(), done(DriverStatus::Updated, OURS), "{programs:?}");
        assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(OURS));
    }
}

/// Two branches that each add a topic; `main` is checked out.
fn two_branches(repo: &Repo) {
    let graph = |topics: &[&str]| {
        let topics: Vec<String> = topics.iter().map(|id| format!("    \"{id}\": {{ \"summary\": \"{id}.\" }}")).collect();
        format!("{{\n  \"version\": 2,\n  \"lessons\": {{}},\n  \"topics\": {{\n{}\n  }},\n  \"triggers\": {{}}\n}}\n", topics.join(",\n"))
    };
    for (branch, topics) in [("main", &["base"][..]), ("feature", &["base", "theirs"]), ("main", &["base", "ours"])] {
        if branch == "feature" {
            repo.git(&["checkout", "-q", "-b", branch]);
        } else if topics.len() > 1 {
            repo.git(&["checkout", "-q", branch]);
        }
        repo.dir.write(GRAPH, &graph(topics));
        repo.commit("topics");
    }
}

/// A program for windows and buttons often has a short PATH, and an update can take our program away.
#[test]
fn git_merges_with_our_program_and_marks_the_conflict_without_it() {
    let place = Place::new();
    two_branches(&place.repo);
    place.with(&["oncebit"]);
    assert_eq!(place.setup(), done(DriverStatus::Configured, OURS));

    let ours = Path::new(env!("CARGO_BIN_EXE_oncebit")).parent().unwrap().to_str().unwrap();
    place.path.set(&[ours]);
    let merged = place.repo.try_git(&["merge", "--no-edit", "feature"]);
    assert!(merged.ok(), "{merged:?}");
    let graph = place.repo.dir.read(GRAPH);
    assert!(["ours.", "theirs."].iter().all(|topic| graph.contains(topic)) && !graph.contains("<<<<"), "{graph}");
    place.repo.git(&["reset", "-q", "--hard", "HEAD~"]);

    place.path.set(&[]);
    let merged = place.repo.try_git(&["merge", "--no-edit", "feature"]);
    assert_eq!(merged.status, 1, "{merged:?}");
    let graph = place.repo.dir.read(GRAPH);
    let marks = ["<<<<<<< ours\n", "ours.", "\n=======\n", "theirs.", "\n>>>>>>> theirs\n"];
    let places: Vec<Option<usize>> = marks.iter().map(|mark| graph.find(mark)).collect();
    assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{graph}");
    assert!(!place.repo.git(&["ls-files", "-u"]).is_empty(), "the file waits for a person");
    place.repo.git(&["merge", "--abort"]);
}

#[test]
fn a_project_below_the_top_folder_is_found() {
    let place = Place::new();
    place.with(&["oncebit"]);
    place.repo.dir.write(".gitattributes", "");
    place.repo.dir.write("packages/app/.gitattributes", &format!("{ATTRIBUTE}\n"));
    place.repo.dir.write("packages/app/agentsmesh.yaml", "version: 1\n");
    let setup = ensure_merge_driver(&place.repo.dir.join("packages/app"));
    assert_eq!(setup, done(DriverStatus::Configured, OURS));
    assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(OURS));
}

#[test]
fn another_command_and_a_name_of_the_user_stay() {
    let place = Place::new();
    place.with(&["oncebit"]);
    place.repo.git(&["config", NAME, "mine"]);
    for existing in ["my-merge %O %A %B", "agentsmesh lessons merge-driver %O %A", ""] {
        place.repo.git(&["config", DRIVER, existing]);
        assert_eq!(place.setup(), done(DriverStatus::Custom { existing: existing.into(), reason: None }, OURS));
        assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(existing));
    }
    // Ours is not recommended while Git could not start it.
    place.with(&[]);
    let DriverStatus::Failed { reason } = not_on_path().status else { unreachable!() };
    assert_eq!(place.setup(), done(DriverStatus::Custom { existing: "".into(), reason: Some(reason) }, OURS));
    place.with(&["oncebit"]);
    place.repo.git(&["config", "--unset", DRIVER]);
    assert_eq!(place.setup(), done(DriverStatus::Configured, OURS));
    assert_eq!(place.repo.setting(NAME).as_deref(), Some("mine"));
}

#[test]
fn a_driver_that_git_cannot_start_is_never_set() {
    let place = Place::new();
    place.with(&[]);
    assert_eq!(place.setup(), not_on_path());
    // Folders that are on PATH only while npx or a package script runs.
    for folder in [".npm/_npx/f00d/node_modules/.bin", "app/node_modules/.bin"] {
        place.with(&[&format!("{folder}/oncebit")]);
        place.path.set(&[&place.tools.join(folder)]);
        assert_eq!(place.setup(), not_on_path(), "{folder}");
    }
    assert_eq!((place.repo.setting(DRIVER), place.repo.setting(NAME)), (None, None));
}

#[test]
fn a_driver_of_agentsmesh_stays_while_its_program_is_there() {
    let place = Place::new();
    place.repo.git(&["config", DRIVER, BARE]);
    place.with(&["oncebit", "agentsmesh"]);
    assert_eq!(place.setup(), done(DriverStatus::Unchanged, BARE));
    place.with(&["npx"]);
    assert_eq!(place.setup(), not_on_path());
    assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(BARE), "a failure changes nothing");
    place.with(&["oncebit", "npx"]);
    assert_eq!(place.setup(), done(DriverStatus::Updated, OURS));
    assert_eq!(place.repo.setting(DRIVER).as_deref(), Some(OURS));
}

#[test]
fn the_npx_form_needs_agentsmesh_where_git_runs_it() {
    let place = Place::new();
    let app = place.repo.dir.join("packages/app");
    place.repo.dir.write("packages/app/.gitattributes", &format!("{ATTRIBUTE}\n"));
    place.repo.dir.write("packages/app/agentsmesh.yaml", "version: 1\n");
    let after = |programs: &[&str]| {
        place.repo.git(&["config", DRIVER, NPX]);
        place.with(programs);
        ensure_merge_driver(&app)
    };
    assert_eq!(after(&["oncebit", "npx", "agentsmesh"]), done(DriverStatus::Unchanged, NPX), "installed for everything");
    assert_eq!(after(&["oncebit", "agentsmesh"]), done(DriverStatus::Updated, OURS), "no npx");
    place.repo.dir.write("packages/app/node_modules/.bin/agentsmesh", "");
    assert_eq!(after(&["oncebit", "npx"]), done(DriverStatus::Updated, OURS), "only the package has it");
    place.repo.dir.write("node_modules/.bin/agentsmesh.cmd", "");
    assert_eq!(after(&["oncebit", "npx"]), done(DriverStatus::Unchanged, NPX), "the top folder has it");
}

#[test]
fn a_locked_git_configuration_is_reported() {
    let place = Place::new();
    place.with(&["oncebit"]);
    place.repo.dir.write(".git/config.lock", "");
    let DriverStatus::Failed { reason } = place.setup().status else { panic!("{:?}", place.setup()) };
    assert!(reason.starts_with("git config failed (error: could not lock config file"), "{reason}");
    assert!(reason.ends_with(&format!("; run: git config {DRIVER} \"{OURS}\"")), "{reason}");
}

/// As the exporter writes it.
fn setup_from(value: &Json) -> DriverSetup {
    let detail = |key: &str| field(value, key).unwrap().to_string();
    let status = match field(value, "status").unwrap() {
        "configured" => DriverStatus::Configured,
        "updated" => DriverStatus::Updated,
        "unchanged" => DriverStatus::Unchanged,
        "skipped" => DriverStatus::Skipped,
        "custom" => DriverStatus::Custom { existing: detail("existing"), reason: field(value, "reason").map(str::to_string) },
        _ => DriverStatus::Failed { reason: detail("reason") },
    };
    DriverSetup { place: place::Place::AgentsMesh, status, command: detail("command") }
}

#[test]
fn people_and_programs_read_the_same_about_the_setup() {
    let mut report = Report::default();
    for case in list(&golden("merge"), "lines") {
        let [setup, line] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let made = setup_from(&parse_json(text(setup)).unwrap());
        report.check(setup, to_json(&made.to_json()).as_str(), text(setup));
        report.check(setup, made.line().as_deref(), line.as_str());
    }
}

#[test]
fn programs_are_found_on_path_as_in_the_host() {
    let path = SearchPath::alone();
    let golden = golden("merge");
    let launchers = golden.get("launchers").unwrap();
    let dir = TempDir::new();
    for file in list(launchers, "files") {
        dir.write(text(file), "");
    }
    let full = |text: &str| text.replace("{root}", &dir.path());
    // A path without quotes ends at a blank, and the temp folder may have one. For AgentsMesh a folder is a program too.
    let is_folder = |command: &str| ["folder", "{root}/bin", ".", ".."].contains(&command);
    let fits = |command: &&str| !is_folder(command) && (!command.starts_with("{root}") || !dir.path().contains(' '));
    let mut report = Report::default();
    for case in list(launchers, "programs") {
        let [command, program] = case.as_arr().unwrap() else { panic!("{case:?}") };
        report.check(command, command_program(text(command)), text(program));
    }
    for case in list(launchers, "paths") {
        let [folders, found] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let folders = if cfg!(windows) { text(folders).replace(':', ";") } else { text(folders).to_string() };
        std::env::set_var("PATH", full(&folders));
        let commands = list(launchers, "commands").iter().map(text).filter(fits);
        let got: Vec<&str> = commands.filter(|command| command_launcher_exists(&full(command))).collect();
        report.check(folders, got, found.as_arr().unwrap().iter().map(text).filter(fits).collect());
    }
    drop(path);
    for case in list(launchers, "bins") {
        let [from, found] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let got: Vec<&str> = ["tool", "other", "only-app", "x"].into_iter().filter(|name| local_bin_exists(&full(text(from)), name)).collect();
        report.check(from, got, found.as_arr().unwrap().iter().map(text).collect());
    }
}
