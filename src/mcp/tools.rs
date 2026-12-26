//! The lessons tools: their list, the check of their input and the function behind each.
use super::errors::{McpError, Result};
use super::schema::problems;
use super::suggest::explain;
use super::{add, deprecate, query, show};
use crate::js::{Json, parse_json, to_json};
use crate::lessons::graph::{MAX_RULE_LENGTH, paths::find_lessons_project_root};
use crate::lessons::text::rule_line::clamp_text;
use std::sync::LazyLock;

/// The tools as AgentsMesh lists them, in the words of this program.
pub static LIST: LazyLock<Json> = LazyLock::new(|| parse_json(include_str!("tools.json")).unwrap_or_default());

/// What stays the same while the server runs.
pub struct Setup {
    pub folder: String,
    /// The session of a recall that names none.
    pub session: String,
}

/// One call with checked input.
pub struct Input<'a> {
    pub args: &'a Json,
    /// The project; `None` where no lessons can be saved.
    pub root: Option<&'a str>,
    pub session: &'a str,
}

impl<'a> Input<'a> {
    pub fn text(&self, name: &str) -> Option<&'a str> {
        self.args.get(name)?.as_str()
    }

    pub fn is_on(&self, name: &str) -> bool {
        self.args.get(name) == Some(&Json::Bool(true))
    }
}

/// A rule or summary at its longest allowed length: the graph may come from a cloned repository.
pub fn clamped(rule: &str) -> Json {
    Json::from(clamp_text(rule, MAX_RULE_LENGTH))
}

/// Run a tool and pack what it said.
pub fn call(setup: &Setup, params: &Json) -> Json {
    let name = params.get("name").and_then(Json::as_str).unwrap_or_default();
    let Some(tool) = LIST.as_arr().into_iter().flatten().find(|tool| tool.get("name").and_then(Json::as_str) == Some(name)) else {
        return failed("NOT_FOUND", &format!("unknown tool: {name}"));
    };
    match run(setup, name, tool, params.get("arguments")) {
        Ok(data) => said(&data, false),
        Err(error) => said(&error.to_json(), true),
    }
}

/// The result of a call that no tool could answer.
pub fn failed(code: &str, message: &str) -> Json {
    said(&Json::object([("code", Some(Json::from(code))), ("message", Some(Json::from(message)))]), true)
}

fn said(data: &Json, is_error: bool) -> Json {
    let text = Json::object([("type", Some(Json::from("text"))), ("text", Some(Json::from(to_json(data))))]);
    Json::object([("content", Some(Json::Arr(vec![text]))), ("isError", is_error.then_some(Json::Bool(true)))])
}

fn run(setup: &Setup, name: &str, tool: &Json, arguments: Option<&Json>) -> Result<Json> {
    let nothing = Json::Obj(Default::default());
    let args = arguments.unwrap_or(&nothing);
    let schema = tool.get("inputSchema").unwrap_or(&nothing);
    let wrong = problems(schema, Some(args));
    if !wrong.is_empty() {
        return Err(McpError::new("VALIDATION_FAILED", "invalid input", Some(explain(schema, &wrong))));
    }
    let root = find_lessons_project_root(&setup.folder);
    let input = Input { args, root: root.as_deref(), session: &setup.session };
    match name {
        "lessons_query" => query::run(&input),
        "lessons_add" => add::run(&input),
        "lessons_topics" => show::topics(&input),
        "lessons_show" => show::show(&input),
        _ => deprecate::run(&input),
    }
}
