//! A failed tool call: it goes into the outcome log, the agent gets the rules that are known for it and is asked for
//! a new one.
use super::emit::{Injection, inject};
use super::known::{Failed, known_rules};
use super::nudge::{FailedCall, RECURRENCE_THRESHOLD, capture_nudge};
use super::payload::{Action, is_read_only_tool, text_field};
use super::project::Project;
use crate::js::Json;
use crate::lessons::command::context_key::context_key;
use crate::lessons::logs::{outcome::{record_failure, recurring_failure}, outcome_log::OutcomeLog};
use crate::lessons::text::error_class::error_names;

/// Only a real action is logged and has rules. A failed read of a file that is not there yet says nothing about a
/// later write to it, and an interrupt is a decision of the user.
pub fn failure_nudge(project: &Project, payload: &Json, action: &Action, error: Option<&str>) -> Option<Injection> {
    let mut failed = FailedCall::default();
    if !is_read_only_tool(payload) {
        failed.file = action.file.as_deref();
        failed.command = action.command.as_deref();
    }
    let mut parts = Vec::new();
    let interrupted = payload.get("is_interrupt").and_then(Json::as_bool) == Some(true);
    if (failed.file.is_some() || failed.command.is_some()) && !interrupted {
        let key = context_key(failed.file, failed.command, &project.root);
        let names = error.and_then(|error| error_names(error, failed.file.is_none()));
        record_failure(&project.root, &key, names.as_ref().map(|names| names.class.as_str()), project.session.as_deref());
        failed.history = recurring_failure(&OutcomeLog::read(&project.root).failures_of(&[key.as_str()].into()), &key);
        let known = known_rules(project, Failed { file: failed.file, command: failed.command, words: names.map(|names| names.words), key: &key });
        failed.covered = failed.history.same_class_count >= RECURRENCE_THRESHOLD && known.covered;
        parts.extend(known.text);
    }
    parts.extend(capture_nudge(project, &failed));
    inject(text_field(payload, "hook_event_name").unwrap_or("PostToolUseFailure"), &parts)
}
