//! The rules in a topic file of the old store: list items below `## Rules` or `## Lessons`.
use crate::js::{Regex, text::{is_line_end, is_space, trim, trim_end, trim_start}};
use std::sync::LazyLock;

static RULES_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+(?:Rules|Lessons)\b", "i"));

#[derive(Clone, Debug, PartialEq)]
pub struct LegacyRule {
    pub text: String,
    /// The journal entries (`L7`) that `(Evidence L7)` at its end names.
    pub evidence: Vec<String>,
}

/// The rules in the order of the file. A list item below another heading may be a rule too, so the import
/// must stop instead of losing it: the error is the number of its line.
pub fn parse_rules(markdown: &str) -> Result<Vec<LegacyRule>, usize> {
    let mut items: Vec<String> = Vec::new();
    let mut in_rules = false;
    // The line before was part of an item, so plain text goes on with it.
    let mut open = false;
    for (i, line) in markdown.lines().enumerate() {
        if let Some(level) = heading_level(line) {
            if level <= 2 {
                in_rules = RULES_HEADING.is_match(line);
            }
            open = false;
        } else if let Some(text) = item_text(line) {
            if !in_rules {
                return Err(i + 1);
            }
            items.push(text.to_string());
            open = true;
        } else if trim(line).is_empty() {
            open = false;
        } else if let Some(item) = items.last_mut().filter(|_| open) {
            item.push(' ');
            item.push_str(trim(line));
        }
    }
    Ok(items.iter().map(|item| split_evidence(item)).collect())
}

/// 2 for `## Title`.
fn heading_level(line: &str) -> Option<usize> {
    let title = line.trim_start_matches('#');
    let level = line.len() - title.len();
    ((1..=6).contains(&level) && title.starts_with(is_space)).then_some(level)
}

/// The text behind `1.`, `1)`, `-`, `*` or `+`, with at most three blanks before the sign. When only white
/// space follows, its last character is the text.
fn item_text(line: &str) -> Option<&str> {
    let sign = trim_start(line);
    if line[..line.len() - sign.len()].chars().count() > 3 {
        return None;
    }
    let end = sign.trim_start_matches(|c: char| c.is_ascii_digit());
    let signs: &[char] = if end.len() < sign.len() { &['.', ')'] } else { &['-', '*', '+'] };
    let rest = end.strip_prefix(signs)?.strip_prefix(is_space)?;
    let text = trim(rest);
    if text.is_empty() {
        let (at, last) = rest.char_indices().rfind(|(_, c)| !is_line_end(*c))?;
        return Some(&rest[at..at + last.len_utf8()]);
    }
    (!text.contains(is_line_end)).then_some(text)
}

fn split_evidence(item: &str) -> LegacyRule {
    let mut text = item;
    let mut evidence = Vec::new();
    while let Some((before, list)) = evidence_tail(text) {
        evidence.splice(0..0, journal_entries(list));
        text = before;
    }
    LegacyRule { text: text.to_string(), evidence }
}

/// The text before `(Evidence …)` at the end of a rule, and what the brackets hold.
fn evidence_tail(text: &str) -> Option<(&str, &str)> {
    let inside = trim_end(text).strip_suffix(')')?;
    // The brackets hold no other `)`.
    let from = inside.rfind(')').map_or(0, |at| at + 1);
    inside[from..].match_indices("(Evidence").find_map(|(at, word)| {
        let list = &inside[from + at + word.len()..];
        let list = list.strip_prefix(':').unwrap_or(list).strip_prefix(is_space)?;
        (!list.is_empty()).then(|| (trim_end(&text[..from + at]), list))
    })
}

/// Every `L` with digits.
fn journal_entries(list: &str) -> impl Iterator<Item = String> + '_ {
    list.split('L').skip(1).filter_map(|rest| {
        let digits = &rest[..rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len()];
        (!digits.is_empty()).then(|| format!("L{digits}"))
    })
}
