//! `lessons_add`: capture a lesson.
use super::errors::{McpError, Result};
use super::guards::{readable_graph, writable_root, write_refusal};
use super::tools::Input;
use crate::js::{Json, text::trim};
use crate::lessons::capture::add::{AddInput, AddOptions, AddTriggers};
use crate::lessons::capture::capture_lesson;
use crate::lessons::error::LessonsError;

pub fn run(input: &Input) -> Result<Json> {
    let root = writable_root(input, "lessons_add")?;
    readable_graph(root)?;
    let topic = input.text("topic").unwrap_or_default();
    let lesson = AddInput {
        rule: input.text("rule").unwrap_or_default().to_string(),
        topic: topic.to_string(),
        triggers: AddTriggers {
            files: patterns(input, "file"),
            commands: patterns(input, "command"),
            keywords: patterns(input, "keyword"),
        },
        evidence: evidence(input.args.get("evidence")),
        rationale: input.text("why").map(str::to_string),
        always: input.is_on("always"),
        ..AddInput::default()
    };
    let options = AddOptions {
        allow_new_topic: input.text("topic_summary").is_some(),
        topic_summary: input.text("topic_summary"),
        ..AddOptions::default()
    };
    match capture_lesson(root, &lesson, &options) {
        Ok(captured) => Ok(captured.to_json()),
        Err(error) => Err(rejected(error, topic)),
    }
}

fn rejected(error: LessonsError, topic: &str) -> McpError {
    let details = error.code().map(|code| Json::object([("code", Some(Json::from(code)))]));
    if error.code() == Some("UNKNOWN_TOPIC") {
        let message = format!("lessons_add: unknown topic \"{topic}\". Pass topic_summary to create it.");
        return McpError::new("NOT_FOUND", message, details);
    }
    if error.is_capture_rejection() {
        return McpError::new("VALIDATION_FAILED", format!("lessons_add: {}", error.message), details);
    }
    write_refusal("lessons_add", error)
}

fn filled(texts: &[Json]) -> Vec<String> {
    texts.iter().filter_map(Json::as_str).filter(|text| !text.is_empty()).map(str::to_string).collect()
}

/// One pattern or a list of them. A comma belongs to the pattern: globs and regular expressions use it.
fn patterns(input: &Input, name: &str) -> Vec<String> {
    match input.args.get(name) {
        Some(Json::Arr(items)) => filled(items),
        Some(one) => filled(std::slice::from_ref(one)),
        None => Vec::new(),
    }
}

/// A list, or a text with commas between the references.
fn evidence(value: Option<&Json>) -> Vec<String> {
    match value {
        Some(Json::Arr(items)) => filled(items),
        Some(Json::Str(text)) => text.split(',').map(trim).filter(|part| !part.is_empty()).map(str::to_string).collect(),
        _ => Vec::new(),
    }
}
