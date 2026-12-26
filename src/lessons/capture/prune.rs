//! Finds what recall does not need, and takes it out of a graph in memory.
use super::guardrails::MAX_RECOMMENDED_TRIGGERS;
use crate::js::text;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::graph::Graph;
use crate::lessons::validate::liveness::file_glob_liveness;
use std::collections::{HashMap, HashSet};

/// Triggers that one lesson loses.
#[derive(Clone, Debug, PartialEq)]
pub struct LessonTrim {
    pub id: String,
    pub removed_triggers: Vec<String>,
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrunePlan {
    /// No active lesson keeps them.
    pub removed_trigger_ids: Vec<String>,
    /// No lesson at all has them.
    pub removed_topic_ids: Vec<String>,
    /// Active lessons that had more triggers than `cap`.
    pub trimmed_lessons: Vec<LessonTrim>,
    /// Active lessons that lose globs of files that are gone and keep another trigger.
    pub removed_dead_globs: Vec<LessonTrim>,
    /// Active lessons with nothing but such globs. They are only reported, or nobody would mend them.
    pub unreachable_lessons: Vec<String>,
    pub cap: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct PruneOptions<'a> {
    /// The most triggers that a lesson keeps, at least one. `MAX_RECOMMENDED_TRIGGERS` when not set.
    pub cap: Option<usize>,
    /// The files on disk. Without them no glob is dead.
    pub files: Option<&'a ProjectFiles>,
    /// Off for a cleanup that only takes what can never fire.
    pub trim_over_cap: bool,
}

impl Default for PruneOptions<'_> {
    fn default() -> Self {
        Self { cap: None, files: None, trim_over_cap: true }
    }
}

/// An active lesson and the triggers that it keeps.
type Kept<'g> = (&'g str, Vec<&'g str>);

/// Only looks. `apply_prune_to_graph` makes the changes.
pub fn plan_prune(graph: &Graph, options: &PruneOptions) -> PrunePlan {
    let mut plan = PrunePlan { cap: options.cap.unwrap_or(MAX_RECOMMENDED_TRIGGERS).max(1), ..PrunePlan::default() };
    let active = graph.lessons.iter().filter(|(_, lesson)| lesson.is_active());
    let mut kept: Vec<Kept> = active.map(|(id, lesson)| (id, lesson.triggers.iter().map(String::as_str).collect())).collect();
    if options.trim_over_cap {
        plan.trimmed_lessons = trim_over_cap(&mut kept, plan.cap);
    }
    if let Some(files) = options.files {
        detach_dead_globs(&mut kept, &file_glob_liveness(graph, files, None).dead, &mut plan);
    }
    plan.removed_trigger_ids = unused(graph.triggers.keys(), kept.into_iter().flat_map(|(_, ids)| ids));
    let topics = graph.lessons.values().flat_map(|lesson| &lesson.topics);
    plan.removed_topic_ids = unused(graph.topics.keys(), topics.map(String::as_str));
    plan
}

/// Drops the triggers that most lessons share, because they say least about this one.
fn trim_over_cap(kept: &mut [Kept], cap: usize) -> Vec<LessonTrim> {
    let mut fanout: HashMap<&str, usize> = HashMap::new();
    for id in kept.iter().flat_map(|(_, ids)| ids) {
        *fanout.entry(id).or_default() += 1;
    }
    let mut trims = Vec::new();
    for (lesson, ids) in kept.iter_mut().filter(|(_, ids)| ids.len() > cap) {
        let mut ordered = ids.clone();
        ordered.sort_by(|a, b| fanout.get(a).cmp(&fanout.get(b)).then_with(|| text::cmp(a, b)));
        let mut removed = ordered.split_off(cap);
        removed.dedup();
        trims.push(take_out(lesson, ids, &removed));
    }
    trims
}

fn detach_dead_globs(kept: &mut [Kept], dead: &HashSet<&str>, plan: &mut PrunePlan) {
    for (lesson, ids) in kept {
        let gone: Vec<&str> = ids.iter().copied().filter(|id| dead.contains(id)).collect();
        if gone.is_empty() {
            continue;
        }
        if gone.len() < ids.len() {
            plan.removed_dead_globs.push(take_out(lesson, ids, &gone));
        } else {
            plan.unreachable_lessons.push(lesson.to_string());
        }
    }
    text::sort(&mut plan.unreachable_lessons);
}

fn take_out(lesson: &str, ids: &mut Vec<&str>, removed: &[&str]) -> LessonTrim {
    let drop: HashSet<&str> = removed.iter().copied().collect();
    ids.retain(|id| !drop.contains(id));
    let removed_triggers = removed.iter().map(|id| id.to_string()).collect();
    LessonTrim { id: lesson.to_string(), removed_triggers, kept_count: ids.len() }
}

fn unused<'g>(ids: impl Iterator<Item = &'g str>, used: impl Iterator<Item = &'g str>) -> Vec<String> {
    let used: HashSet<&str> = used.collect();
    let mut unused: Vec<String> = ids.filter(|id| !used.contains(id)).map(str::to_string).collect();
    text::sort(&mut unused);
    unused
}

/// Skips what the graph does not have any more.
pub fn apply_prune_to_graph(graph: &mut Graph, plan: &PrunePlan) {
    for trim in plan.trimmed_lessons.iter().chain(&plan.removed_dead_globs) {
        if let Some(lesson) = graph.lessons.get_mut(&trim.id) {
            let removed: HashSet<&String> = trim.removed_triggers.iter().collect();
            lesson.triggers.retain(|id| !removed.contains(id));
        }
    }
    let gone: HashSet<&str> = plan.removed_trigger_ids.iter().map(String::as_str).collect();
    // Retired lessons lose them too, so that no reference is left without a record.
    for (_, lesson) in graph.lessons.iter_mut() {
        lesson.triggers.retain(|id| !gone.contains(id.as_str()));
    }
    graph.triggers.retain(|id, _| !gone.contains(id));
    let gone: HashSet<&str> = plan.removed_topic_ids.iter().map(String::as_str).collect();
    graph.topics.retain(|id, _| !gone.contains(id));
}

/// Whether nothing would change. Unreachable lessons are only reported.
pub fn is_empty_prune_plan(plan: &PrunePlan) -> bool {
    let nothing_unused = plan.removed_trigger_ids.is_empty() && plan.removed_topic_ids.is_empty();
    nothing_unused && plan.trimmed_lessons.is_empty() && plan.removed_dead_globs.is_empty()
}
