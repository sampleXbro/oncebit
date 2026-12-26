//! The words a tool call is about to write. They join the keyword of the recall query, so a lesson
//! about a concept fires when the change mentions it, not only when the path does.
use super::terms::terms;
use crate::js::{Json, text::lower};

/// A megabyte of new text must not make a giant query.
const MAX_DIFF_TERMS: usize = 120;

/// The term bag of `new_string`, `content` and each `edits[].new_string`.
pub fn diff_terms(input: &Json) -> String {
    let edits = input.get("edits").and_then(Json::as_arr).unwrap_or_default();
    let edited = edits.iter().map(|edit| edit.get("new_string"));
    let written = [input.get("new_string"), input.get("content")].into_iter().chain(edited);
    let texts: Vec<&str> = written.flatten().filter_map(Json::as_str).collect();
    term_bag(&texts.join("\n"))
}

/// The first different terms of a text, separated by spaces.
pub fn term_bag(text: &str) -> String {
    let text = lower(text);
    let mut bag: Vec<&str> = Vec::new();
    for term in terms(&text) {
        if !bag.contains(&term) {
            bag.push(term);
        }
        if bag.len() == MAX_DIFF_TERMS {
            break;
        }
    }
    bag.join(" ")
}
