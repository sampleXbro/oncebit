//! Records that are allowed one by one but spoil recall: twins, dead patterns, crowded triggers.
use crate::js::regex::syntax_error;
use crate::js::text::slice;
use crate::lessons::finding::Finding;
use crate::lessons::glob::unsafe_glob_finding;
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::matching::command::is_safe_regex_pattern;
use crate::lessons::ranking::signals::build_fanout;
use crate::lessons::text::rule_key::normalize_rule;
use std::collections::HashMap;

/// A trigger of more active lessons is crowded: the ranking has to choose among them.
const HIGH_FANOUT_THRESHOLD: usize = 10;

/// Recall shows about this many lessons. When more share all their triggers, it is chance which
/// ones an agent sees.
const TIED_TRIGGER_SET_THRESHOLD: usize = 5;

/// Ids with the same key, in the order in which the keys turn up.
fn group<'g>(items: impl Iterator<Item = (String, &'g str)>) -> Vec<(String, Vec<&'g str>)> {
    let mut place: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for (key, id) in items {
        let at = *place.entry(key).or_insert_with_key(|key| {
            groups.push((key.clone(), Vec::new()));
            groups.len() - 1
        });
        groups[at].1.push(id);
    }
    groups
}

/// Each of many twins would name all the others, and the messages would fill the memory.
const MAX_NAMED_TWINS: usize = 20;

/// One finding for each member of a group of twins, with the names of the others.
fn report_twins(groups: Vec<(String, Vec<&str>)>, mut report: impl FnMut(&str, &str, &str)) {
    for (key, mut ids) in groups.into_iter().filter(|(_, ids)| ids.len() > 1) {
        ids.sort_unstable();
        for id in &ids {
            let others: Vec<&str> = ids.iter().copied().filter(|other| other != id).take(MAX_NAMED_TWINS).collect();
            let more = ids.len() - 1 - others.len();
            let more = if more == 0 { String::new() } else { format!(" and {more} more") };
            report(id, &(others.join(", ") + &more), &key);
        }
    }
}

/// A retired copy is no duplicate: that is how merging two lessons repairs this finding.
pub fn duplicate_rules(graph: &Graph, findings: &mut Vec<Finding>) {
    let active = graph.lessons.iter().filter(|(_, lesson)| lesson.is_active());
    report_twins(group(active.map(|(id, lesson)| (normalize_rule(&lesson.rule), id))), |id, others, key| {
        let message = format!("Lesson \"{id}\" duplicates rule text of: {others} (normalized key: \"{}\").", slice(key, 0, 60));
        findings.push(Finding::error("DUPLICATE_RULE", message).lesson(id));
    });
}

/// Capture makes the id of a trigger from its kind and pattern, so only an edit by hand can make two.
pub fn duplicate_triggers(graph: &Graph, findings: &mut Vec<Finding>) {
    let triggers = graph.triggers.iter().map(|(id, trigger)| (trigger.key(), id));
    report_twins(group(triggers), |id, others, key| {
        let message = format!("Trigger \"{id}\" duplicates (kind, pattern) of: {others} (key: \"{key}\").");
        findings.push(Finding::error("DUPLICATE_TRIGGER", message).trigger(id));
    });
}

/// Patterns that recall skips. The messages must not show a pattern as `/…/`, because the MCP server
/// takes that for a path and hides it.
pub fn invalid_patterns(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, trigger) in graph.triggers.iter() {
        findings.extend(unsafe_glob_finding(id, trigger));
        if trigger.kind != TriggerKind::CommandPattern {
            continue;
        }
        let pattern = &trigger.pattern;
        if let Some(reason) = syntax_error(pattern) {
            let message = format!("Trigger \"{id}\" has an invalid command_pattern regex ({pattern}): {reason}.");
            findings.push(Finding::error("INVALID_TRIGGER_PATTERN", message).trigger(id));
        } else if !is_safe_regex_pattern(pattern) {
            let message = format!(
                "Trigger \"{id}\" has a command_pattern regex the linear matcher cannot run ({pattern}). It does not support \
                 backreferences (\\1, \\k<name>), lookarounds ((?=x), (?!x), (?<=x), (?<!x)), or patterns too large to run, such \
                 as (a{{1000}}){{10}}. Nested quantifiers such as (a+)+ are fine. Rewrite the pattern without the unsupported part."
            );
            findings.push(Finding::error("UNSAFE_TRIGGER_PATTERN", message).trigger(id));
        }
    }
}

/// Recall compares paths with forward slashes, so a glob with a backslash never matches.
pub fn backslash_globs(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, trigger) in graph.triggers.iter() {
        if trigger.kind == TriggerKind::FileGlob && trigger.pattern.contains('\\') {
            let message = format!(
                "Trigger \"{id}\" has a file_glob pattern with a backslash ({}); recall normalizes paths to forward slashes, \
                 so it never fires. Replace \\ with /.",
                trigger.pattern
            );
            findings.push(Finding::error("BACKSLASH_GLOB_PATTERN", message).trigger(id));
        }
    }
}

/// One finding for all crowded triggers. One for each would be noise in a large graph.
pub fn fanout(graph: &Graph, findings: &mut Vec<Finding>) {
    let lessons_of = build_fanout(graph);
    let crowded = lessons_of.values().filter(|n| **n > HIGH_FANOUT_THRESHOLD).count();
    if crowded > 0 {
        let most = lessons_of.values().max().copied().unwrap_or_default();
        let message = format!(
            "{crowded} trigger(s) each match more than {HIGH_FANOUT_THRESHOLD} active lessons (max {most}); recall returns the \
             ranked top by default — consider per-lesson trigger refinement to improve precision."
        );
        findings.push(Finding::warning("HIGH_FANOUT_TRIGGERS", message));
    }
}

pub fn tied_trigger_sets(graph: &Graph, findings: &mut Vec<Finding>) {
    let sets = graph.lessons.iter().filter(|(_, lesson)| lesson.is_active()).map(|(id, lesson)| {
        let mut triggers: Vec<&str> = lesson.triggers.iter().map(String::as_str).collect();
        triggers.sort_unstable();
        (triggers.join(","), id)
    });
    let mut tied = group(sets.filter(|(set, _)| !set.is_empty()));
    tied.retain(|(_, ids)| ids.len() > TIED_TRIGGER_SET_THRESHOLD);
    let affected: usize = tied.iter().map(|(_, ids)| ids.len()).sum();
    // The first of the largest ones.
    let Some((_, largest)) = tied.iter().rev().max_by_key(|(_, ids)| ids.len()) else { return };
    let message = format!(
        "{} trigger set(s) are each shared by more than {TIED_TRIGGER_SET_THRESHOLD} active lessons (largest {}, {affected} \
         lessons in total). Identical triggers score identically on specificity, so recall picks among them by weaker signals — \
         split the triggers so the lesson that matters for a given file can win.",
        tied.len(),
        largest.len()
    );
    let mut ids: Vec<String> = largest.iter().map(|id| id.to_string()).collect();
    ids.sort_unstable();
    findings.push(Finding::warning("TIED_TRIGGER_SETS", message).lessons(ids));
}
