//! `lessons_deprecate`: retire a lesson.
use super::errors::{McpError, Result};
use super::guards::{readable_graph, writable_root, write_refusal};
use super::tools::Input;
use crate::js::Json;
use crate::lessons::curate::deprecate;

pub fn run(input: &Input) -> Result<Json> {
    let root = writable_root(input, "lessons_deprecate")?;
    readable_graph(root)?;
    let id = input.text("id").unwrap_or_default();
    let next = input.text("superseded_by");
    match deprecate(root, id, next) {
        Ok(status) => Ok(Json::object([
            ("id", Some(Json::from(id))),
            ("status", Some(Json::from(status.name()))),
            ("supersededBy", Some(next.map_or(Json::Null, Json::from))),
        ])),
        Err(error) if matches!(error.code(), Some("UNKNOWN_LESSON" | "UNKNOWN_SUPERSEDER")) => {
            Err(McpError::new("NOT_FOUND", format!("lessons_deprecate: {}", error.message), None))
        }
        Err(error) => Err(write_refusal("lessons_deprecate", error)),
    }
}
