//! Why a graph cannot be read, with the one safe next step. A merge conflict is never called
//! corruption, and nobody is told to throw work away without keeping a copy first.
use super::issues::{SchemaIssue, SchemaIssues};
use super::model::{CURRENT_GRAPH_VERSION, Graph};
use super::paths::{LESSONS_GRAPH_PATH, graph_file_path};
use super::store::{GraphLoad, LoadFailure};
use super::text::serialize_graph;
use crate::js::number::num;
use crate::lessons::text::conflict::has_conflict_markers;
use crate::lessons::union::sides::{misses_merge_result, parse_graph_text};
use crate::lessons::union::stages::{ConflictTexts, read_index_stages};
use crate::sys::fs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    Conflict,
    Corrupt,
    SchemaInvalid,
    NewerVersion,
}

impl ProblemKind {
    /// The code for scripts and MCP clients.
    pub fn code(self) -> &'static str {
        match self {
            Self::Conflict => "MERGE_CONFLICT",
            Self::Corrupt => "CORRUPT_GRAPH",
            Self::SchemaInvalid => "SCHEMA_INVALID",
            Self::NewerVersion => "NEWER_GRAPH_VERSION",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphProblem {
    pub kind: ProblemKind,
    pub message: String,
}

const MAX_LISTED_ISSUES: usize = 3;

fn issue_list(issues: &SchemaIssues) -> String {
    let issue = |issue: &SchemaIssue| {
        let place = if issue.path.is_empty() { "top level".to_string() } else { issue.path.join(".") };
        format!("{place}: {}", issue.message)
    };
    let listed: Vec<String> = issues.first.iter().take(MAX_LISTED_ISSUES).map(issue).collect();
    let more = issues.first.len() - listed.len() + issues.more;
    let more = if more > 0 { format!("; and {more} more") } else { String::new() };
    format!("{}{more}", listed.join("; "))
}

/// The problem of a graph file that exists but could not be loaded.
pub fn describe_corrupt(root: &str, failure: &LoadFailure) -> GraphProblem {
    let copy_first = format!("Keep a copy first (e.g. `cp {LESSONS_GRAPH_PATH} lessons.json.bak`), then");
    let or_restore = format!(
        "or restore the last committed graph with `git checkout -- {LESSONS_GRAPH_PATH}` (this drops lessons that were not \
         committed yet)."
    );
    if has_conflict_markers(&fs::read_text(&graph_file_path(root)).unwrap_or_default()) {
        let message = format!(
            "{LESSONS_GRAPH_PATH} has unresolved git merge conflict markers (a merge conflict), so no lesson can be read. Run \
             `oncebit lessons resolve` to combine the lessons from both branches, then `git add {LESSONS_GRAPH_PATH}`."
        );
        return GraphProblem { kind: ProblemKind::Conflict, message };
    }
    match failure {
        LoadFailure::Schema(issues) => GraphProblem {
            kind: ProblemKind::SchemaInvalid,
            message: format!(
                "{LESSONS_GRAPH_PATH} does not match the lessons schema ({}). {copy_first} fix those fields by hand, {or_restore}",
                issue_list(issues)
            ),
        },
        LoadFailure::Unreadable(reason) => GraphProblem {
            kind: ProblemKind::Corrupt,
            message: format!(
                "{LESSONS_GRAPH_PATH} could not be parsed ({reason}). {copy_first} repair the JSON by hand, {or_restore}"
            ),
        },
    }
}

/// The problem behind a load; `None` when the graph is absent or fine. It never runs Git, so recall
/// can ask before every edit.
pub fn problem_from_load(root: &str, load: &GraphLoad) -> Option<GraphProblem> {
    match load {
        GraphLoad::Absent | GraphLoad::Ok(_) => None,
        GraphLoad::Corrupt(failure) => Some(describe_corrupt(root, failure)),
        GraphLoad::NewerVersion(version) => Some(GraphProblem {
            kind: ProblemKind::NewerVersion,
            message: format!(
                "{LESSONS_GRAPH_PATH} is version {}, newer than this oncebit supports ({CURRENT_GRAPH_VERSION}). Upgrade \
                 oncebit to read it.",
                num(*version)
            ),
        }),
    }
}

/// The same, with what Git knows about an unfinished merge. It runs Git, so it is not for recall.
///
/// A merge driver that Git could not start leaves our own graph in the file, without any marker. Only Git
/// knows then that the other branch is missing.
pub fn problem_from_load_and_git(root: &str, load: &GraphLoad) -> Option<GraphProblem> {
    let GraphLoad::Ok(graph) = load else {
        return problem_from_load(root, load);
    };
    let unfinished = match read_index_stages(root) {
        Ok(stages) => stages.is_some_and(|stages| misses_other_side(&stages, graph)),
        Err(_) => true,
    };
    unfinished.then(|| GraphProblem {
        kind: ProblemKind::Conflict,
        message: format!(
            "git still has {LESSONS_GRAPH_PATH} in a merge conflict, and the file does not hold the lessons from both branches \
             (the lessons merge driver may not have run). Run `oncebit lessons resolve` BEFORE `git add {LESSONS_GRAPH_PATH}`, \
             or the other branch's lessons are dropped."
        ),
    })
}

/// When a side cannot be read there is no union to compare with, so only a file that still equals one side counts.
fn misses_other_side(stages: &ConflictTexts, graph: &Graph) -> bool {
    match stages.union() {
        Ok(union) => misses_merge_result(&union, graph),
        Err(_) => {
            let equal = |text: &String| parse_graph_text(text).is_ok_and(|(side, _)| same_graph(&side, graph));
            [&stages.ours, &stages.theirs].into_iter().flatten().any(equal)
        }
    }
}

fn same_graph(a: &Graph, b: &Graph) -> bool {
    serialize_graph(a) == serialize_graph(b)
}
