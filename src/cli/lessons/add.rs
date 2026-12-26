//! `lessons add`: saves a lesson, or adds to the active lesson that has this rule already.
use super::curate::failure;
use super::{Call, counted};
use crate::cli::flags::{is_on, list, repeated, string};
use crate::cli::outcome::{Line, Outcome};
use crate::cli::usage::add_hint;
use crate::js::{Json, quote, text::trim};
use crate::lessons::capture::add::{AddInput, AddOptions, AddResult, AddTriggers, Warning};
use crate::lessons::capture::{CaptureResult, capture_lesson};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::glob::project::{has_wildcard, is_rooted};
use crate::lessons::graph::paths::lessons_activated;
use crate::lessons::matching::normalize::normalize_recall_file;
use crate::sys::path::{normalize, to_slash};

const NOT_ACTIVATED: &str = "Captured — but recall is not wired into your AI tools yet (no `init --lessons`). Run \
    `oncebit init --lessons`, then `agentsmesh generate`, so agents recall this automatically.";

pub fn run(call: &Call) -> Result<Outcome> {
    let flags = call.flags;
    let Some(rule) = string(flags, "rule").or(call.arg(0).filter(|rule| !rule.is_empty())) else {
        return Ok(refused("Missing rule — pass it positionally (`add \"<rule>\"`) or via --rule."));
    };
    let Some(topic) = string(flags, "topic") else {
        return Ok(refused(
            "Missing --topic — every lesson needs a topic id (run `oncebit lessons topics` to list them, or pass \
             --topic <new-id> --new-topic --topic-summary \"...\" for a new area).",
        ));
    };
    let scope = string(flags, "scope");
    if let Some(other) = scope.filter(|scope| *scope != "always") {
        return Ok(refused(&format!("--scope must be \"always\" (got {}).", quote(other))));
    }
    let typed = repeated(flags, "trigger-file");
    let files: Vec<String> = typed.iter().map(|glob| anchor_trigger_glob(glob, call.root, call.cwd)).collect();
    let moved: Vec<Warning> = typed.iter().zip(&files).filter(|(typed, file)| typed != file).map(moved_glob).collect();
    let input = AddInput {
        rule: rule.to_string(),
        topic: topic.to_string(),
        triggers: AddTriggers { files, commands: repeated(flags, "trigger-cmd"), keywords: repeated(flags, "trigger-kw") },
        evidence: list(flags, "evidence"),
        rationale: string(flags, "rationale").map(str::to_string),
        always: scope.is_some(),
        ..AddInput::default()
    };
    let options = AddOptions {
        allow_new_topic: is_on(flags, "new-topic"),
        topic_summary: string(flags, "topic-summary"),
        ..AddOptions::default()
    };
    // The lesson is saved, but no agent was ever told to look for it.
    let note = (!lessons_activated(call.root)).then_some(NOT_ACTIVATED);
    Ok(match capture_lesson(call.root, &input, &options) {
        Ok(mut result) => {
            result.added.warnings.extend(moved);
            Outcome::ok(data(&result, note), lines(&result, note))
        }
        Err(error) => rejected(&error, topic),
    })
}

/// Reads a glob that was typed in a sub-folder as a shell does. Only the part before the first wildcard
/// counts. A path that exists in the project stays, and so does one that would leave the project.
fn anchor_trigger_glob(glob: &str, root: &str, cwd: &str) -> String {
    let typed = to_slash(trim(glob));
    let (negation, body) = typed.strip_prefix('!').map_or(("", typed.as_str()), |body| ("!", body));
    let segments: Vec<&str> = body.split('/').collect();
    let literal = segments.iter().take_while(|segment| !has_wildcard(segment)).count();
    if literal == 0 || is_rooted(body) || segments.contains(&"") {
        return glob.to_string();
    }
    let (prefix, rest) = segments.split_at(literal);
    let prefix = prefix.join("/");
    let anchored = normalize_recall_file(&prefix, root, Some(cwd));
    if anchored == normalize(&prefix) || anchored.starts_with("../") {
        return glob.to_string();
    }
    format!("{negation}{}", [&[anchored.as_str()], rest].concat().join("/"))
}

fn moved_glob((typed, file): (&String, &String)) -> Warning {
    let message = format!("trigger glob {} rebased to {file} (relative to the current folder)", quote(typed));
    Warning { code: "TRIGGER_GLOB_REBASED", message }
}

/// Input that must change. The answer shows how to write it.
fn refused(problem: &str) -> Outcome {
    Outcome::failed(2, format!("{problem}{}", add_hint()), CaptureResult::default().to_json())
}

fn rejected(error: &LessonsError, topic: &str) -> Outcome {
    if error.is_capture_rejection() {
        return refused(&error.message).coded(error);
    }
    let message = match error.code() {
        Some("UNKNOWN_TOPIC") => format!("Unknown topic: {topic}. Keep --topic and add --new-topic --topic-summary \"...\" to create it."),
        _ => error.message.clone(),
    };
    failure(error, message, CaptureResult::default().to_json())
}

fn data(result: &CaptureResult, note: Option<&str>) -> Json {
    let mut data = result.to_json();
    if let (Json::Obj(fields), Some(note)) = (&mut data, note) {
        fields.insert("activationNote", Json::from(note));
    }
    data
}

fn lines(result: &CaptureResult, note: Option<&str>) -> Vec<Line> {
    let AddResult { id, is_new_lesson, is_new_topic, new_trigger_ids, changes, warnings } = &result.added;
    let mut lines = Vec::new();
    if *is_new_lesson {
        lines.push(Line::Success(format!("Added lesson: {id}")));
        if *is_new_topic {
            lines.push(Line::Info("  created new topic".into()));
        }
        if !new_trigger_ids.is_empty() {
            lines.push(Line::Info(format!("  new triggers: {}", new_trigger_ids.join(", "))));
        }
    } else if changes.is_empty() {
        lines.push(Line::Info(format!("Existing lesson: {id} (no change)")));
    } else {
        lines.push(Line::Success(format!("Updated lesson: {id} — {}", changes.join("; "))));
    }
    lines.extend(note.map(|note| Line::Warn(note.into())));
    lines.extend(warnings.iter().map(|warning| Line::Warn(format!("{}: {}", warning.code, warning.message))));
    lines.extend(result.auto_pruned.map(|gone| Line::Info(format!(
        "  auto-pruned: {}, {}, {} detached (git-reversible)",
        counted(gone.triggers, "orphan trigger"),
        counted(gone.topics, "orphan topic"),
        counted(gone.dead_globs, "dead glob")
    ))));
    lines
}
