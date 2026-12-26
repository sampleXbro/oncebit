//! Saving a new lesson: the one way in for the command line, the MCP server and library users.
pub mod add;
pub mod auto_prune;
pub mod gates;
pub mod guardrails;
pub mod helpers;
pub mod near_duplicate;
pub mod prune;
pub mod trigger_health;

use super::error::Result;
use super::git::project_files::list_project_files;
use super::graph::{mutate::mutate_graph, paths::graph_file_path};
use super::init::ignores::ignore_runtime_files;
use super::legacy::auto_migrate::maybe_auto_migrate;
use super::logs::capture_log::record_capture;
use super::types::KindCounts;
use crate::js::Json;
use crate::sys::fs;
use add::{AddInput, AddOptions, AddResult, Warning, add_into};
use auto_prune::{AutoPruned, maybe_auto_prune};

/// What a capture did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CaptureResult {
    pub added: AddResult,
    /// Set when the project asked for it and something had to go.
    pub auto_pruned: Option<AutoPruned>,
}

impl CaptureResult {
    pub fn to_json(&self) -> Json {
        let AddResult { id, is_new_lesson, is_new_topic, new_trigger_ids, changes, warnings } = &self.added;
        let warning = |warning: &Warning| Json::object([
            ("code", Some(Json::from(warning.code))),
            ("message", Some(Json::from(warning.message.as_str()))),
        ]);
        Json::object([
            ("id", Some(Json::from(id.as_str()))),
            ("isNewLesson", Some(Json::from(*is_new_lesson))),
            ("isNewTopic", Some(Json::from(*is_new_topic))),
            ("newTriggerIds", Some(Json::strings(new_trigger_ids))),
            ("changes", Some(Json::strings(changes))),
            ("warnings", Some(Json::Arr(warnings.iter().map(warning).collect()))),
            ("autoPruned", self.auto_pruned.map(AutoPruned::to_json)),
        ])
    }
}

/// Saves one lesson. An old store is imported first, the globs are judged by the files on disk, and the
/// capture is logged, also a refused one.
pub fn capture_lesson(root: &str, input: &AddInput, options: &AddOptions) -> Result<CaptureResult> {
    maybe_auto_migrate(root)?;
    let count = |patterns: &[String]| patterns.len() as f64;
    let kinds = KindCounts {
        file: count(&input.triggers.files),
        command: count(&input.triggers.commands),
        keyword: count(&input.triggers.keywords),
        text: None,
    };
    let listed = if options.files.is_none() { list_project_files(root) } else { None };
    let options = AddOptions { files: options.files.or(listed.as_ref()), root: Some(root), ..*options };
    let captured = save(root, kinds, input, &options);
    if captured.is_err() {
        record_capture(root, kinds, None);
    }
    captured
}

fn save(root: &str, kinds: KindCounts, input: &AddInput, options: &AddOptions) -> Result<CaptureResult> {
    let is_first = !fs::exists(&graph_file_path(root));
    let added = mutate_graph(root, options.retries, |graph| add_into(graph, input, options))?;
    record_capture(root, kinds, Some(&added));
    if is_first {
        // `init --lessons` may never have run here. The lesson is saved, whatever becomes of `.gitignore`.
        let _ = ignore_runtime_files(root);
    }
    Ok(CaptureResult { added, auto_pruned: maybe_auto_prune(root, options.files)? })
}
