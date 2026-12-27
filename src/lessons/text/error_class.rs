//! A short name for an error that stays equal from run to run, so a repeated failure is recognized.
//! It is a weak signature for people to read, never an identity.
use super::secret::mask_secrets;
use super::telling_line::telling_lines;
use crate::js::{Regex, text::{collapse_spaces, is_space, lower, slice, trim}};
use std::sync::LazyLock;

/// In UTF-16 units.
const MAX_ERROR_CLASS: usize = 120;

static EXIT_CODE_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^exit code -?\d+$", "i"));
static COLOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\u001b\[[0-9;]*m", ""));
/// Not the apostrophe of `can't`.
static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:\B|\b[bfru])'[^']*'|"[^"]*"|`[^`]*`"#, ""));
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| Regex::new("0x[0-9a-f]+", ""));
static HASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[0-9a-f]{7,}\b", ""));
/// Numbers differ from run to run, but 404 and 503 need different lessons. So an HTTP status right behind such
/// a word is kept, unless it is a place (`error: 404:7`).
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\b\w*(?:http|status|code|error)[\s:=(]{1,3}e?(?:4[0-3]\d|451|5[0-2]\d)\b)([.,:]\d)?|\d+", "")
});
static DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+", ""));
static MASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new("…+", ""));
/// The names of a test behind its file: `tests/a.py::TestSum::test_add`, `Unit\CartTest::testAdd`.
static TEST_NAMES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:\.py|Test)((?:::[A-Za-z_]\w*)+)", ""));

pub struct ErrorNames {
    pub class: String,
    /// The lines that name the error, for keywords. A word in a path says where it happened, not what.
    pub words: String,
}

/// What names a failure; `from_command` when a shell command printed the text.
pub fn error_names(text: &str, from_command: bool) -> Option<ErrorNames> {
    let lines = error_lines(text, from_command);
    lines.first().map(|line| ErrorNames { class: class_of(line), words: hide_paths(&lines.join("\n")) })
}

/// Only the output of a command is searched for the line that names the error: the rest of any other text can be the
/// content of a file.
fn error_lines(text: &str, from_command: bool) -> Vec<String> {
    let plain = text.split('\n').map(|line| trim(&COLOR.replace_all(line, "")).to_string());
    let lines: Vec<String> = plain.filter(|line| !line.is_empty()).collect();
    let Some(first) = lines.first() else { return Vec::new() };
    // Only a command has this header.
    let has_header = EXIT_CODE_LINE.is_match(first);
    let output = &lines[usize::from(has_header)..];
    let telling = if has_header || from_command { telling_lines(output, class_of) } else { Vec::new() };
    if telling.is_empty() { vec![first.clone()] } else { telling.into_iter().map(str::to_string).collect() }
}

/// One line in lower case, with paths, quoted values, secrets, hashes and numbers as `…`.
fn class_of(line: &str) -> String {
    let line = lower(&mask_secrets(&hide_paths(&QUOTED.replace_all(line, "…")), "…"));
    let line = ADDRESS.replace_all(&line, "…");
    let line = HASH.replace_with(&line, |groups| {
        let run = groups[0].map_or("", |(from, to)| &line[from..to]);
        if run.contains(|c: char| c.is_ascii_digit()) { "…".into() } else { run.into() }
    });
    let line = NUMBER.replace_with(&line, |groups| {
        let all = groups[0].map_or("", |(from, to)| &line[from..to]);
        if groups[1].is_some() && groups[2].is_none() { all.into() } else { DIGITS.replace_all(all, "…") }
    });
    slice(&collapse_spaces(&MASKS.replace_all(&line, "…")), 0, MAX_ERROR_CLASS)
}

/// Every word with a slash as `…`, in linear time for a long line without spaces.
fn hide_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for piece in text.split_inclusive(is_space) {
        let word = piece.trim_end_matches(is_space);
        if word.contains(['\\', '/']) {
            out.push('…');
            let names = TEST_NAMES.captures(word).and_then(|groups| groups[1]);
            out.push_str(names.unwrap_or_default());
        } else {
            out.push_str(word);
        }
        out.push_str(&piece[word.len()..]);
    }
    out
}
