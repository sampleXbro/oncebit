//! Connects agents to Oncebit: the hooks, the manual as a skill, and the instructions. A file that cannot be changed safely
//! stays as it is, and a warning says what to do. The other files are written anyway.
use super::agents::Agent;
use super::hooks_json::with_hooks;
use super::instructions::{IMPORT_SHARED, homes, with_block, without_block};
use super::{FileChange, same_lines, skill};
use crate::lessons::graph::place::Place;
use crate::sys::{contain::write_inside, fs, launcher::needs_a_shell, path::join};

/// How to do by hand what a setup could not do.
const GUIDE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/lessons.md#connect-an-agent-by-hand");

#[derive(Debug, Default, PartialEq)]
pub(super) struct Connected {
    pub files: Vec<(String, FileChange)>,
    pub warnings: Vec<String>,
}

pub(super) fn connect(root: &str, place: Place, agents: &[&Agent]) -> Connected {
    let mut done = Connected::default();
    let apart = cfg!(windows) && !needs_a_shell("oncebit");
    for agent in agents {
        done.edit(root, agent.hooks_file, |text| Ok(with_hooks(text, agent, apart)?.unwrap_or_else(|| text.into())));
        done.edit(root, &format!("{}/oncebit/SKILL.md", agent.skills), |_| Ok(skill::manual(place)));
    }
    let homes = homes(root, agents);
    homes.with.iter().for_each(|file| done.edit(root, file, |text| with_block(text, place)));
    if let Some(file) = homes.importer {
        done.edit(root, file, |_| Ok(IMPORT_SHARED.into()));
    }
    for file in homes.without.iter().filter(|file| fs::exists(&join(root, file))) {
        done.edit(root, file, without_block);
    }
    done
}

impl Connected {
    /// Writes the new text of a file. An empty text stands for a missing file.
    fn edit(&mut self, root: &str, name: &str, change: impl Fn(&str) -> Result<String, String>) {
        let path = join(root, name);
        let edited = || {
            let text = if fs::exists(&path) || fs::is_link(&path) { Some(fs::read_utf8(&path).map_err(|fail| fail.message)?) } else { None };
            let new = change(text.as_deref().unwrap_or_default())?;
            if text.as_deref().is_some_and(|text| same_lines(text, &new)) {
                return Ok(FileChange::Kept);
            }
            write_inside(root, &path, &new).map_err(|fail| fail.message)?;
            Ok(if text.is_none() { FileChange::Created } else { FileChange::Updated })
        };
        match edited() {
            Ok(change) => self.files.push((path, change)),
            Err(reason) => {
                let reason: String = reason;
                self.warnings.push(format!(
                    "Left {name} as it is: {}. Fix this and run `oncebit init` again, or add the lines by hand: {GUIDE}",
                    reason.trim_end_matches('.')
                ));
            }
        }
    }
}
