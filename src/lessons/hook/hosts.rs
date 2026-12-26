//! The agent hosts and their payloads. The hook works with the field names of Claude Code: another host's
//! payload is mapped to them, and the text goes back in the form that host reads.
use super::HookResult;
use super::emit::Injection;
use crate::js::{Json, Map, parse_json, to_json};

type Raw = Map<Json>;

/// Where a host looks for the text.
enum Form {
    /// In `hookSpecificOutput`, below this event name or else the one that was handled.
    Nested(Option<&'static str>),
    /// In one field at the top.
    Flat(&'static str),
}

pub struct Host {
    pub payload: Json,
    /// For hosts that cannot add text to a prompt: they get the lessons for a task when its session starts.
    pub recall_on_session_start: bool,
    form: Form,
    /// The exit code with which the host reads the text.
    exit: i32,
}

impl Host {
    /// The host that sent a payload, told by its fields alone.
    pub fn detect(raw: Raw) -> Self {
        let has_text = |key: &str| raw.get(key).is_some_and(|value| value.as_str().is_some());
        match raw.get("hook_event_name").and_then(Json::as_str) {
            Some("BeforeAgent") => gemini(raw),
            Some("SessionStart") if is_vscode_start(&raw) => vscode_start(raw),
            Some("sessionStart") => cursor(raw, "SessionStart"),
            Some("postToolUseFailure") => cursor(raw, "PostToolUseFailure"),
            None if has_text("sessionId") && has_text("source") && !raw.contains_key("toolName") => copilot_start(raw),
            None if has_text("sessionId") && has_text("toolName") && has_text("error") => copilot_failure(raw),
            _ => claude(raw),
        }
    }

    /// What to print for this host.
    pub fn wrap(&self, injection: Option<Injection>) -> HookResult {
        let Some(Injection { event, text }) = injection else { return HookResult::default() };
        let text = Some(Json::Str(text));
        let answer = match self.form {
            Form::Flat(field) => Json::object([(field, text)]),
            Form::Nested(name) => {
                let event = Some(Json::from(name.unwrap_or(&event)));
                let nested = Json::object([("hookEventName", event), ("additionalContext", text)]);
                Json::object([("hookSpecificOutput", Some(nested))])
            }
        };
        HookResult { output: to_json(&answer), exit: self.exit }
    }
}

fn claude(raw: Raw) -> Host {
    Host { payload: Json::Obj(raw), recall_on_session_start: false, form: Form::Nested(None), exit: 0 }
}

fn gemini(mut raw: Raw) -> Host {
    raw.insert("hook_event_name", Json::from("UserPromptSubmit"));
    Host { form: Form::Nested(Some("BeforeAgent")), ..claude(raw) }
}

/// Copilot in VS Code uses the names of Claude Code, with a time and a first prompt that Claude Code does not send.
fn is_vscode_start(raw: &Raw) -> bool {
    let has_time = raw.get("timestamp").is_some_and(|time| time.as_str().is_some());
    raw.contains_key("initial_prompt") || (has_time && !raw.contains_key("transcript_path"))
}

fn vscode_start(mut raw: Raw) -> Host {
    let prompt = raw.remove("initial_prompt").unwrap_or_default();
    raw.insert("prompt", prompt);
    Host { recall_on_session_start: true, form: Form::Nested(Some("SessionStart")), ..claude(raw) }
}

fn cursor(mut raw: Raw, event: &str) -> Host {
    let conversation = raw.get("conversation_id").cloned();
    let folder = raw.get("workspace_roots").and_then(Json::as_arr).and_then(<[Json]>::first).cloned();
    for (key, other) in [("session_id", conversation), ("cwd", folder)] {
        if raw.get(key).is_none_or(Json::is_null) {
            raw.insert(key, other.unwrap_or_default());
        }
    }
    if !raw.contains_key("error") {
        let message = raw.remove("error_message").unwrap_or_default();
        raw.insert("error", message);
    }
    // The user said no, as with an interrupt.
    if raw.get("failure_type").and_then(Json::as_str) == Some("permission_denied") {
        raw.insert("is_interrupt", Json::Bool(true));
    }
    // Cursor names no source: each start is a new context.
    if event == "SessionStart" {
        raw.insert("source", Json::from("startup"));
    }
    let input = raw.remove("tool_input").and_then(tool_input).unwrap_or_default();
    raw.insert("tool_input", input);
    raw.insert("hook_event_name", Json::from(event));
    Host { recall_on_session_start: true, form: Form::Flat("additional_context"), ..claude(raw) }
}

fn copilot_start(mut raw: Raw) -> Host {
    let payload = Json::object([
        ("hook_event_name", Some(Json::from("SessionStart"))),
        ("session_id", raw.remove("sessionId")),
        ("cwd", raw.remove("cwd")),
        ("source", raw.remove("source")),
        ("prompt", raw.remove("initialPrompt")),
    ]);
    Host { payload, recall_on_session_start: true, form: Form::Flat("additionalContext"), exit: 0 }
}

/// Copilot reads what a hook says about a failure only with exit code 2.
fn copilot_failure(mut raw: Raw) -> Host {
    let payload = Json::object([
        ("hook_event_name", Some(Json::from("PostToolUseFailure"))),
        ("session_id", raw.remove("sessionId")),
        ("cwd", raw.remove("cwd")),
        ("tool_name", raw.remove("toolName")),
        ("tool_input", raw.remove("toolArgs").and_then(tool_input)),
        ("error", raw.remove("error")),
    ]);
    Host { payload, recall_on_session_start: false, form: Form::Flat("additionalContext"), exit: 2 }
}

/// Tool arguments as an object: JSON text is read, and `path` also counts as `file_path`.
fn tool_input(arguments: Json) -> Option<Json> {
    let value = match arguments {
        Json::Str(text) => parse_json(&text).ok()?,
        value => value,
    };
    let Json::Obj(mut input) = value else { return None };
    if !input.contains_key("file_path") {
        if let Some(path @ Json::Str(_)) = input.get("path").cloned() {
            input.insert("file_path", path);
        }
    }
    Some(Json::Obj(input))
}
