//! Imports an old store the first time a project is used.
use super::{Existing, GRAPH_EXISTS, ImportOptions, import_legacy};
use crate::sys::env::today_iso;
use crate::lessons::error::Result;
use crate::lessons::graph::paths::lessons_paths;
use crate::sys::fs;

/// Returns true when a store was imported just now. Without an old store this only looks for two files.
pub fn maybe_auto_migrate(root: &str) -> Result<bool> {
    let paths = lessons_paths(root);
    if fs::exists(&paths.graph) || !fs::exists(&paths.index) {
        return Ok(false);
    }
    match import_legacy(root, &ImportOptions { migrated_at: &today_iso(), existing: Existing::Refuse, keep_old_store: false }) {
        Ok(_) => Ok(true),
        // Another program was faster. Its graph counts, even an empty one.
        Err(error) if error.code() == Some(GRAPH_EXISTS) => Ok(false),
        Err(error) => Err(error),
    }
}
