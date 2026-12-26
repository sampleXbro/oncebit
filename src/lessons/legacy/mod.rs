//! Import of the lessons store that AgentsMesh had before 0.23: a YAML index and one Markdown file for each topic.
pub mod auto_migrate;
pub mod merge;
pub mod parse;
pub mod read;
pub mod rules;

use super::capture::helpers::make_trigger_id;
use super::error::{LessonsError, Result};
use super::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, mutate::mutate_graph_locked, paths::lessons_paths};
use crate::sys::{fs, path::join};
use read::{LegacyTopic, read_legacy_store};
use std::collections::HashSet;

/// What the import does with a graph that is there already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Existing {
    /// Refuses, even when the graph is empty.
    Refuse,
    /// Refuses, unless the graph is empty.
    RefuseFilled,
    Replace,
    /// Adds the old lessons to it.
    Merge,
}

#[derive(Clone, Copy, Debug)]
pub struct ImportOptions<'a> {
    /// The date of every lesson that is made.
    pub migrated_at: &'a str,
    pub existing: Existing,
    /// Leaves the files of the old store in place.
    pub keep_old_store: bool,
}

/// How many topics, lessons and triggers an import brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Imported {
    pub topics: usize,
    pub lessons: usize,
    pub triggers: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportReport {
    pub graph_path: String,
    pub deleted_paths: Vec<String>,
    pub imported: Imported,
}

/// The code of the failure when a graph is in the way.
const GRAPH_EXISTS: &str = "LESSONS_GRAPH_EXISTS";

/// What the import removes. The journal stays: its notes are no rules, so no lesson has them.
const LEGACY_FILES: [&str; 4] = ["index.yaml", "topics", "distill-ledger.yaml", "distill-proposal.md"];

/// Makes lessons of the old store, then removes the store. When one part of it cannot be imported, nothing changes.
pub fn import_legacy(root: &str, options: &ImportOptions) -> Result<ImportReport> {
    let paths = lessons_paths(root);
    let imported = if options.existing == Existing::Merge {
        let store = read_legacy_store(root)?;
        mutate_graph_locked(root, None, |graph| merge::merge_into(graph, &store, options.migrated_at))?
    } else {
        // Under the lock, because another program may import the store or make a graph at the same time.
        mutate_graph_locked(root, None, |graph| {
            let is_empty = graph.lessons.is_empty() && graph.topics.is_empty() && graph.triggers.is_empty();
            let refused = match options.existing {
                Existing::Refuse => fs::exists(&paths.graph),
                Existing::RefuseFilled => !is_empty,
                Existing::Replace | Existing::Merge => false,
            };
            if refused {
                return Err(LessonsError::coded(
                    GRAPH_EXISTS,
                    "A non-empty lessons.json already exists. Pass --force to overwrite it, or --merge to add the legacy lessons to it.",
                ));
            }
            *graph = to_graph(&read_legacy_store(root)?, options.migrated_at);
            Ok(Imported { topics: graph.topics.len(), lessons: graph.lessons.len(), triggers: graph.triggers.len() })
        })?
    };
    let deleted_paths = if options.keep_old_store { Vec::new() } else { delete_legacy_files(&paths.base)? };
    Ok(ImportReport { deleted_paths, graph_path: paths.graph, imported })
}

/// The old store as a graph: one lesson for each rule, named by its topic and its place in the file.
fn to_graph(store: &[LegacyTopic], created_at: &str) -> Graph {
    let mut graph = Graph::default();
    for topic in store {
        graph.topics.insert(&topic.id, Topic { summary: topic.summary.clone() });
        let (mut trigger_ids, mut seen) = (Vec::new(), HashSet::new());
        let patterns = [&topic.triggers.files, &topic.triggers.commands, &topic.triggers.keywords];
        for (kind, pattern) in TriggerKind::ALL.into_iter().zip(patterns).flat_map(|(kind, list)| list.iter().map(move |p| (kind, p))) {
            let trigger = Trigger { kind, pattern: pattern.clone() };
            let id = make_trigger_id(&trigger);
            graph.triggers.insert(&id, trigger);
            if seen.insert(id.clone()) {
                trigger_ids.push(id);
            }
        }
        for (i, rule) in topic.rules.iter().enumerate() {
            graph.lessons.insert(format!("{}-rule-{}", topic.id, i + 1), Lesson {
                rule: rule.text.clone(),
                rationale: None,
                topics: vec![topic.id.clone()],
                triggers: trigger_ids.clone(),
                evidence: rule.evidence.clone(),
                status: Status::Active,
                superseded_by: None,
                created_at: created_at.to_string(),
                always: false,
            });
        }
    }
    graph
}

fn delete_legacy_files(base: &str) -> Result<Vec<String>> {
    let mut deleted = Vec::new();
    for path in LEGACY_FILES.map(|name| join(base, name)) {
        if fs::exists(&path) {
            fs::remove_all(&path)?;
            deleted.push(path);
        }
    }
    Ok(deleted)
}
