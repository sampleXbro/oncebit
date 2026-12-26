//! `lessons prune`: drops what no active lesson needs, and the triggers of a lesson that are too many.
//! Without `--apply` it only tells what it would do.
use super::{Call, counted};
use crate::cli::flags::{is_on, positive};
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, number::num};
use crate::lessons::capture::prune::{
    LessonTrim, PruneOptions, PrunePlan, apply_prune_to_graph, is_empty_prune_plan, plan_prune,
};
use crate::lessons::error::Result;
use crate::lessons::git::project_files::list_project_files;
use crate::lessons::graph::{mutate::mutate_graph, store::try_load_graph};

pub fn run(call: &Call) -> Result<Outcome> {
    let cap = match positive(call.flags, "cap") {
        Ok(cap) => cap,
        Err(message) => return Ok(Outcome::failed(2, message, data(&PrunePlan::default(), 0.0, false))),
    };
    let files = list_project_files(call.root);
    let options = PruneOptions { cap: cap.map(|cap| cap as usize), files: files.as_ref(), ..PruneOptions::default() };
    let applied = is_on(call.flags, "apply");
    let mut plan = plan_prune(&try_load_graph(call.root)?.unwrap_or_default(), &options);
    if applied && !is_empty_prune_plan(&plan) {
        plan = mutate_graph(call.root, None, |graph| {
            let plan = plan_prune(graph, &options);
            apply_prune_to_graph(graph, &plan);
            Ok(plan)
        })?;
    }
    // The cap as typed; the plan holds the largest one it can count to.
    let cap = cap.unwrap_or(plan.cap as f64);
    Ok(Outcome::ok(data(&plan, cap, applied), lines(&plan, &num(cap), applied)))
}

fn data(plan: &PrunePlan, cap: f64, applied: bool) -> Json {
    let row = |trim: &LessonTrim| Json::object([
        ("id", Some(Json::from(trim.id.as_str()))),
        ("removedCount", Some(Json::from(trim.removed_triggers.len()))),
        ("keptCount", Some(Json::from(trim.kept_count))),
    ]);
    let rows = |trims: &[LessonTrim]| Some(Json::Arr(trims.iter().map(row).collect()));
    Json::object([
        ("applied", Some(Json::from(applied))),
        ("cap", Some(Json::from(cap))),
        ("removedTriggerIds", Some(Json::strings(&plan.removed_trigger_ids))),
        ("removedTopicIds", Some(Json::strings(&plan.removed_topic_ids))),
        ("trimmedLessons", rows(&plan.trimmed_lessons)),
        ("removedDeadGlobs", rows(&plan.removed_dead_globs)),
        ("unreachableLessons", Some(Json::strings(&plan.unreachable_lessons))),
    ])
}

fn lines(plan: &PrunePlan, cap: &str, applied: bool) -> Vec<Line> {
    let mut lines = Vec::new();
    if is_empty_prune_plan(plan) {
        lines.push(Line::Success(format!("Lessons graph already lean (cap {cap}) — nothing to prune.")));
    } else {
        lines.push(Line::Success(format!(
            "{}: {} detached, {} removed, {} removed, {} trimmed (cap {cap}).",
            if applied { "Pruned" } else { "Would prune" },
            counted(plan.removed_dead_globs.len(), "dead glob"),
            counted(plan.removed_trigger_ids.len(), "dead trigger"),
            counted(plan.removed_topic_ids.len(), "orphan topic"),
            counted(plan.trimmed_lessons.len(), "over-cap lesson")
        )));
        for (what, trims) in [("trim", &plan.trimmed_lessons), ("dead-glob", &plan.removed_dead_globs)] {
            lines.extend(trims.iter().map(|trim| {
                Line::Info(format!("  {what} {}: -{} → {} kept", trim.id, trim.removed_triggers.len(), trim.kept_count))
            }));
        }
    }
    let stranded = &plan.unreachable_lessons;
    if !stranded.is_empty() {
        lines.push(Line::Warn(format!(
            "{} unreachable (every trigger is a dead glob) — left intact to avoid stranding; re-point a trigger or \
             deprecate: {}",
            counted(stranded.len(), "lesson"),
            stranded.join(", ")
        )));
    }
    if !applied && !is_empty_prune_plan(plan) {
        lines.push(Line::Warn("Dry run — pass --apply to write. lessons.json is git-tracked, so prune is reversible.".into()));
    }
    lines
}
