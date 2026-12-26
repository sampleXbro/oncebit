//! What a tool checks before it reads or changes the graph.
use super::errors::{McpError, Result, redact_absolute_paths};
use super::tools::Input;
use crate::js::Json;
use crate::lessons::error::{ErrorKind, LessonsError};
use crate::lessons::finding::distinct_codes;
use crate::lessons::graph::Graph;
use crate::lessons::graph::problem::problem_from_load;
use crate::lessons::graph::store::{GraphLoad, load_resilient};

/// The project a write tool may change.
pub fn writable_root<'a>(input: &Input<'a>, tool: &str) -> Result<&'a str> {
    input.root.ok_or_else(|| McpError::new(
        "NO_PROJECT",
        format!("{tool}: no place to save lessons here. Lessons are saved in a git repository or an agentsmesh project, never in the home folder."),
        None,
    ))
}

/// The graph, `None` when there is none. One that cannot be read is refused with its diagnosis.
pub fn readable_graph(root: &str) -> Result<Option<Graph>> {
    let load = load_resilient(root);
    if let Some(problem) = problem_from_load(root, &load) {
        let details = Json::object([("code", Some(Json::from(problem.kind.code())))]);
        return Err(McpError::new("VALIDATION_FAILED", redact_absolute_paths(&problem.message), Some(details)));
    }
    Ok(if let GraphLoad::Ok(graph) = load { Some(graph) } else { None })
}

/// A change the validator refused is input to correct, so the client gets the codes of the findings.
/// Every other error is a failure.
pub fn write_refusal(tool: &str, error: LessonsError) -> McpError {
    let ErrorKind::WriteRefused(findings) = &error.kind else { return error.into() };
    let codes = distinct_codes(findings);
    let texts: Vec<String> = findings.iter().map(|finding| format!("{}: {}", finding.code, finding.message)).collect();
    let message = format!("{tool}: refused, nothing was written. {}", texts.join(" "));
    let details = Json::object([("code", codes.first().map(|code| Json::from(*code))), ("codes", Some(Json::strings(&codes)))]);
    McpError::new("VALIDATION_FAILED", redact_absolute_paths(&message), Some(details))
}
