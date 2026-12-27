//! What an agent should know beside the rules. An agent context gets each notice once.
use crate::host::{ME, NAME};
use super::project::Project;
use crate::js::number::num;
use crate::lessons::graph::problem::{ProblemKind, problem_from_load};
use crate::lessons::graph::{place, store::GraphLoad};
use crate::lessons::session::cache::{commit_seen, open_session_dedup};
use crate::lessons::session::store::short_hash;
use crate::lessons::session::window::auto_session_id;
use crate::lessons::text::rule_line::safe_rule_line;
use crate::lessons::types::SessionOptions;

/// Marks in the list of seen lessons; no lesson can have such an id.
const GRAPH_SENTINEL: &str = "__notice-graph-unreadable__";
const HOST_SENTINEL: &str = "__notice-host__:";

const MAX_HOST_CHARS: usize = 500;

/// The warning that lessons are missing, because the graph cannot be read. Without it recall would only be silent.
pub fn unreadable_notice(project: &Project) -> Option<String> {
    let notice = graph_notice(&project.root, project.graph())?;
    once(project, GRAPH_SENTINEL, notice)
}

/// The line of the host program. A text that changed is a new one.
pub fn host_notice(project: &Project) -> Option<String> {
    let notice = safe_rule_line(project.notice.as_deref()?, MAX_HOST_CHARS);
    let sentinel = format!("{HOST_SENTINEL}{}", short_hash(&notice));
    (!notice.is_empty()).then(|| once(project, &sentinel, notice)).flatten()
}

/// The notice, unless this agent context has seen it. A payload without a session gets it once a day.
fn once(project: &Project, sentinel: &str, notice: String) -> Option<String> {
    let id = project.session.clone().unwrap_or_else(|| format!("hook-notices-{}", auto_session_id()));
    let Some(dedup) = open_session_dedup(&project.root, SessionOptions { id: Some(&id), ..SessionOptions::default() }) else {
        return Some(notice);
    };
    if dedup.seen.contains(sentinel) {
        return None;
    }
    commit_seen(&dedup, &[sentinel.to_string()]);
    Some(notice)
}

fn graph_notice(root: &str, graph: &GraphLoad) -> Option<String> {
    let problem = problem_from_load(root, graph)?;
    let (what, next) = match (problem.kind, graph) {
        (_, GraphLoad::NewerVersion(version)) => {
            (format!("is schema version {}, newer than this {NAME} can read", num(*version)), format!("Upgrade {NAME}."))
        }
        (ProblemKind::Conflict, _) => {
            ("has an unresolved merge conflict".to_string(), format!("Resolve it, then run `{ME} validate`."))
        }
        _ => ("is unreadable (corrupt)".to_string(), format!("Run `{ME} validate`.")),
    };
    Some(format!("{NAME}: {} {what}, so lesson recall is off. {next}", place::graph()))
}
