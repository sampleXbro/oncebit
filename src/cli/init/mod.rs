//! `oncebit init`: sets Oncebit up in the current folder, connects the agents and tells what was done.
mod agents;

use crate::host::ME;
use super::flags::{Flags, repeated};
use super::host::is_set;
use super::outcome::{Line, Outcome};
use crate::js::{Json, text::edit_distance};
use crate::lessons::error::Result;
use crate::lessons::init::agents::{AGENTS, Agent, agent};
use crate::lessons::init::{FileChange, InitReport, init_lessons};
use crate::sys::env;

fn home_refusal() -> String {
    format!("This is your home folder, not a project, and its settings belong to all your projects. Run `{ME} init` in the folder of a project.")
}

pub fn run(flags: &Flags, cwd: &str) -> Result<Outcome> {
    let refused = |why: &str| Ok(Outcome::failed(2, why, Json::Null));
    if env::is_home(&env::home_dirs(), cwd) {
        return refused(&home_refusal());
    }
    let chosen = match chosen(&repeated(flags, "agent")) {
        Ok(chosen) => chosen,
        Err(why) => return refused(&why),
    };
    if is_set(flags) && chosen.as_ref().is_none_or(|agents| !agents.is_empty()) {
        return refused("With --folder or --as, init makes the rules and connects no agent: that is the work of your host program. Add `--agent none`.");
    }
    let report = init_lessons(cwd, chosen.as_deref())?;
    Ok(Outcome::ok(agents::data(&report), agents::lines(&report, cwd)))
}

/// The agents of `--agent`, or `None` to connect those that the project uses.
fn chosen(names: &[String]) -> std::result::Result<Option<Vec<&'static Agent>>, String> {
    let names: Vec<&str> = names.iter().flat_map(|names| names.split(',')).map(str::trim).filter(|name| !name.is_empty()).collect();
    match names[..] {
        [] => return Ok(None),
        ["none"] => return Ok(Some(Vec::new())),
        _ => {}
    }
    let find = |name: &&str| agent(&name.to_lowercase()).ok_or_else(|| unknown(name));
    names.iter().map(find).collect::<std::result::Result<_, _>>().map(Some)
}

fn unknown(name: &str) -> String {
    let near = AGENTS.into_iter().find(|agent| edit_distance(agent.name, &name.to_lowercase()) <= 2);
    let hint = near.map_or(String::new(), |agent| format!(" Did you mean {}?", agent.name));
    let known = AGENTS.map(|agent| agent.name).join(", ");
    format!("Unknown agent \"{name}\".{hint} Use {known}, or `none` alone.")
}

/// The names of the files with this change, as a list for scripts.
fn paths(report: &InitReport, change: FileChange) -> Option<Json> {
    Some(Json::strings(report.files(change)))
}

/// What to type next.
fn first_steps() -> [Line; 4] {
    [
        format!("Save a rule:      {ME} add \"<rule>\" --topic <id> --topic-summary \"<line>\" --file \"<glob>\""),
        format!("Ask for rules:    {ME} query --file <path>"),
        format!("Look at them:     {ME} topics, {ME} show <id>, {ME} validate"),
        format!("All commands:     {ME} --help"),
    ]
    .map(Line::Info)
}
