//! The manual for agents, a skill with the details that the rule block leaves out. Like the block it is ours:
//! each setup brings it up to date.
use super::FileChange;
use crate::lessons::error::Result;
use crate::sys::{contain::write_inside, fs};

pub(super) const SKILL_PATH: &str = ".agentsmesh/skills/lessons/SKILL.md";
const SKILL_FILE: &str = include_str!("SKILL.md");

pub(super) fn update_skill(root: &str, path: &str) -> Result<FileChange> {
    let change = if !fs::exists(path) {
        FileChange::Created
    } else if fs::read_text(path)? == SKILL_FILE {
        return Ok(FileChange::Kept);
    } else {
        FileChange::Updated
    };
    write_inside(root, path, SKILL_FILE)?;
    Ok(change)
}
