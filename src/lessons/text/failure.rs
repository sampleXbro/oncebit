//! The error text of a failed tool call. Hosts send it in different fields, and a successful call has
//! output too, so the response is read only when something marks the call as failed.
use crate::js::{Json, text::trim};

/// A text in one of these is itself a sign of failure.
const ERROR_FIELDS: [&str; 2] = ["error", "errorMessage"];

/// The most precise first.
const TEXT_FIELDS: [&str; 5] = ["stderr", "error", "errorMessage", "message", "stdout"];

/// The failure text of a hook payload, or `None` when it reports no failure.
pub fn failure_text(payload: &Json) -> Option<&str> {
    let explicit = first_text(payload, &["tool_error", "error"]);
    if explicit.is_some() {
        return explicit;
    }
    let response = payload.get("tool_response")?;
    let failed = is_text(payload, "hook_event_name", "PostToolUseFailure") || signals_failure(response);
    if !failed {
        return None;
    }
    filled(response).or_else(|| first_text(response, &TEXT_FIELDS))
}

fn signals_failure(response: &Json) -> bool {
    let is_true = |field| response.get(field).and_then(Json::as_bool) == Some(true);
    let is_code = |field| response.get(field).and_then(Json::as_num).is_some_and(|code| code != 0.0);
    is_true("is_error")
        || is_true("isError")
        || is_text(response, "resultType", "failure")
        || is_code("exit_code")
        || is_code("exitCode")
        || first_text(response, &ERROR_FIELDS).is_some()
}

fn is_text(object: &Json, field: &str, expected: &str) -> bool {
    object.get(field).and_then(Json::as_str) == Some(expected)
}

fn first_text<'j>(object: &'j Json, fields: &[&str]) -> Option<&'j str> {
    fields.iter().find_map(|field| filled(object.get(field)?))
}

fn filled(value: &Json) -> Option<&str> {
    value.as_str().filter(|text| !trim(text).is_empty())
}
