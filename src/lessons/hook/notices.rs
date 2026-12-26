//! Warnings that lessons are missing: the graph cannot be read, or this program is too old for the
//! project. Without them recall would only be silent. An agent context gets each of them once.
use super::project::Project;
use crate::js::{Regex, number::num, text::{strip_bom, trim}};
use crate::lessons::graph::problem::{ProblemKind, problem_from_load};
use crate::lessons::graph::{paths::LESSONS_GRAPH_PATH, store::GraphLoad};
use crate::lessons::session::cache::{commit_seen, open_session_dedup};
use crate::lessons::session::window::auto_session_id;
use crate::lessons::text::conflict::has_conflict_markers;
use crate::lessons::types::SessionOptions;
use crate::sys::{fs, path::join};
use crate::yaml;
use std::sync::LazyLock;

/// The AgentsMesh version this program is a port of.
const SUPPORTED_AGENTSMESH: &str = "0.44.0";

const GRAPH_SENTINEL: &str = "__notice-graph-unreadable__";
const VERSION_SENTINEL: &str = "__notice-version-checked__";

static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?(\d+)\.(\d+)\.(\d+)(-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$", ""));

/// The notices this agent context has not seen yet. `graph` is missing when nothing needed to read it. A
/// payload without a session gets them once a day.
pub fn session_notices(project: &Project, graph: Option<&GraphLoad>) -> Vec<String> {
    let id = project.session.clone().unwrap_or_else(|| format!("hook-notices-{}", auto_session_id()));
    let dedup = open_session_dedup(&project.root, SessionOptions { id: Some(&id), ..SessionOptions::default() });
    let is_new = |sentinel: &str| dedup.as_ref().is_none_or(|dedup| !dedup.seen.contains(sentinel));
    let mut notices = Vec::new();
    let mut shown = Vec::new();
    let unreadable = graph.filter(|_| is_new(GRAPH_SENTINEL)).and_then(|graph| graph_notice(&project.root, graph));
    if let Some(notice) = unreadable {
        notices.push(notice);
        shown.push(GRAPH_SENTINEL.to_string());
    }
    if is_new(VERSION_SENTINEL) {
        notices.extend(version_notice(&project.root));
        shown.push(VERSION_SENTINEL.to_string());
    }
    if let Some(dedup) = dedup.as_ref().filter(|_| !shown.is_empty()) {
        commit_seen(dedup, &shown);
    }
    notices
}

fn graph_notice(root: &str, graph: &GraphLoad) -> Option<String> {
    let problem = problem_from_load(root, graph)?;
    let (what, next) = match (problem.kind, graph) {
        (_, GraphLoad::NewerVersion(version)) => {
            (format!("is schema version {}, newer than this oncebit can read", num(*version)), "Upgrade oncebit.")
        }
        (ProblemKind::Conflict, _) => {
            ("has an unresolved merge conflict".to_string(), "Resolve it, then run `oncebit lessons validate`.")
        }
        _ => ("is unreadable (corrupt)".to_string(), "Run `oncebit lessons validate`."),
    };
    Some(format!("oncebit lessons: {LESSONS_GRAPH_PATH} {what}, so lesson recall is off. {next}"))
}

/// Compares with the version that generated the project. A lock file that cannot be read, or that is in a
/// merge conflict itself, says nothing.
fn version_notice(root: &str) -> Option<String> {
    let text = fs::read_text(&join(root, ".agentsmesh/.lock")).ok()?;
    let lock = if has_conflict_markers(&text) { None } else { yaml::parse(strip_bom(&text)).ok() }?;
    let mut version = lock.get("lib_version")?;
    // As text, a list with one item is that item in JavaScript.
    while let Some([only]) = version.as_arr() {
        version = only;
    }
    let version = version.as_str()?;
    is_older_version(SUPPORTED_AGENTSMESH, version).then(|| {
        format!(
            "oncebit lessons: the installed oncebit ({SUPPORTED_AGENTSMESH}) is older than the one this project was \
             generated with ({version}), so lesson recall may be incomplete. Upgrade oncebit."
        )
    })
}

/// Whether `a` comes before `b`; false when one is not `x.y.z`. Two prereleases have no order.
pub fn is_older_version(a: &str, b: &str) -> bool {
    match (read_version(a), read_version(b)) {
        (Some((a, a_early)), Some((b, b_early))) => a < b || (a == b && a_early && !b_early),
        _ => false,
    }
}

/// The three numbers, and whether it is a prerelease.
fn read_version(text: &str) -> Option<([f64; 3], bool)> {
    let parts = VERSION.captures(trim(text))?;
    let number = |at: usize| parts.get(at).copied().flatten()?.parse::<f64>().ok();
    Some(([number(1)?, number(2)?, number(3)?], parts.get(4).is_some_and(Option::is_some)))
}
