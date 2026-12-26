//! Folds a duplicate into the lesson that stays.
use super::lineage::settle_lineage;
use crate::lessons::capture::helpers::union;
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{Graph, Lesson, Status, mutate::mutate_graph};

/// Gives the keeper everything the loser is found by, then retires the loser. Only retiring it would lose
/// the actions that no trigger of the keeper matches. `retries` limits how long to wait for other writers.
pub fn merge(root: &str, loser: &str, keeper: &str, retries: Option<usize>) -> Result<()> {
    mutate_graph(root, retries, |graph| merge_into(graph, loser, keeper))
}

fn merge_into(graph: &mut Graph, loser_id: &str, keeper_id: &str) -> Result<()> {
    if loser_id == keeper_id {
        return Err(LessonsError::self_merge(loser_id));
    }
    let find = |id| graph.lessons.get(id).cloned().ok_or_else(|| LessonsError::unknown_lesson_quoted(id));
    let (loser, keeper) = (find(loser_id)?, find(keeper_id)?);
    if !keeper.is_active() {
        return Err(LessonsError::inactive_keeper(keeper_id, keeper.status.name()));
    }
    if !loser.is_active() {
        return Err(LessonsError::inactive_loser(loser_id, loser.status.name()));
    }
    settle_lineage(graph, loser_id, Some(keeper_id));
    graph.lessons.insert(keeper_id, Lesson {
        triggers: union(&keeper.triggers, &loser.triggers),
        topics: union(&keeper.topics, &loser.topics),
        evidence: union(&keeper.evidence, &loser.evidence),
        created_at: keeper.created_at.min(loser.created_at.clone()),
        rationale: keeper.rationale.or_else(|| loser.rationale.clone()),
        always: keeper.always || loser.always,
        ..keeper
    });
    graph.lessons.insert(loser_id, Lesson {
        status: Status::Superseded,
        superseded_by: Some(keeper_id.to_string()),
        ..loser
    });
    Ok(())
}
