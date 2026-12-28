//! `oncebit add`: saves a lesson, or adds to the active lesson that has this rule already.
use crate::host::ME;
use super::curate::failure;
use super::{Call, counted};
use crate::cli::flags::{is_on, list, repeated, string};
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, quote, text::trim};
use crate::lessons::capture::add::{AddInput, AddOptions, AddResult, AddTriggers, Warning};
use crate::lessons::capture::{CaptureResult, capture_lesson};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::glob::project::{has_wildcard, is_rooted};
use crate::lessons::graph::paths::lessons_activated;
use crate::lessons::matching::normalize::normalize_recall_file;
use crate::sys::path::{normalize, to_slash};

fn not_activated() -> String {
    format!(
        "Captured — but recall is not wired into your AI tools yet (no `init`). Run `{ME} init` and do the next step that it \
         names, so agents recall this automatically."
    )
}

pub fn run(call: &Call) -> Result<Outcome> {
    let flags = call.flags;
    let typed_rule = call.arg(0).filter(|rule| !rule.is_empty());
    let Some(rule) = string(flags, "rule").or(typed_rule) else {
        return Ok(refused(call, &format!("Missing rule — write it behind the command: `{ME} add \"<rule>\"`.")));
    };
    let Some(topic) = string(flags, "topic") else {
        return Ok(refused(
            call,
            &format!(
                "Missing --topic — every lesson needs a topic id (run `{ME} topics` to list them, or pass \
                 --topic <new-id> --topic-summary \"...\" for a new area)."
            ),
        ));
    };
    let scope = string(flags, "scope");
    if let Some(other) = scope.filter(|scope| *scope != "always") {
        return Ok(refused(call, &format!("--scope must be \"always\" (got {}).", quote(other))));
    }
    let typed = repeated(flags, "file");
    let files: Vec<String> = typed.iter().map(|glob| anchor_trigger_glob(glob, call.root, call.cwd)).collect();
    let mut notes: Vec<Warning> = typed.iter().zip(&files).filter(|(typed, file)| typed != file).map(moved_glob).collect();
    notes.extend(typed_rule.filter(|typed| *typed != rule).map(unsaved_rule));
    let input = AddInput {
        rule: rule.to_string(),
        topic: topic.to_string(),
        triggers: AddTriggers { files, commands: repeated(flags, "cmd"), keywords: repeated(flags, "keyword") },
        evidence: list(flags, "evidence"),
        rationale: string(flags, "why").map(str::to_string),
        always: scope.is_some() || is_on(flags, "always"),
        ..AddInput::default()
    };
    let options = AddOptions {
        // The summary alone makes the topic. The older flag beside it only asks for one.
        allow_new_topic: is_on(flags, "new-topic") || string(flags, "topic-summary").is_some(),
        topic_summary: string(flags, "topic-summary"),
        ..AddOptions::default()
    };
    // The lesson is saved, but no agent was ever told to look for it.
    let note = (!lessons_activated(call.root)).then(not_activated);
    let note = note.as_deref();
    Ok(match capture_lesson(call.root, &input, &options) {
        Ok(mut result) => {
            result.added.warnings.extend(notes);
            Outcome::ok(data(&result, note), lines(&result, note))
        }
        Err(error) => rejected(call, &error, topic),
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

/// An older form: the option wins.
fn unsaved_rule(rule: &str) -> Warning {
    let message = format!("{} was not saved, because --rule has another text. Add it on its own.", quote(rule));
    Warning { code: "RULE_NOT_SAVED", message }
}

/// Input that must change. The answer shows how to write it.
fn refused(call: &Call, problem: &str) -> Outcome {
    let hint = format!("{}\nExample: {}", call.command.signature(), call.command.shown_example());
    Outcome::failed(2, format!("{problem}\n{hint}"), CaptureResult::default().to_json())
}

fn rejected(call: &Call, error: &LessonsError, topic: &str) -> Outcome {
    if error.is_capture_rejection() {
        return refused(call, &error.message).coded(error);
    }
    let message = match error.code() {
        Some("UNKNOWN_TOPIC") => format!("Unknown topic: {topic}. Keep --topic and add --topic-summary \"...\" to create it."),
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
