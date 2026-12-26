//! What a team should know about the recall hooks in its `hooks.yaml`.
use super::hook_scaffold::{is_managed_command, HOOKS_FILE, RECALL_HOOK_COMMAND};
use crate::js::text::trim;
use crate::js::Json;
use crate::sys::fs::read_text;
use crate::sys::path::join;
use crate::yaml::parse;

/// One line for the team when recall hooks are wired: they are out of date, or they need our program on PATH.
pub fn recall_hook_team_hint(root: &str) -> Option<String> {
    let commands = wired_commands(root)?;
    let stale = commands.iter().find(|command| *command != RECALL_HOOK_COMMAND);
    Some(match stale {
        Some(stale) => format!(
            "Lessons recall hooks run `{stale}`, but this project now calls `{RECALL_HOOK_COMMAND}`; \
             re-run 'oncebit init --lessons' to update them."
        ),
        None if commands.is_empty() => return None,
        None => "Lessons recall hooks call oncebit from PATH: teammates without it will not get lesson recall.".into(),
    })
}

/// The commands of the recall entries that a setup wrote. `None` when the file cannot be read.
fn wired_commands(root: &str) -> Option<Vec<String>> {
    let hooks = parse(&read_text(&join(root, HOOKS_FILE)).ok()?).ok()?;
    let entries = hooks.as_obj()?.values().filter_map(Json::as_arr).flatten();
    let commands = entries.filter_map(|entry| entry.get("command")?.as_str());
    Some(commands.filter(|command| is_managed_command(command)).map(|command| trim(command).to_string()).collect())
}
