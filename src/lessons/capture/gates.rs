//! Reasons to refuse a capture. Each one comes before anything is saved and says what to change.
use super::add::{AddInput, AddOptions, AddTriggers, Warning};
use super::helpers::MergedTriggers;
use super::trigger_health::{IneffectiveTrigger, ineffective_triggers};
use crate::js::{quote, text::trim};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{Graph, MAX_RULE_LENGTH, Topic, TriggerKind};
use crate::lessons::matching::command_breadth::is_broad_command_pattern;
use crate::lessons::text::rule_line::code_point_length;

/// The trimmed rule. A very long one is a pasted log, not a rule, and would fill every recall.
pub fn assert_rule_shape(rule: &str) -> Result<&str> {
    let rule = trim(rule);
    match code_point_length(rule) {
        0 => Err(LessonsError::empty_rule()),
        length if length > MAX_RULE_LENGTH => Err(LessonsError::rule_too_long(length, MAX_RULE_LENGTH)),
        _ => Ok(rule),
    }
}

/// Creates a missing topic when that is allowed, and tells whether it did.
pub fn ensure_topic(graph: &mut Graph, topic: &str, options: &AddOptions) -> Result<bool> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if topic.is_empty() || !topic.chars().all(fits) {
        return Err(LessonsError::invalid_topic_id(topic));
    }
    if graph.topics.contains_key(topic) {
        return Ok(false);
    }
    if !options.allow_new_topic {
        return Err(LessonsError::unknown_topic(topic));
    }
    let summary = trim(options.topic_summary.unwrap_or_default());
    if summary.is_empty() {
        return Err(LessonsError::topic_summary_required(topic));
    }
    graph.topics.insert(topic, Topic { summary: summary.to_string() });
    Ok(true)
}

/// An always-on lesson comes with every task, so nothing has to match.
pub fn skips_trigger_gates(input: &AddInput, options: &AddOptions) -> bool {
    options.allow_no_trigger || input.always
}

/// Checks the patterns as they were passed. `own_count` is how many triggers the lesson has already.
pub fn assert_trigger_inputs(input: &AddInput, options: &AddOptions, own_count: usize) -> Result<()> {
    let AddTriggers { files, commands, keywords } = &input.triggers;
    let none = files.is_empty() && commands.is_empty() && keywords.is_empty() && own_count == 0;
    if none && !skips_trigger_gates(input, options) {
        return Err(LessonsError::no_trigger());
    }
    match commands.iter().find(|pattern| is_broad_command_pattern(pattern)) {
        Some(broad) if !options.allow_no_trigger => Err(LessonsError::broad_command_pattern(broad)),
        _ => Ok(()),
    }
}

/// Takes out command patterns that recall cannot run, so that the lesson is saved with its other
/// triggers. Returns them for a warning.
pub fn drop_dead_command_triggers(graph: &mut Graph, merged: &mut MergedTriggers, options: &AddOptions) -> Vec<IneffectiveTrigger> {
    if options.allow_no_trigger {
        return Vec::new();
    }
    let dropped = ineffective_triggers(graph, &merged.trigger_ids, TriggerKind::CommandPattern);
    let stays = |id: &String| dropped.iter().all(|trigger| trigger.id != *id);
    for id in merged.new_trigger_ids.iter().filter(|id| !stays(id)) {
        graph.triggers.remove(id);
    }
    merged.trigger_ids.retain(stays);
    merged.new_trigger_ids.retain(stays);
    dropped
}

pub fn dead_command_warning(trigger: &IneffectiveTrigger) -> Warning {
    let message = format!("Dropped command trigger {} (not saved): {}.", quote(&trigger.pattern), trigger.reason);
    Warning { code: "DEAD_COMMAND_PATTERN", message }
}

/// Refuses a lesson that no file and no command would ever recall. `trigger_ids` are all it will have,
/// without the `dropped` ones.
pub fn assert_recallable(graph: &Graph, trigger_ids: &[String], dropped: &[IneffectiveTrigger]) -> Result<()> {
    let dead = ineffective_triggers(graph, trigger_ids, TriggerKind::Keyword);
    if dead.len() < trigger_ids.len() {
        return Ok(());
    }
    let line = |t: &IneffectiveTrigger| format!("  • {} \"{}\" — {}", t.kind.name(), t.pattern, t.reason);
    let lines: Vec<String> = dropped.iter().chain(&dead).map(line).collect();
    Err(LessonsError::capture("UNRECALLABLE_LESSON", format!(
        "This capture would create a lesson with no effective trigger — every trigger is dead on the mandatory --file/--cmd \
         recall path, so the lesson could never be recalled there:\n{}\nFix: add a precise --trigger-file <glob> (preferred) \
         or a valid --trigger-cmd <regex>; for a keyword, drop the stopwords (e.g. \"state art\" not \"state of the art\").",
        lines.join("\n")
    )))
}
