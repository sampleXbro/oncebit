//! One entry in the hooks of an agent: whether it starts Oncebit, and how it comes up to date.
use super::agents::Agent;
use crate::js::text::trim;
use crate::js::{Json, Map, Regex};
use std::sync::LazyLock;

/// A command that starts the hook, by its name or its path: `oncebit hook`, or an older form of it.
static OURS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(.*[/\\\s"'])?oncebit(\.exe|\.cmd)?["']?\s+((agentsmesh\s+)?lessons\s+)?hook(\s*[;&|<>].*|\s+\d[<>].*|\s*)$"#, "")
});
/// The one of AgentsMesh. Both would show the same rules.
static OF_AGENTSMESH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(npx\s+(-\S+\s+)*)?agentsmesh\s+lessons\s+hook$", ""));
static PROGRAM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.*[/\\])?oncebit(\.exe|\.cmd)?$", ""));
/// A line that starts nothing else.
static ONLY_OURS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(&\s*)?(npx\s+(-\S+\s+)*)?("[^"]*"|'[^']*'|[^\s"';&|<>]+)\s+hook(\s*;\s*exit \$LASTEXITCODE)?$"#, "")
});

/// The fields with a line for a shell.
const LINES: [&str; 3] = ["command", "bash", "powershell"];

/// Brings an entry up to date when it starts our hook, or the one of AgentsMesh, and tells whether it did. The program
/// stays where the user has it: only the words behind it change.
pub(super) fn refresh(entry: &mut Map<Json>, agent: &Agent, apart: bool) -> bool {
    let lines = LINES.map(|field| entry.get(field).and_then(Json::as_str).map(|line| trim(line).to_string()));
    if entry.get("args").is_some_and(|args| args.as_arr().is_some()) && lines[0].as_deref().is_some_and(|program| PROGRAM.is_match(program)) {
        let words: Vec<&str> = entry.get("args").and_then(Json::as_arr).into_iter().flatten().filter_map(Json::as_str).collect();
        match words[..] {
            ["hook"] => {}
            ["lessons", "hook"] | ["agentsmesh", "lessons", "hook"] => drop(entry.insert("args", Json::strings(["hook"]))),
            _ => return false,
        }
        return true;
    }
    if lines.iter().flatten().any(|line| OF_AGENTSMESH.is_match(line)) {
        ["args", "bash", "powershell"].iter().for_each(|field| drop(entry.remove(field)));
        agent.command(apart).into_iter().for_each(|(field, value)| drop(entry.insert(field, value)));
        return true;
    }
    let mut is_ours = false;
    for (field, line) in LINES.into_iter().zip(lines) {
        let Some(groups) = line.as_deref().and_then(|line| OURS.find_at(line, 0)) else { continue };
        is_ours = true;
        if let (Some(line), Some((from, to))) = (line, groups[3]) {
            entry.insert(field, Json::Str(format!("{}{}", &line[..from], &line[to..])));
        }
    }
    is_ours
}

/// Whether the entry does nothing but start our hook.
pub(super) fn is_only_ours(entry: &Map<Json>) -> bool {
    entry.contains_key("args") || LINES.iter().filter_map(|field| entry.get(field)?.as_str()).all(|line| ONLY_OURS.is_match(trim(line)))
}

/// For which calls an entry runs.
pub(super) struct Scope {
    matcher: Option<String>,
    condition: Option<Json>,
}

impl Scope {
    /// The matcher stands in the group, or in the entry itself.
    pub(super) fn of(group: Option<&Json>, entry: &Map<Json>) -> Self {
        let matcher = group.or(entry.get("matcher")).and_then(Json::as_str).filter(|matcher| !matches!(*matcher, "" | "*"));
        Self { matcher: matcher.map(str::to_string), condition: entry.get("if").cloned() }
    }

    /// Whether it runs for every call of the other one.
    pub(super) fn covers(&self, other: &Self) -> bool {
        let names = |matcher: &str| matcher.split('|').map(str::to_string).collect::<Vec<_>>();
        let has_all = match (&self.matcher, &other.matcher) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(all), Some(some)) => all == some || names(some).iter().all(|name| names(all).contains(name)),
        };
        has_all && (self.condition.is_none() || self.condition == other.condition)
    }
}
