//! The project of a hook call and what the call needs from it.
use super::files::project_of_files;
use super::payload::{context_session_id, named_files, text_field};
use crate::js::Json;
use crate::lessons::graph::{paths::find_lessons_root, store::{GraphLoad, load_resilient}};
use crate::lessons::recall::core::recall_from_graph;
use crate::lessons::session::fastpath::{GraphStamp, current_stamp};
use crate::lessons::text::{patch::PatchInfo, terms::Corpus};
use crate::lessons::types::{Query, RecallOptions, RecallResult, SessionOptions};
use crate::sys::{env, path::{from_system, resolve}};
use std::cell::OnceCell;

pub struct Project {
    pub root: String,
    /// The folder that relative paths of the payload start from.
    pub start: String,
    /// The agent context, so that it is not shown the same rule twice.
    pub session: Option<String>,
    graph: OnceCell<(Option<GraphStamp>, GraphLoad)>,
    /// The word counts of the graph. Ranking needs them for each file, and they cost more than the rest of it.
    pub corpus: OnceCell<Corpus>,
}

impl Project {
    /// The project of the touched files, else the nearest one above the working folder. `None` where there are
    /// no lessons.
    pub fn of(payload: &Json, patch: Option<&PatchInfo>, cwd: &str) -> Option<Self> {
        let named = text_field(payload, "cwd").map(str::to_string);
        let folder = named.or_else(|| env::var("CLAUDE_PROJECT_DIR")).unwrap_or_default();
        let start = resolve(cwd, &from_system(&folder));
        let beside = project_of_files(named_files(payload, patch).into_iter(), &start);
        let root = beside.or_else(|| find_lessons_root(&start))?;
        Some(Self { root, start, session: context_session_id(payload), graph: OnceCell::new(), corpus: OnceCell::new() })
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

    /// Recall without the import of an old store: a hook must not delete files.
    pub fn recall(&self, query: &Query, limit: usize) -> RecallResult {
        let (stamp, GraphLoad::Ok(graph)) = self.loaded() else { return RecallResult::default() };
        let options = RecallOptions { limit: Some(limit), session: self.session(), ..RecallOptions::default() };
        recall_from_graph(&self.root, graph, vec![query.clone()], &options, *stamp)
    }
}
