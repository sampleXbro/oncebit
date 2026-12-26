//! A problem in a YAML text and the words that describe it.
use crate::js::text::{len, slice, slice_from};

/// Longer lines are cut around the place of the problem.
const MAX_SHOWN: usize = 80;

#[derive(Clone)]
pub struct Fault {
    message: String,
    /// The first byte, and the end when more than one character is meant.
    place: Option<(usize, Option<usize>)>,
}

impl Fault {
    /// A problem without a single place.
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), place: None }
    }

    pub fn at(offset: usize, message: impl Into<String>) -> Self {
        Self { message: message.into(), place: Some((offset, None)) }
    }

    pub fn span(from: usize, to: usize, message: impl Into<String>) -> Self {
        Self { message: message.into(), place: Some((from, Some(to))) }
    }

    /// The same problem, placed at `offset` when it has no place yet.
    pub fn or_at(self, offset: usize) -> Self {
        Self { place: self.place.or(Some((offset, None))), ..self }
    }

    /// The message with line, column and the text at this place.
    pub fn describe(&self, text: &str) -> String {
        let Some((from, to)) = self.place else { return self.message.clone() };
        let part = |from: usize, to: usize| text.get(from..to).unwrap_or("");
        let start = line_start(text, from);
        let line = part(0, start).matches('\n').count() + 1;
        let mut column = len(part(start, from));
        let head = format!("{} at line {line}, column {}", self.message, column + 1);

        let whole = part(start, text.len()).split('\n').next().unwrap_or("").trim_end_matches('\r');
        let mut shown = whole.to_string();
        if column >= 60 && len(&shown) > MAX_SHOWN {
            let cut = (column - 39).min(len(&shown) - 79);
            shown = format!("…{}", slice_from(&shown, cut));
            column -= cut - 1;
        }
        shown = shorten(&shown, "…");
        if start > 0 && slice(&shown, 0, column).trim_matches(' ').is_empty() {
            shown = shorten(part(line_start(text, start - 1), start), "…\n") + &shown;
        }
        if shown.trim_matches(' ').is_empty() {
            return head;
        }
        let marked = to.map_or("", |to| part(from, to));
        let marked = if marked.contains('\n') { 1 } else { len(marked).min(MAX_SHOWN.saturating_sub(column)).max(1) };
        format!("{head}:\n\n{shown}\n{}{}\n", " ".repeat(column), "^".repeat(marked))
    }
}

fn line_start(text: &str, at: usize) -> usize {
    text.get(..at).and_then(|before| before.rfind('\n')).map_or(0, |i| i + 1)
}

fn shorten(line: &str, end: &str) -> String {
    if len(line) > MAX_SHOWN { slice(line, 0, MAX_SHOWN - 1) + end } else { line.to_string() }
}
