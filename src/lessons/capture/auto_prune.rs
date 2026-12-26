//! Cleans up after a capture in projects that ask for it with `"autoPrune": true`. Only what no active
//! lesson needs goes: unused triggers and topics, and globs of files that Git saw leave.
use super::prune::{PruneOptions, apply_prune_to_graph, is_empty_prune_plan, plan_prune};
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::graph::{mutate::mutate_graph, store::try_load_graph};
use crate::lessons::recall::config::config_flag;

/// How many records went.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AutoPruned {
    pub triggers: usize,
    pub topics: usize,
    pub dead_globs: usize,
}

impl AutoPruned {
    pub fn to_json(self) -> Json {
        Json::object([
            ("removedTriggers", Some(Json::from(self.triggers))),
            ("removedTopics", Some(Json::from(self.topics))),
            ("detachedDeadGlobs", Some(Json::from(self.dead_globs))),
        ])
    }
}

/// `None` when it is switched off or nothing had to go. Without `files` no glob is judged.
pub fn maybe_auto_prune(root: &str, files: Option<&ProjectFiles>) -> Result<Option<AutoPruned>> {
    if config_flag(root, "autoPrune") != Some(true) {
        return Ok(None);
    }
    let options = PruneOptions { trim_over_cap: false, files, ..PruneOptions::default() };
    // Most captures leave nothing to clean, so look before taking the lock.
    if try_load_graph(root)?.is_none_or(|graph| is_empty_prune_plan(&plan_prune(&graph, &options))) {
        return Ok(None);
    }
    let pruned = mutate_graph(root, None, |graph| {
        let plan = plan_prune(graph, &options);
        apply_prune_to_graph(graph, &plan);
        Ok(AutoPruned {
            triggers: plan.removed_trigger_ids.len(),
            topics: plan.removed_topic_ids.len(),
            dead_globs: plan.removed_dead_globs.iter().map(|trim| trim.removed_triggers.len()).sum(),
        })
    })?;
    Ok(Some(pruned).filter(|pruned| *pruned != AutoPruned::default()))
}
