//! Finding the lessons for what an agent is about to do.
pub mod always;
pub mod config;
pub mod core;
pub mod telemetry;

use super::graph::store::{GraphLoad, load_resilient};
use super::legacy::auto_migrate::maybe_auto_migrate;
use super::session::fastpath::current_stamp;
use super::types::{Query, RecallOptions, RecallResult};
use crate::js::text::trim_end;

/// Recall for applications: imports an old store first, then matches and ranks. It never fails, because
/// agents wait for it; an unreadable graph gives no lessons and says why.
pub fn recall_lessons(root: &str, query: &Query, options: &RecallOptions) -> RecallResult {
    let migration_error = migrate_first(root, options.skip_migration);
    let before = current_stamp(root);
    let found = match load_resilient(root) {
        GraphLoad::Ok(graph) => core::recall_from_graph(root, &graph, vec![query.clone()], options, before),
        GraphLoad::Absent => RecallResult::default(),
        GraphLoad::NewerVersion(version) => RecallResult { newer_version: Some(version), ..RecallResult::default() },
        GraphLoad::Corrupt(_) => RecallResult { corrupt: true, ..RecallResult::default() },
    };
    RecallResult { migration_error, ..found }
}

/// The remark of a recall that found nothing because the old store could not be imported.
pub fn import_warning(error: &str) -> String {
    format!(
        "recall returned no lessons: the legacy lessons store (.agentsmesh/lessons/index.yaml) could not be migrated: {} \
         Fix it, then run `oncebit lessons import-md`.",
        trim_end(error)
    )
}

/// Why the import of an old store failed. Its files stay, so `lessons import-md` can show the error.
fn migrate_first(root: &str, skip: bool) -> Option<String> {
    if skip { None } else { maybe_auto_migrate(root).err().map(|error| error.message) }
}
