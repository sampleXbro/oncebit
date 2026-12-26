//! Rule text on its way into an agent's context. The graph of a cloned repository is untrusted:
//! a rule may be megabytes long, or fake the end of the recalled list and a system message after it.
use crate::js::{Regex, text::{is_space, slice, trim, trim_start}, unicode::{is_control, is_format, is_mark, nfkd}};
use std::sync::LazyLock;

/// The fence around recalled lessons in hook output.
pub const RECALL_BLOCK_OPEN: &str = "<recalled-lessons>";
pub const RECALL_BLOCK_CLOSE: &str = "</recalled-lessons>";

/// All rule characters of one answer, about 8,000 tokens.
pub const MAX_RECALL_PAYLOAD_CHARS: usize = 32_000;

const TRUNCATION_MARK: &str = " …[truncated]";

/// The name in the fence tags, with dash look-alikes, after compatibility folding.
static TAG_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^recalled[-\u2010-\u2015\u2212]lessons", "iu"));

/// UTF-16 units that hold the tag name even when each letter takes two.
const TAG_WINDOW: usize = 64;

/// Length in characters, so an emoji counts once, not twice.
pub fn code_point_length(text: &str) -> usize {
    text.chars().count()
}

/// Cuts a longer rule to `max` characters, with the mark as the last ones.
pub fn clamp_text(rule: &str, max: usize) -> String {
    if char_index(rule, max) == rule.len() {
        return rule.to_string();
    }
    let kept = char_index(rule, max.saturating_sub(code_point_length(TRUNCATION_MARK)));
    format!("{}{TRUNCATION_MARK}", &rule[..kept])
}

/// The byte position behind the first `count` characters.
fn char_index(text: &str, count: usize) -> usize {
    text.char_indices().nth(count).map_or(text.len(), |(at, _)| at)
}

/// The rule as one line of at most `max` characters. Invisible format characters go, line breaks and
/// control characters become spaces, and `<` before any spelling of the fence tag becomes `‹`.
pub fn safe_rule_line(rule: &str, max: usize) -> String {
    let visible: String = rule.chars().filter(|c| !is_format(*c)).collect();
    let line = clamp_text(trim(&join_lines(&visible)), max);
    let mut out = String::with_capacity(line.len());
    for (at, c) in line.char_indices() {
        let less_than = matches!(c, '<' | '\u{ff1c}' | '\u{fe64}');
        out.push(if less_than && starts_with_tag_name(&line[at + c.len_utf8()..]) { '‹' } else { c });
    }
    out
}

/// `text.replace(/\s*[\p{Cc}\p{Zl}\p{Zp}]+\s*/gu, ' ')`, in linear time for any text.
fn join_lines(text: &str) -> String {
    let is_break = |c: char| is_control(c) || matches!(c, '\u{2028}' | '\u{2029}');
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let after_gap = trim_start(rest);
        let after_breaks = after_gap.trim_start_matches(is_break);
        let gap = &rest[..rest.len() - after_gap.len()];
        if after_breaks.len() < after_gap.len() || gap.contains(is_break) {
            out.push(' ');
            rest = trim_start(after_breaks);
        } else {
            let word = after_gap.find(|c| is_space(c) || is_break(c)).unwrap_or(after_gap.len());
            let (kept, next) = rest.split_at(gap.len() + word);
            out.push_str(kept);
            rest = next;
        }
    }
    out
}

/// Whether the text behind a `<` starts with the tag name, in any compatible or accented spelling.
fn starts_with_tag_name(text: &str) -> bool {
    let in_gap = |c: char| is_space(c) || is_mark(c) || matches!(c, '/' | '\u{ff0f}' | '\u{2044}' | '\u{2215}' | '\u{29f8}');
    let window = slice(text.trim_start_matches(in_gap), 0, TAG_WINDOW);
    let letters: String = nfkd(&window).chars().filter(|c| !is_mark(*c)).collect();
    TAG_NAME.is_match(&letters)
}

/// Keeps items in order while their summed size fits `max`, and counts the dropped ones. The first
/// item always stays: it is clamped already, and an answer must not be empty.
pub fn cap_rule_payload<T>(mut items: Vec<T>, size: impl Fn(&T) -> usize, max: usize) -> (Vec<T>, usize) {
    let mut used = 0;
    let first_over = items.iter().enumerate().position(|(i, item)| {
        used += size(item);
        i > 0 && used > max
    });
    let dropped = first_over.map_or(0, |at| items.len() - at);
    items.truncate(items.len() - dropped);
    (items, dropped)
}
