//! Retires one lesson.
use super::lineage::settle_lineage;
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{Status, mutate::mutate_graph};

/// Takes a lesson out of recall and returns its new status: `Superseded` when `superseded_by` replaces it,
/// else `Deprecated`. Lessons that it had replaced itself follow it.
pub fn deprecate(root: &str, id: &str, superseded_by: Option<&str>) -> Result<Status> {
    mutate_graph(root, None, |graph| {
        if !graph.lessons.contains_key(id) {
            return Err(LessonsError::unknown_lesson(id));
        }
        if let Some(next) = superseded_by.filter(|next| !graph.lessons.contains_key(next)) {
            return Err(LessonsError::unknown_superseder(next));
        }
        settle_lineage(graph, id, superseded_by);
        let status = if superseded_by.is_some() { Status::Superseded } else { Status::Deprecated };
        if let Some(lesson) = graph.lessons.get_mut(id) {
            lesson.status = status;
            // Without a new replacement the old one stays as history.
            lesson.superseded_by = superseded_by.map(str::to_string).or(lesson.superseded_by.take());
        }
        Ok(status)
    })
}
