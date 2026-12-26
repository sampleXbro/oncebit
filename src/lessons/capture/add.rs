//! Adds one lesson to a graph in memory.
use super::gates::{
    assert_recallable, assert_rule_shape, assert_trigger_inputs, dead_command_warning, drop_dead_command_triggers, ensure_topic,
    skips_trigger_gates,
};
use super::guardrails::inspect_captured_lesson;
use super::helpers::{
    describe_upsert, find_existing_lesson_by_rule, make_lesson_id, merge_triggers, union, upsert_lesson,
};
use super::near_duplicate::near_duplicate_warning;
use crate::lessons::error::Result;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::graph::{Graph, Lesson, Status};
use crate::lessons::text::rule_key::normalize_rule;
use crate::sys::env::today_iso;

/// The patterns that recall the lesson.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddTriggers {
    pub files: Vec<String>,
    pub commands: Vec<String>,
    pub keywords: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddInput {
    pub rule: String,
    pub topic: String,
    pub triggers: AddTriggers,
    pub evidence: Vec<String>,
    pub rationale: Option<String>,
    /// Today when not set. An old store brings its own date.
    pub created_at: Option<String>,
    /// For every task: such a lesson needs no trigger.
    pub always: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AddOptions<'a> {
    pub allow_new_topic: bool,
    /// Needed for a new topic.
    pub topic_summary: Option<&'a str>,
    /// Takes a lesson of an old store as it is, also when its triggers are missing or bad.
    pub allow_no_trigger: bool,
    /// The files on disk. With them a capture warns about globs that match no file or too many.
    pub files: Option<&'a ProjectFiles>,
    /// The project folder. With it file globs are made relative, and those outside are refused.
    pub root: Option<&'a str>,
    /// How often to try again while another program holds the lock. The usual number when not set.
    pub retries: Option<usize>,
}

/// Something the author should know about a lesson that was saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Warning {
    pub code: &'static str,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddResult {
    pub id: String,
    /// False when an active lesson had the rule already. That lesson then got what is new.
    pub is_new_lesson: bool,
    pub is_new_topic: bool,
    pub new_trigger_ids: Vec<String>,
    /// What the existing lesson got.
    pub changes: Vec<String>,
    pub warnings: Vec<Warning>,
}

/// Saves a rule, or adds to the active lesson that says the same. After a failure the graph is half
/// changed: throw it away.
pub fn add_into(graph: &mut Graph, input: &AddInput, options: &AddOptions) -> Result<AddResult> {
    let rule = assert_rule_shape(&input.rule)?;
    let rule_key = normalize_rule(rule);
    let existing = find_existing_lesson_by_rule(graph, &rule_key).map(|(id, lesson)| (id.to_string(), lesson.clone()));
    let is_new_topic = ensure_topic(graph, &input.topic, options)?;

    let own_ids = existing.as_ref().map_or(&[][..], |(_, lesson)| &lesson.triggers);
    assert_trigger_inputs(input, options, own_ids.len())?;
    let mut merged = merge_triggers(graph, &input.triggers, options.root, own_ids)?;
    let dropped = drop_dead_command_triggers(graph, &mut merged, options);

    let is_new_lesson = existing.is_none();
    let (id, lesson, changes) = match existing {
        Some((id, before)) => {
            let after = upsert_lesson(&before, input, &merged.trigger_ids);
            let changes = describe_upsert(&before, &after);
            (id, after, changes)
        }
        None => (make_lesson_id(graph, &input.topic, &rule_key), new_lesson(rule, input, merged.trigger_ids), Vec::new()),
    };
    if !skips_trigger_gates(input, options) {
        assert_recallable(graph, &lesson.triggers, &dropped)?;
    }
    graph.lessons.insert(id.as_str(), lesson);

    let mut warnings = inspect_captured_lesson(graph, &id, options.files);
    if is_new_lesson {
        warnings.extend(near_duplicate_warning(graph, &id));
    }
    warnings.extend(dropped.iter().map(dead_command_warning));
    Ok(AddResult { id, is_new_lesson, is_new_topic, new_trigger_ids: merged.new_trigger_ids, changes, warnings })
}

fn new_lesson(rule: &str, input: &AddInput, triggers: Vec<String>) -> Lesson {
    Lesson {
        rule: rule.to_string(),
        rationale: input.rationale.clone(),
        topics: vec![input.topic.clone()],
        triggers,
        evidence: union(&[], &input.evidence),
        status: Status::Active,
        superseded_by: None,
        created_at: input.created_at.clone().unwrap_or_else(today_iso),
        always: input.always,
    }
}
