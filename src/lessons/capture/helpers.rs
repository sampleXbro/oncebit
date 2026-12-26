//! Finds, merges and names the records of a capture.
use super::add::{AddInput, AddTriggers};
use crate::js::{sha1::sha1_hex, text::slice};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::glob::{breadth::is_catch_all_glob, project::project_relative_glob};
use crate::lessons::graph::{Graph, Lesson, Trigger, TriggerKind};
use crate::lessons::text::{rule_key::{loose_rule_key, normalize_rule}, terms::words};
use crate::sys::path::to_slash;
use std::collections::HashMap;

/// `base`, then every item of `extra` that is new.
pub fn union(base: &[String], extra: &[String]) -> Vec<String> {
    let mut all = base.to_vec();
    for item in extra {
        if !all.contains(item) {
            all.push(item.clone());
        }
    }
    all
}

/// The lesson with what a repeated capture brings. The first rationale stays.
pub fn upsert_lesson(before: &Lesson, input: &AddInput, trigger_ids: &[String]) -> Lesson {
    Lesson {
        rationale: before.rationale.clone().or_else(|| input.rationale.clone()),
        topics: union(&before.topics, std::slice::from_ref(&input.topic)),
        triggers: union(&before.triggers, trigger_ids),
        evidence: union(&before.evidence, &input.evidence),
        always: before.always || input.always,
        ..before.clone()
    }
}

/// What a repeated capture changed, always in this order.
pub fn describe_upsert(before: &Lesson, after: &Lesson) -> Vec<String> {
    let added = |before: &[String], after: &[String]| -> Vec<String> {
        after.iter().filter(|item| !before.contains(item)).cloned().collect()
    };
    let line = |what: &str, items: &[String]| (!items.is_empty()).then(|| format!("{what}: {}", items.join(", ")));
    let triggers = added(&before.triggers, &after.triggers);
    let changes = [
        (after.always && !before.always).then(|| "scope set to always".to_string()),
        line("topic added", &added(&before.topics, &after.topics)),
        line(if triggers.len() == 1 { "trigger attached" } else { "triggers attached" }, &triggers),
        line("evidence added", &added(&before.evidence, &after.evidence)),
        (after.rationale.is_some() && before.rationale.is_none()).then(|| "rationale added".to_string()),
    ];
    changes.into_iter().flatten().collect()
}

/// The active lesson with this rule. A retired one does not count: recall never shows it, so the rule
/// must become a new lesson.
pub fn find_existing_lesson_by_rule<'g>(graph: &'g Graph, rule_key: &str) -> Option<(&'g str, &'g Lesson)> {
    let wanted = loose_rule_key(rule_key);
    let is_same = |lesson: &Lesson| loose_rule_key(&normalize_rule(&lesson.rule)) == wanted;
    graph.lessons.iter().find(|(_, lesson)| lesson.is_active() && is_same(lesson))
}

/// The triggers of a capture. `new_trigger_ids` are the ones that the graph did not have.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MergedTriggers {
    pub trigger_ids: Vec<String>,
    pub new_trigger_ids: Vec<String>,
}

/// Finds the record of each pattern, or creates it. With a project folder a glob for every file is
/// refused, unless it is one of the `own_ids` that the lesson has already.
pub fn merge_triggers(graph: &mut Graph, wanted: &AddTriggers, root: Option<&str>, own_ids: &[String]) -> Result<MergedTriggers> {
    let requested = requested_triggers(wanted, root)?;
    let mut known: HashMap<String, String> =
        graph.triggers.iter().map(|(id, trigger)| (trigger.key(), id.to_string())).collect();
    let mut merged = MergedTriggers::default();
    for trigger in requested {
        let key = trigger.key();
        let existing = known.get(&key);
        let is_own = existing.is_some_and(|id| own_ids.contains(id));
        if root.is_some() && trigger.kind == TriggerKind::FileGlob && !is_own && is_catch_all_glob(&trigger.pattern) {
            return Err(LessonsError::catch_all_glob(&trigger.pattern));
        }
        if let Some(id) = existing {
            if !merged.trigger_ids.contains(id) {
                merged.trigger_ids.push(id.clone());
            }
            continue;
        }
        let id = make_trigger_id(&trigger);
        graph.triggers.insert(id.as_str(), trigger);
        known.insert(key, id.clone());
        merged.trigger_ids.push(id.clone());
        merged.new_trigger_ids.push(id);
    }
    Ok(merged)
}

/// Recall compares project-relative paths with `/`, so globs are saved like that.
fn requested_triggers(wanted: &AddTriggers, root: Option<&str>) -> Result<Vec<Trigger>> {
    let mut requested = Vec::new();
    for glob in &wanted.files {
        let pattern = root.map_or_else(|| Ok(to_slash(glob)), |root| project_relative_glob(glob, root))?;
        requested.push(Trigger { kind: TriggerKind::FileGlob, pattern });
    }
    for (kind, patterns) in [(TriggerKind::CommandPattern, &wanted.commands), (TriggerKind::Keyword, &wanted.keywords)] {
        requested.extend(patterns.iter().map(|pattern| Trigger { kind, pattern: pattern.clone() }));
    }
    Ok(requested)
}

pub fn make_trigger_id(trigger: &Trigger) -> String {
    let prefix = match trigger.kind {
        TriggerKind::FileGlob => "glob",
        TriggerKind::CommandPattern => "cmd",
        TriggerKind::Keyword => "kw",
    };
    format!("t-{prefix}-{}", short_hash(&trigger.key()))
}

fn short_hash(text: &str) -> String {
    slice(&sha1_hex(text.as_bytes()), 0, 8)
}

/// The topic and the first words of the rule, with a number when that id is taken.
pub fn make_lesson_id(graph: &Graph, topic: &str, rule_key: &str) -> String {
    let slug = rule_to_slug(rule_key);
    let base = format!("{topic}-{}", if slug.is_empty() { short_hash(rule_key) } else { slug });
    let mut id = base.clone();
    let mut number = 2;
    while graph.lessons.contains_key(&id) {
        id = format!("{base}-{number}");
        number += 1;
    }
    id
}

fn rule_to_slug(rule_key: &str) -> String {
    let words: Vec<&str> = words(rule_key).take(5).collect();
    slice(&words.join("-"), 0, 40).trim_end_matches('-').to_string()
}
