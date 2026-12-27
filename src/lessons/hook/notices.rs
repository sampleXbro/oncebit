//! The warning that lessons are missing, because the graph cannot be read. Without it recall would only be silent. An agent
//! context gets it once.
use crate::host::ME;
use super::project::Project;
use crate::js::number::num;
use crate::lessons::graph::problem::{ProblemKind, problem_from_load};
use crate::lessons::graph::{place, store::GraphLoad};
use crate::lessons::session::cache::{commit_seen, open_session_dedup};
use crate::lessons::session::window::auto_session_id;
use crate::lessons::types::SessionOptions;

const GRAPH_SENTINEL: &str = "__notice-graph-unreadable__";

/// The notice, unless this agent context has seen it. A payload without a session gets it once a day.
pub fn unreadable_notice(project: &Project) -> Option<String> {
    let notice = graph_notice(&project.root, project.graph())?;
    let id = project.session.clone().unwrap_or_else(|| format!("hook-notices-{}", auto_session_id()));
    let Some(dedup) = open_session_dedup(&project.root, SessionOptions { id: Some(&id), ..SessionOptions::default() }) else {
        return Some(notice);
    };
    if dedup.seen.contains(GRAPH_SENTINEL) {
        return None;
    }
    commit_seen(&dedup, &[GRAPH_SENTINEL.to_string()]);
    Some(notice)
}

fn graph_notice(root: &str, graph: &GraphLoad) -> Option<String> {
    let problem = problem_from_load(root, graph)?;
    let (what, next) = match (problem.kind, graph) {
        (_, GraphLoad::NewerVersion(version)) => {
            (format!("is schema version {}, newer than this oncebit can read", num(*version)), "Upgrade oncebit.".to_string())
        }
        (ProblemKind::Conflict, _) => {
            ("has an unresolved merge conflict".to_string(), format!("Resolve it, then run `{ME} validate`."))
        }
        _ => ("is unreadable (corrupt)".to_string(), format!("Run `{ME} validate`.")),
    };
    Some(format!("oncebit: {} {what}, so lesson recall is off. {next}", place::graph()))
}
