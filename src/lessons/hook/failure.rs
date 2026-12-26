//! A failed tool call: it goes into the outcome log, and the agent is asked for a lesson.
use super::emit::Injection;
use super::nudge::{FailedCall, RECURRENCE_THRESHOLD, capture_nudge};
use super::payload::{Action, is_read_only_tool, text_field};
use super::project::Project;
use super::recurrence::is_covered;
use crate::js::Json;
use crate::lessons::command::context_key::context_key;
use crate::lessons::logs::outcome::{self, record_failure, recurring_failure};
use crate::lessons::text::error_class::error_class;

/// Only a real action is logged. A failed read of a file that is not there yet says nothing about a
/// later write to it, and an interrupt is a decision of the user.
pub fn failure_nudge(project: &Project, payload: &Json, action: &Action, error: Option<&str>) -> Option<Injection> {
    let mut failed = FailedCall::default();
    if !is_read_only_tool(payload) {
        failed.file = action.file.as_deref();
        failed.command = action.command.as_deref();
    }
    let interrupted = payload.get("is_interrupt").and_then(Json::as_bool) == Some(true);
    if (failed.file.is_some() || failed.command.is_some()) && !interrupted {
        let key = context_key(failed.file, failed.command, &project.root);
        let class = error.and_then(|error| error_class(error, failed.file.is_none()));
        record_failure(&project.root, &key, class.as_deref(), project.session.as_deref());
        failed.history = recurring_failure(&outcome::read(&project.root), &key);
        failed.covered = failed.history.same_class_count >= RECURRENCE_THRESHOLD
            && is_covered(project, failed.file, failed.command);
    }
    let event = text_field(payload, "hook_event_name").unwrap_or("PostToolUseFailure").to_string();
    capture_nudge(project, &failed).map(|text| Injection { event, text })
}
