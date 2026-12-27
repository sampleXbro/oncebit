//! Checks over a whole graph: before every write, and for people who ask.
pub mod checks;
pub mod health;
pub mod keywords;
pub mod links;
pub mod liveness;
pub mod never_recalled;
pub mod quality;

use super::finding::Finding;
use super::git::project_files::ProjectFiles;
use super::graph::{Graph, graph_to_json, take_graph};

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// No finding is an error. Warnings never stop a write.
    pub ok: bool,
    pub findings: Vec<Finding>,
}

type Check = fn(&Graph, &mut Vec<Finding>);

/// In the order of the report.
const CHECKS: [Check; 17] = [
    checks::dangling_refs,
    checks::duplicate_refs,
    checks::status,
    checks::superseders,
    quality::duplicate_rules,
    checks::unreachable,
    quality::invalid_patterns,
    quality::backslash_globs,
    quality::duplicate_triggers,
    checks::orphans,
    quality::fanout,
    quality::tied_trigger_sets,
    keywords::low_signal,
    keywords::stopwords,
    liveness::runner_anchored,
    liveness::broad_commands,
    liveness::broad_globs,
];

/// `files` allows the search for globs of files that are gone. A write does not pass them: walking
/// the project takes time, and a warning could not stop the write anyway.
pub fn validate_graph(graph: &Graph, files: Option<&ProjectFiles>) -> Report {
    // A graph changed in memory can hold ids and texts that a file may not.
    if let Err(issues) = take_graph(graph_to_json(graph)) {
        return Report { ok: false, findings: vec![Finding::error("SCHEMA_INVALID", issues.to_string())] };
    }
    let mut findings = Vec::new();
    for check in CHECKS {
        check(graph, &mut findings);
    }
    if let Some(files) = files {
        liveness::dead_globs(graph, files, &mut findings);
    }
    Report { ok: !findings.iter().any(Finding::is_error), findings }
}
