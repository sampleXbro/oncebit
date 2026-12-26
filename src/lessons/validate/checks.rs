//! Whether the records of a graph fit together.
use crate::lessons::finding::Finding;
use crate::lessons::graph::{Graph, Status};
use std::collections::{HashMap, HashSet};

/// A broken file may hold millions of wrong references, each a few bytes long. Their messages would fill the memory.
const MAX_LISTED_REFS: usize = 10_000;

/// Lists the first wrong references and counts the others.
struct WrongRefs<'f> {
    findings: &'f mut Vec<Finding>,
    count: usize,
}

impl<'f> WrongRefs<'f> {
    fn new(findings: &'f mut Vec<Finding>) -> Self {
        Self { findings, count: 0 }
    }

    fn add(&mut self, finding: impl FnOnce() -> Finding) {
        self.count += 1;
        if self.count <= MAX_LISTED_REFS {
            self.findings.push(finding());
        }
    }

    fn finish(self) {
        if let Some(more) = self.count.checked_sub(MAX_LISTED_REFS).filter(|more| *more > 0) {
            self.findings.push(Finding::error("TOO_MANY_WRONG_REFS", format!("{more} more wrong references are not listed.")));
        }
    }
}

pub fn dangling_refs(graph: &Graph, findings: &mut Vec<Finding>) {
    let mut refs = WrongRefs::new(findings);
    for (id, lesson) in graph.lessons.iter() {
        for topic in lesson.topics.iter().filter(|topic| !graph.topics.contains_key(topic)) {
            refs.add(|| {
                let message = format!("Lesson \"{id}\" references unknown topic \"{topic}\".");
                Finding::error("DANGLING_TOPIC", message).lesson(id).topic(topic)
            });
        }
        for trigger in lesson.triggers.iter().filter(|trigger| !graph.triggers.contains_key(trigger)) {
            refs.add(|| {
                let message = format!("Lesson \"{id}\" references unknown trigger \"{trigger}\".");
                Finding::error("DANGLING_TRIGGER", message).lesson(id).trigger(trigger)
            });
        }
        if let Some(next) = lesson.superseded_by.as_ref().filter(|next| !graph.lessons.contains_key(next)) {
            refs.add(|| {
                let message = format!("Lesson \"{id}\" supersededBy unknown lesson \"{next}\".");
                Finding::error("DANGLING_SUPERSEDER", message).lesson(id)
            });
        }
    }
    refs.finish();
}

/// A repeated reference counts twice in the ranking. Only an edit by hand can make one.
pub fn duplicate_refs(graph: &Graph, findings: &mut Vec<Finding>) {
    let mut refs = WrongRefs::new(findings);
    for (id, lesson) in graph.lessons.iter() {
        for topic in repeated(&lesson.topics) {
            refs.add(|| {
                let message = format!("Lesson \"{id}\" references topic \"{topic}\" more than once.");
                Finding::error("DUPLICATE_TOPIC_REF", message).lesson(id).topic(topic)
            });
        }
        for trigger in repeated(&lesson.triggers) {
            refs.add(|| {
                let message = format!("Lesson \"{id}\" references trigger \"{trigger}\" more than once.");
                Finding::error("DUPLICATE_TRIGGER_REF", message).lesson(id).trigger(trigger)
            });
        }
    }
    refs.finish();
}

/// Each id that stands more than once in the list, in the order of the second times.
fn repeated(ids: &[String]) -> impl Iterator<Item = &String> {
    let mut times: HashMap<&String, usize> = HashMap::new();
    ids.iter().filter(move |id| {
        let count = times.entry(id).or_default();
        *count += 1;
        *count == 2
    })
}

pub fn status(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, lesson) in graph.lessons.iter() {
        match (lesson.status, &lesson.superseded_by) {
            (Status::Superseded, None) => {
                let message = format!("Lesson \"{id}\" has status \"superseded\" but no supersededBy target.");
                findings.push(Finding::error("SUPERSEDED_WITHOUT_TARGET", message).lesson(id));
            }
            (Status::Active, Some(_)) => {
                let message = format!("Lesson \"{id}\" has status \"active\" but declares supersededBy.");
                findings.push(Finding::error("ACTIVE_WITH_SUPERSEDER", message).lesson(id));
            }
            _ => {}
        }
    }
}

/// A replaced lesson must lead to an active one, else recall loses what it said. A deprecated
/// lesson keeps its link only as history.
pub fn superseders(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, lesson) in graph.lessons.iter() {
        let Some(next) = lesson.superseded_by.as_deref() else { continue };
        if next == id {
            findings.push(Finding::error("SELF_SUPERSEDED", format!("Lesson \"{id}\" is superseded by itself.")).lesson(id));
            continue;
        }
        let Some(target) = graph.lessons.get(next).filter(|target| !target.is_active()) else { continue };
        if lesson.status == Status::Superseded {
            let message = format!(
                "Lesson \"{id}\" is superseded by \"{next}\", which is itself {} — the chain dead-ends with no live replacement.",
                target.status.name()
            );
            findings.push(Finding::error("INACTIVE_SUPERSEDER", message).lesson(id));
        }
    }
    let circles = in_circles(graph);
    for id in graph.lessons.keys().filter(|id| circles.contains(id)) {
        findings.push(Finding::error("SUPERSEDE_CYCLE", format!("Lesson \"{id}\" is part of a supersededBy cycle.")).lesson(id));
    }
}

/// The lessons that replace each other in a circle of two or more. Each lesson is visited once,
/// however long the chains are.
fn in_circles(graph: &Graph) -> HashSet<&str> {
    let mut visited = HashSet::new();
    let mut found = HashSet::new();
    for start in graph.lessons.keys() {
        let mut path = Vec::new();
        let mut next = Some(start);
        while let Some(id) = next {
            if !visited.insert(id) {
                let circle = path.iter().position(|seen| *seen == id).map_or(&path[..0], |at| &path[at..]);
                found.extend(circle.iter().filter(|_| circle.len() > 1));
                break;
            }
            path.push(id);
            next = graph.lessons.get(id).and_then(|lesson| lesson.superseded_by.as_deref());
        }
    }
    found
}

pub fn unreachable(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, lesson) in graph.lessons.iter() {
        if lesson.is_active() && !lesson.always && lesson.triggers.is_empty() {
            let message = format!("Active lesson \"{id}\" has no triggers and can never be recalled.");
            findings.push(Finding::warning("UNREACHABLE_LESSON", message).lesson(id));
        }
    }
}

pub fn orphans(graph: &Graph, findings: &mut Vec<Finding>) {
    let topics: HashSet<&str> = graph.lessons.values().flat_map(|lesson| &lesson.topics).map(String::as_str).collect();
    let triggers: HashSet<&str> = graph.lessons.values().flat_map(|lesson| &lesson.triggers).map(String::as_str).collect();
    for id in graph.topics.keys().filter(|id| !topics.contains(id)) {
        findings.push(Finding::warning("ORPHAN_TOPIC", format!("Topic \"{id}\" is not referenced by any lesson.")).topic(id));
    }
    for id in graph.triggers.keys().filter(|id| !triggers.contains(id)) {
        findings.push(Finding::warning("ORPHAN_TRIGGER", format!("Trigger \"{id}\" is not referenced by any lesson.")).trigger(id));
    }
}
