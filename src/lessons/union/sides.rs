//! The texts of the two branches and their common ancestor, combined into one graph. The merge driver and
//! `lessons resolve` share this, so both combine and explain the same way.
use super::graph::{merge_graphs, rename_id_collisions};
use crate::js::{Json, number::num, parse_json_checked, text};
use crate::lessons::graph::paths::LESSONS_GRAPH_PATH;
use crate::lessons::graph::{CURRENT_GRAPH_VERSION, Graph, parse_graph, serialize_graph};
use crate::lessons::validate::validate_graph;
use std::collections::HashSet;

const HALF_PAIR: &str = "half of a Unicode pair, such as \\ud83d, which oncebit cannot keep";

/// Why a text is no graph.
#[derive(Clone, Debug, PartialEq)]
pub struct Unreadable {
    pub detail: String,
    /// Set for a graph of a newer schema: that needs an update, not a correction.
    pub newer_version: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Ours,
    Theirs,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnreadableSide {
    pub side: Side,
    pub detail: String,
    pub newer_version: Option<f64>,
}

/// The ids of a side after lessons with the same id got different ones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonIds {
    pub ours: Vec<String>,
    pub theirs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MergedSides {
    pub merged: Graph,
    /// The graph of this branch, as it was before the merge.
    pub ours: Graph,
    pub lesson_ids: LessonIds,
    /// Errors of the merged graph that neither side had.
    pub introduced: Vec<String>,
    /// Why the ancestor was read as an empty graph, although it has a text.
    pub base_unreadable: Option<String>,
}

/// The graph in a text, and whether half of a Unicode pair in it was lost. Such a graph must not be written.
pub fn parse_graph_text(source: &str) -> Result<(Graph, bool), Unreadable> {
    let unreadable = |detail: String| Unreadable { detail, newer_version: None };
    let (value, lossy) = parse_json_checked(text::strip_bom(source)).map_err(unreadable)?;
    if let Some(version) = value.get("version").and_then(Json::as_num) {
        if version > f64::from(CURRENT_GRAPH_VERSION) {
            return Err(Unreadable { detail: format!("schema version {}", num(version)), newer_version: Some(version) });
        }
    }
    let graph = parse_graph(&value).map_err(|issues| unreadable(issues.to_string()))?;
    Ok((graph, lossy))
}

/// `None` is a file that this version does not have, which counts as an empty graph. An unreadable ancestor counts as
/// empty too: then nobody can see what a branch deleted, and `base_unreadable` says why.
pub fn union_graph_texts(base: Option<&str>, ours: Option<&str>, theirs: Option<&str>) -> Result<MergedSides, UnreadableSide> {
    let read = |side: Side, source: Option<&str>| match source.map(parse_graph_text) {
        None => Ok(absent()),
        Some(Ok((graph, false))) => Ok(graph),
        Some(Ok((_, true))) => Err(UnreadableSide { side, detail: HALF_PAIR.into(), newer_version: None }),
        Some(Err(Unreadable { detail, newer_version })) => Err(UnreadableSide { side, detail, newer_version }),
    };
    let (ours, theirs) = (read(Side::Ours, ours)?, read(Side::Theirs, theirs)?);
    // Git gives a blank ancestor when both branches created the file.
    let (base, base_unreadable) = match base.filter(|source| !text::trim(source).is_empty()).map(parse_graph_text) {
        None => (absent(), None),
        // The ancestor is only compared, so a lost half does no harm.
        Some(Ok((graph, _))) => (graph, None),
        Some(Err(failure)) => (absent(), Some(failure.detail)),
    };
    let merged = merge_graphs(&base, &ours, &theirs);
    let mut known: HashSet<String> = [errors(&ours), errors(&theirs)].into_iter().flatten().collect();
    let mut introduced = errors(&merged);
    introduced.retain(|error| known.insert(error.clone()));
    let [ours_ids, theirs_ids] = rename_id_collisions(&base.lessons, &ours.lessons, &theirs.lessons)
        .map(|lessons| lessons.keys().map(str::to_string).collect());
    let lesson_ids = LessonIds { ours: ours_ids, theirs: theirs_ids };
    Ok(MergedSides { merged, ours, lesson_ids, introduced, base_unreadable })
}

fn absent() -> Graph {
    Graph { version: 1, ..Graph::default() }
}

fn errors(graph: &Graph) -> Vec<String> {
    let findings = validate_graph(graph, None).findings;
    findings.iter().filter(|finding| finding.is_error()).map(|finding| format!("{}: {}", finding.code, finding.message)).collect()
}

/// Whether `graph`, the file that should hold the result of the merge, does not hold it. Either a merged lesson is
/// missing, or the file is still the one of this branch although the merge changed it, which is what Git leaves when the
/// driver could not start. A result that was corrected afterwards has every lesson and is no longer this branch.
pub fn misses_merge_result(union: &MergedSides, graph: &Graph) -> bool {
    if union.merged.lessons.keys().any(|id| !graph.lessons.contains_key(id)) {
        return true;
    }
    let ours = serialize_graph(&union.ours);
    serialize_graph(graph) == ours && serialize_graph(&union.merged) != ours
}

/// One sentence for the caller to print; `detail` is `MergedSides::base_unreadable`.
pub fn describe_unreadable_base(detail: &str) -> String {
    format!(
        "The common ancestor of {LESSONS_GRAPH_PATH} could not be read ({detail}), so it was treated as empty. Both branches \
         were combined and no lesson was lost, but a trigger or topic that one branch deleted may be back. Check with \
         `oncebit lessons validate`."
    )
}

/// One sentence with the file, the side and the reason.
pub fn describe_unreadable_side(failure: &UnreadableSide) -> String {
    let branch = match failure.side {
        Side::Ours => "this branch",
        Side::Theirs => "the incoming branch",
    };
    let place = format!("{LESSONS_GRAPH_PATH} on {branch}");
    match failure.newer_version {
        Some(version) => format!(
            "{place} uses lessons schema version {}, newer than this oncebit supports ({CURRENT_GRAPH_VERSION}). Upgrade \
             oncebit, then run `oncebit lessons resolve`.",
            num(version)
        ),
        None => format!(
            "{place} is not a valid lessons graph ({}), so the two sides cannot be combined automatically.",
            failure.detail
        ),
    }
}
