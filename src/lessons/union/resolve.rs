//! Finishes a merge that left the graph conflicted, because the merge driver was not set up or could
//! not run. The result is the union that the driver would have made.
use crate::host::ME;
use super::sides::{MergedSides, UnreadableSide, describe_unreadable_side, misses_merge_result, parse_graph_text};
use super::stages::{read_index_stages, read_marker_sides};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::finding::distinct_codes;
use crate::lessons::git::operation::{GitOperation, git_operation};
use crate::lessons::graph::Graph;
use crate::lessons::graph::lock::{acquire_lessons_lock, assert_lock_held};
use crate::lessons::graph::{paths::graph_file_path, place};
use crate::lessons::graph::store::save_graph;
use crate::lessons::validate::validate_graph;
use crate::sys::fs;

/// Where the two sides came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Index,
    Markers,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Markers => "markers",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub source: Source,
    pub lesson_count: usize,
    pub only_ours: usize,
    pub only_theirs: usize,
    /// Errors that the combination made and neither side had.
    pub introduced: Vec<String>,
    /// False without a readable common ancestor: what one branch deleted may be back.
    pub base_known: bool,
    /// The Git operation to finish now; `None` outside Git.
    pub next_step: Option<GitOperation>,
    /// The file held every lesson of the merge before, so it was not touched.
    pub already_resolved: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Resolution {
    Done(Resolved),
    /// Nothing was written, for this reason.
    Refused(String),
}

struct Combined {
    source: Source,
    union: MergedSides,
    base_known: bool,
}

/// Replaces the conflicted graph with the union of both sides. Git still has to be told with `git add`.
pub fn resolve_conflict(root: &str) -> Result<Resolution> {
    let combined = match combine_sides(root) {
        Ok(combined) => combined,
        Err(reason) => return Ok(Resolution::Refused(reason.message)),
    };
    // The file may not load, so `mutate_graph` cannot do this. It takes the same lock.
    let lock = acquire_lessons_lock(root, None)?;
    if let Err(lost) = assert_lock_held(&lock) {
        return Ok(Resolution::Refused(lost.message));
    }
    let kept = already_resolved(root, &combined.union);
    if kept.is_none() {
        save_graph(root, &combined.union.merged)?;
    }
    drop(lock);
    Ok(Resolution::Done(summary(root, combined, kept)))
}

/// From the index of Git. A side that cannot be read there is corrected in the file by the user, so then
/// the conflict markers count.
fn combine_sides(root: &str) -> Result<Combined> {
    let graph = place::graph();
    let mut unreadable = None;
    if let Some(texts) = read_index_stages(root)? {
        match texts.union() {
            Ok(union) => {
                let base_known = union.base_unreadable.is_none();
                return Ok(Combined { source: Source::Index, union, base_known });
            }
            Err(side) => unreadable = Some(side),
        }
    }
    // Nobody corrects a newer schema by hand.
    let newer = unreadable.as_ref().is_some_and(|side| side.newer_version.is_some());
    let markers = if newer { None } else { read_marker_sides(root)? };
    if let Some(texts) = &markers {
        match texts.union() {
            Ok(union) => {
                refuse_errors(graph, &union)?;
                let base_known = texts.base.is_some() && union.base_unreadable.is_none();
                return Ok(Combined { source: Source::Markers, union, base_known });
            }
            Err(side) => unreadable = unreadable.or(Some(side)),
        }
    }
    Err(LessonsError::other(match unreadable {
        None => format!(
            "Nothing to resolve: {graph} is not in a merge conflict (no unmerged git entry and no conflict \
             markers)."
        ),
        Some(side) => {
            format!("Cannot resolve: {}{}", describe_unreadable_side(graph, &side), next_step(graph, &side, markers.is_some()))
        }
    }))
}

/// What to do about a side that cannot be read. For a newer schema its description says it.
fn next_step(graph: &str, side: &UnreadableSide, has_markers: bool) -> String {
    if side.newer_version.is_some() {
        String::new()
    } else if has_markers {
        format!(
            " Fix it in {graph} (its conflict markers hold both sides), then run `{ME} resolve` \
             again."
        )
    } else {
        " Fix that side by hand, keeping the lessons from both branches.".into()
    }
}

/// Sides rebuilt from markers mix both branches, since Git has merged what did not clash. Their own errors
/// cannot tell what the combination broke, and saving removes the markers, the only record of both.
fn refuse_errors(graph: &str, union: &MergedSides) -> Result<()> {
    let report = validate_graph(&union.merged, None);
    let codes = distinct_codes(report.findings.iter().filter(|finding| finding.is_error()));
    if codes.is_empty() {
        return Ok(());
    }
    Err(LessonsError::other(format!(
        "Cannot resolve from the conflict markers: combining the two sides rebuilt from them gives errors ({}), and \
         the markers mix both branches, so the result cannot be trusted. Fix {graph} by hand, keeping the \
         lessons from both branches, then run `{ME} validate`.",
        codes.join(", ")
    )))
}

/// The graph in the file when it holds the result of the merge, perhaps corrected since.
fn already_resolved(root: &str, union: &MergedSides) -> Option<Graph> {
    let text = fs::read_text(&graph_file_path(root)).unwrap_or_default();
    parse_graph_text(&text).ok().map(|(graph, _)| graph).filter(|graph| !misses_merge_result(union, graph))
}

fn summary(root: &str, combined: Combined, kept: Option<Graph>) -> Resolved {
    let Combined { source, union, base_known } = combined;
    let (ours, theirs) = (&union.lesson_ids.ours, &union.lesson_ids.theirs);
    let only = |side: &[String], other: &[String]| side.iter().filter(|id| !other.contains(id)).count();
    Resolved {
        source,
        lesson_count: kept.as_ref().unwrap_or(&union.merged).lessons.len(),
        only_ours: only(ours, theirs),
        only_theirs: only(theirs, ours),
        base_known,
        next_step: git_operation(root),
        already_resolved: kept.is_some(),
        introduced: if kept.is_some() { Vec::new() } else { union.introduced },
    }
}
