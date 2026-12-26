//! Takes one trigger from a lesson. The lesson keeps its id and its date.
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{Graph, Lesson, mutate::mutate_graph};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Untriggered {
    /// No other lesson had the trigger, so its record is gone too.
    pub removed_trigger_node: bool,
    /// How many triggers the lesson still has.
    pub remaining_trigger_count: usize,
}

pub fn untrigger(root: &str, lesson_id: &str, trigger_id: &str) -> Result<Untriggered> {
    mutate_graph(root, None, |graph| untrigger_lesson(graph, lesson_id, trigger_id))
}

/// Refuses to take the last trigger while recall needs one.
pub fn untrigger_lesson(graph: &mut Graph, lesson_id: &str, trigger_id: &str) -> Result<Untriggered> {
    let has_trigger = |lesson: &Lesson| lesson.triggers.iter().any(|id| id == trigger_id);
    let lesson = graph.lessons.get_mut(lesson_id).ok_or_else(|| LessonsError::unknown_lesson(lesson_id))?;
    if !has_trigger(lesson) {
        return Err(LessonsError::trigger_not_attached(lesson_id, trigger_id));
    }
    if lesson.is_active() && !lesson.always && lesson.triggers.len() == 1 {
        return Err(LessonsError::last_trigger(lesson_id));
    }
    lesson.triggers.retain(|id| id != trigger_id);
    let remaining_trigger_count = lesson.triggers.len();
    let removed_trigger_node = !graph.lessons.values().any(has_trigger);
    if removed_trigger_node {
        graph.triggers.remove(trigger_id);
    }
    Ok(Untriggered { removed_trigger_node, remaining_trigger_count })
}
