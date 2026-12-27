//! Where the lessons files of a project live.
use super::place::Place;
use super::root::{LocatedRoot, RootKind, locate_project_root};
use crate::sys::path::{join, relative, resolve};
use crate::sys::{env, fs};

pub struct LessonsPaths {
    pub base: String,
    pub graph: String,
    pub config: String,
    /// The old store: read once by the import, never created. Only AgentsMesh had one.
    pub journal: String,
    pub index: String,
    pub topics_dir: String,
}

pub fn lessons_paths(root: &str) -> LessonsPaths {
    let base = join(root, Place::of(root).folder());
    let file = |name: &str| join(&base, name);
    let old = |name: &str| join(&join(root, Place::AgentsMesh.folder()), name);
    LessonsPaths {
        graph: file("lessons.json"),
        config: file("config.json"),
        journal: old("journal.md"),
        index: old("index.yaml"),
        topics_dir: old("topics"),
        base,
    }
}

/// The absolute path of the graph.
pub fn graph_file_path(root: &str) -> String {
    resolve(root, Place::of(root).graph())
}

/// Setup writes `config.json` and a plain capture does not, so the file tells whether agents
/// were ever told to recall.
pub fn lessons_activated(root: &str) -> bool {
    fs::exists(&lessons_paths(root).config)
}

pub fn lessons_setup_hint() -> &'static str {
    "Oncebit is not fully set up here. Run `oncebit init` to connect your agents."
}

/// The folder whose lessons apply to `start`; `start` itself outside any project.
pub fn resolve_lessons_root(start: &str) -> String {
    let origin = env::absolute(start);
    locate_lessons_project(&origin).map_or(origin, |found| found.root)
}

/// The nearest folder with lessons in the same checkout.
pub fn find_lessons_root(start: &str) -> Option<String> {
    let found = locate_lessons_project(&env::absolute(start))?;
    (found.kind == RootKind::Lessons).then_some(found.root)
}

/// As `resolve_lessons_root`, but `None` outside any project: nothing can be saved there.
pub fn find_lessons_project_root(start: &str) -> Option<String> {
    locate_lessons_project(&env::absolute(start)).map(|found| found.root)
}

fn locate_lessons_project(origin: &str) -> Option<LocatedRoot> {
    locate_project_root(origin, |dir| Place::Own.is_used(dir) || Place::AgentsMesh.is_used(dir))
}

pub fn to_rel_path(root: &str, absolute: &str) -> String {
    relative(root, absolute)
}
