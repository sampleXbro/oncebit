//! A reader for the YAML files of a project: one document with the core types of YAML 1.2.
mod compose;
pub mod edit;
mod fault;
mod lexer;
pub mod node;
mod parser;
mod token;
mod value;

use crate::js::Json;
use node::Node;
pub use value::value as value_of;

/// The parts of a text take many times its size, and no file of a project is near this.
const MAX_SIZE: usize = 2 << 20;
/// The failure for a larger one.
pub const TOO_LARGE: &str = "The file is larger than 2 MB";

/// The value of a document. A text without a document is null.
pub fn parse(text: &str) -> Result<Json, String> {
    parse_document(text)?.map_or(Ok(Json::Null), |root| value_of(&root))
}

/// The content of a document with its places in the text. `None` when there is no document.
pub fn parse_document(text: &str) -> Result<Option<Node>, String> {
    if text.len() > MAX_SIZE {
        return Err(TOO_LARGE.into());
    }
    let pieces = parser::parse(lexer::lex(text));
    pieces.and_then(|pieces| compose::compose(text, &pieces)).map_err(|fault| fault.describe(text))
}
