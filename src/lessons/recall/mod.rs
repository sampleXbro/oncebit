//! Finding the lessons for what an agent is about to do.
pub mod always;
pub mod config;
pub mod core;
pub mod telemetry;

use super::graph::store::{GraphLoad, load_resilient};
use super::session::fastpath::current_stamp;
use super::types::{Query, RecallOptions, RecallResult};

/// Recall for applications. It never fails, because agents wait for it; an unreadable graph gives no lessons and says why.
pub fn recall_lessons(root: &str, query: &Query, options: &RecallOptions) -> RecallResult {
    let before = current_stamp(root);
    match load_resilient(root) {
        GraphLoad::Ok(graph) => core::recall_from_graph(root, &graph, vec![query.clone()], options, before),
        GraphLoad::Absent => RecallResult::default(),
        GraphLoad::NewerVersion(version) => RecallResult { newer_version: Some(version), ..RecallResult::default() },
        GraphLoad::Corrupt(_) => RecallResult { corrupt: true, ..RecallResult::default() },
    }
}
