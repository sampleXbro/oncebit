//! Lessons that were replaced by one that now leaves recall itself.
use crate::lessons::graph::{Graph, Status};
use std::collections::HashMap;

/// Settles every lesson that leads to the retired one, directly or over others, so that none ends at a
/// lesson that is gone: it follows to the successor, or without one it retires too.
pub fn settle_lineage(graph: &mut Graph, retired_id: &str, successor_id: Option<&str>) {
    for id in lineage_of(graph, retired_id, successor_id) {
        let Some(lesson) = graph.lessons.get_mut(&id) else { continue };
        match successor_id {
            Some(successor) => lesson.superseded_by = Some(successor.to_string()),
            // The old replacement stays as history.
            None => lesson.status = Status::Deprecated,
        }
    }
}

/// Without the successor, which would else point at itself.
fn lineage_of(graph: &Graph, retired_id: &str, successor_id: Option<&str>) -> Vec<String> {
    let mut replaced: HashMap<&str, Vec<&str>> = HashMap::new();
    for (id, lesson) in graph.lessons.iter().filter(|(_, lesson)| lesson.status == Status::Superseded) {
        if let Some(next) = &lesson.superseded_by {
            replaced.entry(next).or_default().push(id);
        }
    }
    let mut lineage = Vec::new();
    let mut open = vec![retired_id];
    while let Some(id) = open.pop() {
        // Taken out, so a circle ends.
        for child in replaced.remove(id).unwrap_or_default() {
            if child != retired_id && Some(child) != successor_id {
                lineage.push(child.to_string());
                open.push(child);
            }
        }
    }
    lineage
}
