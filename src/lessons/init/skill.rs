//! The manual for agents, a skill with the details that the rule block leaves out. Like the block it is ours:
//! each setup brings it up to date.
use super::{FileChange, same_lines};
use crate::lessons::error::Result;
use crate::lessons::graph::place::Place;
use crate::sys::{contain::write_inside, fs};

/// Here `agentsmesh generate` finds it.
pub(super) const SKILL_PATH: &str = ".agentsmesh/skills/lessons/SKILL.md";
const SKILL_FILE: &str = include_str!("SKILL.md");

fn text(place: Place) -> String {
    SKILL_FILE.replace(Place::AgentsMesh.graph(), place.graph())
}

/// The manual for a project that keeps its rules in `place` and has no AgentsMesh.
pub(super) fn manual(place: Place) -> String {
    text(place).replacen("name: lessons", "name: oncebit", 1)
}

pub(super) fn update_skill(root: &str, path: &str, place: Place) -> Result<FileChange> {
    let wanted = text(place);
    let change = if !fs::exists(path) {
        FileChange::Created
    } else if same_lines(&fs::read_text(path)?, &wanted) {
        return Ok(FileChange::Kept);
    } else {
        FileChange::Updated
    };
    write_inside(root, path, &wanted)?;
    Ok(change)
}
