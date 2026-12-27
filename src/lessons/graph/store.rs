//! Reading and saving the graph file.
use super::dir_guard::assert_lessons_dir_inside_project;
use super::issues::SchemaIssues;
use super::model::{CURRENT_GRAPH_VERSION, Graph};
use super::paths::graph_file_path;
use super::place;
use super::schema::take_graph;
use super::text::serialize_graph;
use crate::host::NAME;
use crate::js::{Json, parse_json_checked, text};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::work::note;
use crate::sys::{fs, retry::retry_transient};

/// Why a graph file that exists cannot be used.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadFailure {
    Schema(SchemaIssues),
    /// Not JSON, or a file that cannot be read.
    Unreadable(String),
}

impl std::fmt::Display for LoadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Schema(issues) => issues.fmt(f),
            Self::Unreadable(message) => f.write_str(message),
        }
    }
}

/// A load that never fails: recall runs before every edit, so a broken graph means "no lessons".
#[derive(Clone, Debug, PartialEq)]
pub enum GraphLoad {
    Absent,
    Ok(Graph),
    /// The file is fine, but this build is too old for it.
    NewerVersion(f64),
    Corrupt(LoadFailure),
}

/// The value, and whether it lost half of a surrogate pair on the way.
fn read(path: &str) -> std::result::Result<(Json, bool), LoadFailure> {
    let raw = fs::read_text(path).map_err(|e| LoadFailure::Unreadable(e.message))?;
    note(|work| work.graphs_read += 1);
    parse_json_checked(text::strip_bom(&raw)).map_err(LoadFailure::Unreadable)
}

pub fn load_resilient(root: &str) -> GraphLoad {
    let path = graph_file_path(root);
    if !fs::exists(&path) {
        return GraphLoad::Absent;
    }
    let value = match read(&path) {
        Ok((value, _)) => value,
        Err(failure) => return GraphLoad::Corrupt(failure),
    };
    match value.get("version").and_then(Json::as_num) {
        Some(version) if version > f64::from(CURRENT_GRAPH_VERSION) => GraphLoad::NewerVersion(version),
        _ => take_graph(value).map_or_else(|issues| GraphLoad::Corrupt(LoadFailure::Schema(issues)), GraphLoad::Ok),
    }
}

fn load(root: &str) -> Result<(Graph, bool)> {
    let (value, lossy) = read(&graph_file_path(root)).map_err(|e| LessonsError::other(e.to_string()))?;
    let graph = take_graph(value).map_err(|issues| LessonsError::other(issues.to_string()))?;
    Ok((graph, lossy))
}

/// Load a graph that must exist.
pub fn load_graph(root: &str) -> Result<Graph> {
    load(root).map(|(graph, _)| graph)
}

/// `None` when there is no graph file.
pub fn try_load_graph(root: &str) -> Result<Option<Graph>> {
    if fs::exists(&graph_file_path(root)) { load_graph(root).map(Some) } else { Ok(None) }
}

/// The graph to change: an empty one in a new project. A text that a save would damage is refused.
pub fn load_for_change(root: &str) -> Result<Graph> {
    if !fs::exists(&graph_file_path(root)) {
        return Ok(Graph::default());
    }
    match load(root)? {
        (graph, false) => Ok(graph),
        _ => Err(LessonsError::other(format!(
            "{} holds half of a Unicode pair (such as \\ud83d), which {NAME} cannot keep, \
             so nothing was saved. Correct that text first.",
            place::graph()
        ))),
    }
}

/// Saves the whole graph beside the old file and moves it into place, so a crash never leaves half
/// a graph. The caller holds the lessons lock.
pub fn save_graph(root: &str, graph: &Graph) -> Result<()> {
    assert_lessons_dir_inside_project(root)?;
    let path = graph_file_path(root);
    fs::make_parent(&path)?;
    let mode = fs::mode(&path);
    // The rename would replace a read-only file, although the user locked it.
    if mode.is_some() && !fs::is_writable(&path) {
        return Err(LessonsError::other(format!(
            "{} is read-only, so nothing was saved. Make it writable ({}) to change lessons.",
            place::graph(),
            unlock_command(place::graph(), cfg!(windows))
        )));
    }
    let temp = fs::write_beside(&path, &serialize_graph(graph))?;
    if let Some(mode) = mode {
        fs::set_mode(&temp, mode)?;
    }
    // A virus scanner or an editor can keep the old file open for a moment.
    Ok(retry_transient(|| fs::rename(&temp, &path)).inspect_err(|_| {
        let _ = fs::remove_all(&temp);
    })?)
}

/// How a person makes the graph writable.
pub fn unlock_command(graph: &str, windows: bool) -> String {
    if windows {
        format!("attrib -r {}", graph.replace('/', "\\"))
    } else {
        format!("chmod u+w {graph}")
    }
}
