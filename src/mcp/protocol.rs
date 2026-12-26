//! The protocol: which lines are messages, and what is answered without running a tool.
use super::schema::{fits, problems};
use super::tools;
use crate::js::{Json, parse_json, to_json_pretty};
use std::sync::LazyLock;

/// The protocol versions the server speaks. The first is offered to a client that asks for another one.
const VERSIONS: [&str; 5] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05", "2024-10-07"];

const METHOD_NOT_FOUND: f64 = -32601.0;
const INTERNAL_ERROR: f64 = -32603.0;

/// The shapes of the messages, exported from the MCP library that AgentsMesh uses.
static SHAPES: LazyLock<Json> = LazyLock::new(|| parse_json(include_str!("requests.json")).unwrap_or_default());

/// What a line asks the server to do.
#[derive(Debug, PartialEq)]
pub enum Asked {
    /// Nothing. As in the MCP library, a line that is no message gets no answer.
    Nothing,
    /// Say this at once.
    Refuse(Json),
    /// Say this unless the client cancels the request in the same piece of input.
    Answer { id: Json, message: Json },
    Call { id: Json, params: Json },
    /// The client does not wait for this request any more.
    Cancel(Json),
}

pub fn read(line: &str, instructions: &str) -> Asked {
    let is_a = |shape: &str, message: &Json| SHAPES.get(shape).is_some_and(|shape| fits(shape, Some(message)));
    match parse_json(line) {
        Ok(message) if is_a("request", &message) => request(&message, instructions),
        Ok(message) if is_a("notification", &message) && is_a("cancelled", &message) => {
            Asked::Cancel(message.get("params").and_then(|params| params.get("requestId")).cloned().unwrap_or_default())
        }
        _ => Asked::Nothing,
    }
}

fn request(message: &Json, instructions: &str) -> Asked {
    let id = message.get("id").cloned().unwrap_or_default();
    let method = message.get("method").and_then(Json::as_str).unwrap_or_default();
    let params = message.get("params");
    let Some(shape) = SHAPES.get("methods").and_then(|methods| methods.get(method)) else {
        return Asked::Refuse(refusal(id, METHOD_NOT_FOUND, "Method not found"));
    };
    let refused = |id: Json, message: &str| Asked::Answer { message: refusal(id.clone(), INTERNAL_ERROR, message), id };
    if params.and_then(|params| params.get("task")).is_some_and(|task| SHAPES.get("task").is_some_and(|shape| fits(shape, Some(task)))) {
        return refused(id, &format!("Server does not support task creation (required for {method})"));
    }
    let wrong = problems(shape, Some(message));
    if !wrong.is_empty() {
        return refused(id, &to_json_pretty(&Json::Arr(wrong)));
    }
    let result = match method {
        "tools/call" => return Asked::Call { id, params: params.cloned().unwrap_or_default() },
        "tools/list" => Json::object([("tools", Some(tools::LIST.clone()))]),
        "initialize" => greeting(params, instructions),
        _ => Json::Obj(Default::default()),
    };
    Asked::Answer { message: answer(id.clone(), result), id }
}

fn greeting(params: Option<&Json>, instructions: &str) -> Json {
    let wanted = params.and_then(|params| params.get("protocolVersion")).and_then(Json::as_str);
    let version = VERSIONS.into_iter().find(|version| Some(*version) == wanted).unwrap_or(VERSIONS[0]);
    let server = [("name", "oncebit-mcp"), ("version", env!("CARGO_PKG_VERSION"))];
    Json::object([
        ("protocolVersion", Some(Json::from(version))),
        ("capabilities", Some(Json::object([("tools", Some(Json::Obj(Default::default())))]))),
        ("serverInfo", Some(Json::object(server.map(|(key, value)| (key, Some(Json::from(value))))))),
        ("instructions", Some(Json::from(instructions))),
    ])
}

pub fn answer(id: Json, result: Json) -> Json {
    Json::object([("result", Some(result)), ("jsonrpc", Some(Json::from("2.0"))), ("id", Some(id))])
}

fn refusal(id: Json, code: f64, message: &str) -> Json {
    let error = Json::object([("code", Some(Json::from(code))), ("message", Some(Json::from(message)))]);
    Json::object([("jsonrpc", Some(Json::from("2.0"))), ("id", Some(id)), ("error", Some(error))])
}
