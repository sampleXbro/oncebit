//! The hook that agent hosts call around each action. It puts the lessons for that action into the agent's
//! context, so recall does not depend on an agent that asks for it. A payload it does not know gets no
//! answer, because a hook must never disturb its host.
pub mod collect;
pub mod emit;
pub mod exact;
pub mod failure;
pub mod files;
pub mod hosts;
pub mod known;
pub mod merge_guard;
pub mod notices;
pub mod nudge;
pub mod payload;
pub mod project;
pub mod prompt;
pub mod recurrence;
pub mod slots;

use crate::host::NAME;
use super::session::{cache::clear_seen_for_session_start, fastpath::hook_command_fastpath};
use super::text::patch::{PatchInfo, patch_from_tool_input};
use super::text::{failure::failure_text, rule_line::safe_rule_line};
use crate::js::{Json, parse_json, text::strip_bom};
use collect::collect_recall;
use emit::{Injection, inject, recall_text};
use failure::failure_nudge;
use hosts::Host;
use merge_guard::merge_staging_notice;
use notices::{host_notice, unreadable_notice};
use payload::{Action, text_field};
use project::Project;
use prompt::task_recall;
use recurrence::recurrence_warning;
use std::cell::OnceCell;

/// What to print, and the exit code. Nothing to say is an empty output.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookResult {
    pub output: String,
    pub exit: i32,
}

/// Files of one patch that get a recall of their own; a payload can name hundreds.
const MAX_PATCH_RECALLS: usize = 8;
/// How much of the files or the command the first line of an answer repeats.
const MAX_TARGET_CHARS: usize = 200;

/// What the caller of the hook sets.
#[derive(Clone, Copy, Default)]
pub struct HookOptions<'a> {
    /// The project is the one of the working folder, whatever the payload names.
    pub is_fixed: bool,
    pub notice: Option<&'a str>,
}

/// The answer to one payload. `cwd` is used when the payload names no folder.
pub fn build_recall_hook_output(raw: &str, cwd: &str) -> HookResult {
    hook_output(raw, cwd, HookOptions::default())
}

pub fn hook_output(raw: &str, cwd: &str, options: HookOptions) -> HookResult {
    let Ok(Json::Obj(payload)) = parse_json(strip_bom(raw)) else { return HookResult::default() };
    let host = Host::detect(payload);
    host.wrap(answer(&host, cwd, options))
}

fn answer(host: &Host, cwd: &str, options: HookOptions) -> Option<Injection> {
    let payload = &host.payload;
    let patch = patch_from_tool_input(payload.get("tool_name"), payload.get("tool_input"));
    let mut project = if options.is_fixed { Project::at(payload, cwd) } else { Project::of(payload, patch.as_ref(), cwd) }?;
    project.notice = options.notice.map(str::to_string);
    match payload.get("hook_event_name").and_then(Json::as_str) {
        Some("SessionStart") => {
            let source = text_field(payload, "source");
            clear_seen_for_session_start(source, project.session.as_deref(), &project.root);
            let recall = || task_recall(&project, text_field(payload, "prompt"));
            host.recall_on_session_start.then(recall).flatten()
        }
        Some("UserPromptSubmit") => {
            let task = text_field(payload, "prompt").or_else(|| text_field(payload, "user_message"));
            task_recall(&project, task)
        }
        _ => tool_call(payload, patch.as_ref(), &project),
    }
}

/// A failed call gets a reminder to capture a lesson, any other call the lessons for what it touches.
fn tool_call(payload: &Json, patch: Option<&PatchInfo>, project: &Project) -> Option<Injection> {
    let action = Action::read(payload, patch, project);
    let event = payload.get("hook_event_name");
    let error = failure_text(payload);
    if error.is_some() || event.and_then(Json::as_str) == Some("PostToolUseFailure") {
        return failure_nudge(project, payload, &action, error);
    }
    if action.files.is_empty() && action.command.is_none() {
        return None;
    }
    // Some hosts send no name. An answer to an event we do not know would have a wrong one.
    match event.map(|event| event.as_str().unwrap_or_default()) {
        Some("PreToolUse") => tool_recall(project, &action, "PreToolUse"),
        Some("PostToolUse") | None => tool_recall(project, &action, "PostToolUse"),
        Some(_) => None,
    }
}

/// The lessons for each touched file, below the warnings. Only a call that has not run yet is warned. The
/// warning looks at every file of a patch, because it ranks only for those that keep failing.
fn tool_recall(project: &Project, action: &Action, event: &str) -> Option<Injection> {
    let command = action.command.as_deref();
    let queries = action.queries();
    let mut parts = Vec::new();
    let mut warned = Vec::new();
    let mut log = OnceCell::new();
    if event == "PreToolUse" {
        parts.extend(merge_staging_notice(project, command));
        if let Some(warning) = recurrence_warning(project, &queries, &log) {
            parts.push(warning.text);
            warned = warning.rule_ids;
            log = OnceCell::new();
        }
    }
    if warned.is_empty() && matches_nothing(project, action) {
        parts.extend(host_notice(project));
        return inject(event, &parts);
    }
    let recalled = collect_recall(project, &queries[..queries.len().min(MAX_PATCH_RECALLS)], &warned, &log);
    parts.extend(unreadable_notice(project));
    parts.extend(host_notice(project));
    if !recalled.is_empty() {
        let files = &action.files[..action.files.len().min(MAX_PATCH_RECALLS)];
        let target = if files.is_empty() { command.unwrap_or_default().into() } else { files.join(", ") };
        let lead = format!("Recalled {NAME} lessons for {}", safe_rule_line(&target, MAX_TARGET_CHARS));
        parts.push(recall_text(&lead, &recalled));
    }
    inject(event, &parts)
}

/// True for a command alone that no trigger fits. This is known without the graph, and it is what most
/// calls are.
fn matches_nothing(project: &Project, action: &Action) -> bool {
    let keyword = action.keyword.as_deref().unwrap_or_default();
    hook_command_fastpath(&project.root, action.file.as_deref(), action.command.as_deref(), keyword, project.session.as_deref())
}
