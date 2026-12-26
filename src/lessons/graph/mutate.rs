//! The one way to change the graph: lock, load, change, check, save.
use super::leftovers::sweep_leftovers;
use super::lock::{acquire_lessons_lock, assert_lock_held};
use super::model::{CURRENT_GRAPH_VERSION, Graph};
use super::store::{load_for_change, save_graph};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::finding::Finding;
use crate::lessons::legacy::auto_migrate::maybe_auto_migrate;
use crate::lessons::validate::validate_graph;
use std::collections::HashSet;

/// Changes the graph and saves it, or does nothing at all. An old store is imported first, so a new
/// graph never hides it. `retries` limits how long to wait for other writers.
pub fn mutate_graph<T>(root: &str, retries: Option<usize>, change: impl FnOnce(&mut Graph) -> Result<T>) -> Result<T> {
    maybe_auto_migrate(root)?;
    mutate_graph_locked(root, retries, change)
}

/// As `mutate_graph`, without looking for an old store: for the import itself and for setup.
pub fn mutate_graph_locked<T>(root: &str, retries: Option<usize>, change: impl FnOnce(&mut Graph) -> Result<T>) -> Result<T> {
    let lock = acquire_lessons_lock(root, retries)?;
    sweep_leftovers(root);
    let mut graph = load_for_change(root)?;
    // Errors that were there before do not stop a change: recall skips broken triggers.
    let known: HashSet<_> = errors(&graph).iter().map(key).collect();
    let result = change(&mut graph)?;
    let added: Vec<Finding> = errors(&graph).into_iter().filter(|finding| !known.contains(&key(finding))).collect();
    if !added.is_empty() {
        return Err(LessonsError::write_refused(added));
    }
    graph.version = CURRENT_GRAPH_VERSION;
    assert_lock_held(&lock)?;
    save_graph(root, &graph)?;
    Ok(result)
}

fn errors(graph: &Graph) -> Vec<Finding> {
    let mut findings = validate_graph(graph, None).findings;
    findings.retain(Finding::is_error);
    findings
}

/// What makes two findings the same one; the message may change.
fn key(finding: &Finding) -> (&'static str, Option<String>, Option<String>) {
    (finding.code, finding.trigger_id.clone(), finding.lesson_id.clone())
}
