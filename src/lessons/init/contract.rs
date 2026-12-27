//! The rule that makes every agent recall and capture. It is a marked block at the top of the project's root
//! rule, from where `agentsmesh generate` brings it to every tool.
use super::same_lines;
use crate::js::{Regex, text::trim};
use crate::lessons::error::Result;
use crate::lessons::graph::place::Place;
use crate::sys::{contain::write_inside, fs, path::join};
use std::sync::LazyLock;

const ROOT_RULE_PATH: &str = ".agentsmesh/rules/_root.md";
const NEW_ROOT_RULE: &str = "---\nroot: true\ndescription: \"\"\n---\n\n# Operational Guidelines\n";

pub(super) const CONTRACT_START: &str = "<!-- agentsmesh:lessons-contract:start -->";
pub(super) const CONTRACT_END: &str = "<!-- agentsmesh:lessons-contract:end -->";

/// The text between the marks.
pub const PROCEDURAL_RULE: &str = include_str!("rule.md").trim_ascii_end();
/// Older wordings, the newest first.
const OLD_RULES: [&str; 4] = [
    include_str!("old-rule-0.md").trim_ascii_end(),
    include_str!("old-rule-1.md").trim_ascii_end(),
    include_str!("old-rule-2.md").trim_ascii_end(),
    include_str!("old-rule-3.md").trim_ascii_end(),
];

/// The rule for a project that keeps its lessons in `place`.
pub(super) fn rule_for(place: Place) -> String {
    PROCEDURAL_RULE.replace(Place::AgentsMesh.graph(), place.graph())
}

static OPENER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^---[ \t]*\r?\n", ""));
static CLOSER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^---[ \t]*\r?$", "m"));

/// Brings the block in the root rule up to date and tells whether the file changed. A missing file is made.
pub(super) fn update_root_rule(root: &str, place: Place) -> Result<bool> {
    let path = join(root, ROOT_RULE_PATH);
    let current = if fs::exists(&path) {
        fs::read_utf8(&path)?
    } else {
        NEW_ROOT_RULE.to_string()
    };
    let wanted = format!("{}\n", append_paragraph(&current, place));
    if same_lines(&wanted, &current) {
        return Ok(false);
    }
    write_inside(root, &path, &wanted)?;
    Ok(true)
}

/// A root rule with the current block below its front matter. Blocks and pasted copies that were there go.
pub fn append_paragraph(content: &str, place: Place) -> String {
    let block = format!("{CONTRACT_START}\n{}\n{CONTRACT_END}", rule_for(place));
    let rest = strip_paragraph(content);
    let (front, body) = split_front_matter(&rest);
    [front, &block, body].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n")
}

fn strip_paragraph(content: &str) -> String {
    let of_agentsmesh = [PROCEDURAL_RULE.replace("oncebit ", "agentsmesh lessons "), OLD_RULES[0].replace("oncebit lessons", "agentsmesh lessons")];
    let pasted = [PROCEDURAL_RULE].into_iter().chain(of_agentsmesh.iter().map(String::as_str)).chain(OLD_RULES);
    let rest = trim(&strip_blocks(content)).to_string();
    let rest = pasted.fold(rest, |text, rule| text.replacen(&format!("\n\n{rule}"), "", 1).replacen(rule, "", 1));
    trim(&rest).to_string()
}

fn strip_blocks(content: &str) -> String {
    let mut kept = String::new();
    let mut rest = content;
    while let Some((before, block)) = rest.split_once(CONTRACT_START) {
        let Some((_, after)) = block.split_once(CONTRACT_END) else { break };
        kept += before;
        rest = after;
    }
    kept + rest
}

/// The front matter as it is written, empty when there is none, and the text below it.
fn split_front_matter(content: &str) -> (&str, &str) {
    let end = |pattern: &Regex, text: &str| pattern.find_at(text, 0)?.first().copied().flatten().map(|(_, end)| end);
    let front = end(&OPENER, content).and_then(|start| Some(start + end(&CLOSER, &content[start..])?));
    let (front, body) = content.split_at(front.unwrap_or(0));
    (front, trim(body))
}
