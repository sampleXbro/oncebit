//! The project of a hook call and what the call needs from it.
use super::files::project_of_files;
use super::payload::{context_session_id, named_files, text_field};
use crate::js::Json;
use crate::lessons::graph::{paths::find_lessons_root, store::{GraphLoad, load_resilient}};
use crate::lessons::recall::core::recall_from_graph;
use crate::lessons::session::fastpath::{GraphStamp, current_stamp};
use crate::lessons::text::patch::PatchInfo;
use crate::lessons::types::{Query, RecallOptions, RecallResult, SessionOptions};
use crate::sys::{env, fs, path::{from_system, resolve}};
use std::cell::OnceCell;

pub struct Project {
    pub root: String,
    /// The folder that relative paths of the payload start from.
    pub start: String,
    /// The agent context, so that it is not shown the same rule twice.
    pub session: Option<String>,
    /// What the host program tells each agent.
    pub notice: Option<String>,
    graph: OnceCell<(Option<GraphStamp>, GraphLoad)>,
}

impl Project {
    /// The project of the touched files, else the nearest one above the working folder. `None` where there are
    /// no lessons.
    pub fn of(payload: &Json, patch: Option<&PatchInfo>, cwd: &str) -> Option<Self> {
        let full = |folder: &str| resolve(cwd, &from_system(folder));
        let look = |folder: &str| {
            let start = full(folder);
            let beside = project_of_files(named_files(payload, patch).into_iter(), &start);
            Some((beside.or_else(|| find_lessons_root(&start))?, start))
        };
        // Hosts for Windows write folders in many ways.
        let doubtful = |folder: &str| cfg!(windows) || !fs::is_dir(&full(folder));
        let set = env::var("CLAUDE_PROJECT_DIR");
        let (root, start) = first_project(text_field(payload, "cwd"), set.as_deref(), doubtful, look)?;
        Some(Self::new(root, start, payload))
    }

    /// The project of `folder`, which a host program has named. The paths still start from the folder of the payload.
    pub fn at(payload: &Json, folder: &str) -> Option<Self> {
        let start = text_field(payload, "cwd").map_or_else(|| folder.into(), |cwd| resolve(folder, &from_system(cwd)));
        Some(Self::new(find_lessons_root(folder)?, start, payload))
    }

    fn new(root: String, start: String, payload: &Json) -> Self {
        Self { root, start, session: context_session_id(payload), notice: None, graph: OnceCell::new() }
    }

    pub fn session(&self) -> SessionOptions<'_> {
        SessionOptions { id: self.session.as_deref(), ..SessionOptions::default() }
    }

    /// The graph, and the stamp of its file from before it was read.
    pub fn loaded(&self) -> &(Option<GraphStamp>, GraphLoad) {
        self.graph.get_or_init(|| (current_stamp(&self.root), load_resilient(&self.root)))
    }

    /// The graph. It is read when something first asks for it, and then kept.
    pub fn graph(&self) -> &GraphLoad {
        &self.loaded().1
    }

    /// Recall in the graph that is loaded already.
    pub fn recall(&self, query: &Query, limit: usize) -> RecallResult {
        let (stamp, GraphLoad::Ok(graph)) = self.loaded() else { return RecallResult::default() };
        let options = RecallOptions { limit: Some(limit), session: self.session(), ..RecallOptions::default() };
        recall_from_graph(&self.root, graph, vec![query.clone()], &options, *stamp)
    }
}

/// What `look` finds in the folder that the payload names, else in `CLAUDE_PROJECT_DIR`, else in the folder of the process
/// (an empty text). A named folder without a project is the end, unless it is `doubtful`.
pub fn first_project<T>(
    named: Option<&str>,
    set: Option<&str>,
    doubtful: impl Fn(&str) -> bool,
    look: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let Some(folder) = named else { return look(set.unwrap_or_default()) };
    let others = || set.into_iter().chain([""]).find_map(&look);
    look(folder).or_else(|| doubtful(folder).then(others).flatten())
}
