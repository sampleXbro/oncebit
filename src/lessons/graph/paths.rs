//! Where the lessons files of a project live.
use crate::host::{ME, title_or};
use super::place;
use super::root::{LocatedRoot, RootKind, locate_project_root};
use crate::sys::path::{join, relative, resolve};
use crate::sys::{env, fs};

pub struct LessonsPaths {
    pub base: String,
    pub graph: String,
    pub config: String,
}

pub fn lessons_paths(root: &str) -> LessonsPaths {
    LessonsPaths { base: join(root, place::folder()), graph: join(root, place::graph()), config: join(root, place::config()) }
}

/// The absolute path of the graph.
pub fn graph_file_path(root: &str) -> String {
    resolve(root, place::graph())
}

/// Setup writes `config.json` and a plain capture does not, so the file tells whether agents
/// were ever told to recall.
pub fn lessons_activated(root: &str) -> bool {
    fs::exists(&lessons_paths(root).config)
}

pub fn lessons_setup_hint() -> String {
    format!("{} is not fully set up here. Run `{ME} init` to connect your agents.", title_or("Recall"))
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
    locate_project_root(origin, place::is_used, place::is_marked)
}

pub fn to_rel_path(root: &str, absolute: &str) -> String {
    relative(root, absolute)
}
