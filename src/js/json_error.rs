//! The texts Node.js gives for unreadable JSON.
use super::text;

/// What was wrong at the parser position.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Fault {
    Token,
    FirstKey,
    NextKey,
    Colon,
    ObjectEnd,
    ArrayEnd,
    Trailing,
    Minus,
    Fraction,
    Exponent,
    OpenString,
    Control,
    Escape,
    Unicode,
}

/// How much text around an unexpected token is quoted, on each side.
const CONTEXT: usize = 10;

pub(super) fn message(source: &str, at: usize, fault: Fault) -> String {
    let what = match fault {
        Fault::Token => return unexpected_token(source, at),
        Fault::FirstKey => "Expected property name or '}' in JSON",
        Fault::NextKey => "Expected double-quoted property name in JSON",
        Fault::Colon => "Expected ':' after property name in JSON",
        Fault::ObjectEnd => "Expected ',' or '}' after property value in JSON",
        Fault::ArrayEnd => "Expected ',' or ']' after array element in JSON",
        Fault::Trailing => "Unexpected non-whitespace character after JSON",
        Fault::Minus => "No number after minus sign in JSON",
        Fault::Fraction => "Unterminated fractional number in JSON",
        Fault::Exponent => "Exponent part is missing a number in JSON",
        Fault::OpenString => "Unterminated string in JSON",
        Fault::Control => "Bad control character in string literal in JSON",
        Fault::Escape => "Bad escaped character in JSON",
        Fault::Unicode => "Bad Unicode escape in JSON",
    };
    located(what, source, at)
}

fn located(what: &str, source: &str, at: usize) -> String {
    let before = &source[..at];
    let units = text::len(before);
    let (line, column) = line_and_column(before);
    format!("{what} at position {units} (line {line} column {column})")
}

/// `\r\n` counts as one line end.
fn line_and_column(before: &str) -> (usize, usize) {
    let ends = before.replace("\r\n", "\n").matches(['\n', '\r']).count();
    let start = before.rfind(['\n', '\r']).map_or(0, |i| i + 1);
    (ends + 1, text::len(&before[start..]) + 1)
}

fn unexpected_token(source: &str, at: usize) -> String {
    let Some(found) = source[at..].chars().next() else {
        return "Unexpected end of JSON input".into();
    };
    if found == '-' || found.is_ascii_digit() {
        return located("Unexpected number in JSON", source, at);
    }
    if found == '"' {
        return located("Unexpected string in JSON", source, at);
    }
    if matches!(source, "[object Object]" | "NaN" | "Infinity" | "undefined") {
        return format!("\"{source}\" is not valid JSON");
    }
    let shown = if found.len_utf16() == 1 { found } else { '\u{fffd}' };
    let total = text::len(source);
    let pos = text::len(&source[..at]);
    if total <= 2 * CONTEXT {
        return format!("Unexpected token '{shown}', \"{source}\" is not valid JSON");
    }
    let from = if pos < CONTEXT { 0 } else { pos - CONTEXT };
    let to = if pos < CONTEXT || pos < total - CONTEXT { pos + CONTEXT } else { total };
    let head = if from > 0 || pos == CONTEXT { "..." } else { "" };
    let tail = if to < total { "..." } else { "" };
    let context = text::slice(source, from, to);
    format!("Unexpected token '{shown}', {head}\"{context}\"{tail} is not valid JSON")
}
