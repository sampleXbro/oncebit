//! The block that makes an agent recall and capture, in the file with instructions that this agent reads. The text of
//! the user around it stays.
use super::agents::Agent;
use super::contract::{CONTRACT_END, CONTRACT_START, rule_for};
use crate::js::{Json, parse_json, text::{strip_bom, trim_end}};
use crate::lessons::graph::place::Place;
use crate::sys::{fs, path::{dirname, join, normalize}};
use std::ops::Range;

const START: &str = "<!-- oncebit:start -->";
const END: &str = "<!-- oncebit:end -->";
const SHARED: &str = "AGENTS.md";
/// Where the first versions put the block. `CLAUDE.md` imports it there.
const ROOT_RULE: &str = ".agentsmesh/rules/_root.md";

/// All that a new `CLAUDE.md` needs next to an `AGENTS.md`.
pub(super) const IMPORT_SHARED: &str = "@AGENTS.md\n";

/// The files that need the block, relative to the project, and files whose block moved there.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Homes {
    pub with: Vec<String>,
    pub without: Vec<String>,
    /// A new file that only imports `AGENTS.md`.
    pub importer: Option<&'static str>,
}

pub(super) fn homes(root: &str, agents: &[&Agent]) -> Homes {
    let mut homes = Homes::default();
    let has = |name: &str| fs::exists(&join(root, name));
    let shares = agents.iter().any(|agent| !matches!(agent.name, "claude" | "gemini"));
    // Next to a personal file Claude Code reads no `AGENTS.md`, and a `CLAUDE.md` with the block would hide it from the others.
    let hides_shared = !has("CLAUDE.md") && !has(".claude/CLAUDE.md") && has("CLAUDE.local.md") && (has(SHARED) || shares);
    let mut read = |own: Option<&str>, home: String| {
        homes.without.extend(own.filter(|own| *own != home).map(str::to_string));
        if !homes.with.contains(&home) {
            homes.with.push(home);
        }
    };
    for agent in agents {
        match agent.name {
            "claude" if hides_shared => read(None, SHARED.into()),
            "claude" => {
                let own = claude_file(root, shares);
                read(Some(own), imported(root, own).unwrap_or_else(|| own.into()));
            }
            "gemini" => {
                let own = gemini_file(root);
                read(Some("GEMINI.md"), imported(root, &own).unwrap_or(own));
            }
            _ => read(None, SHARED.into()),
        }
    }
    homes.importer = Some("CLAUDE.md").filter(|_| hides_shared && agents.iter().any(|agent| agent.name == "claude"));
    homes.without.retain(|file| file != SHARED && !homes.with.contains(file));
    homes
}

/// Claude Code reads `AGENTS.md` only while there is no file of its own, a personal one included.
fn claude_file(root: &str, shares: bool) -> &'static str {
    let has = |name: &str| fs::exists(&join(root, name));
    match () {
        _ if has("CLAUDE.md") => "CLAUDE.md",
        _ if has(".claude/CLAUDE.md") => ".claude/CLAUDE.md",
        _ if has("CLAUDE.local.md") => "CLAUDE.md",
        _ if has(SHARED) || shares => SHARED,
        _ => "CLAUDE.md",
    }
}

/// The shared file that this one brings into the context.
fn imported(root: &str, name: &str) -> Option<String> {
    let text = fs::read_text(&join(root, name)).ok()?;
    let mut is_code = false;
    let prose = text.lines().filter(|line| {
        let is_fence = ["```", "~~~"].iter().any(|fence| line.trim_start().starts_with(fence));
        is_code ^= is_fence;
        !is_code && !is_fence
    });
    // Every second part of a line is between two backticks.
    let words = prose.flat_map(|line| line.split('`').step_by(2)).flat_map(str::split_whitespace);
    // The path starts at the folder of the file.
    let mut files = words.filter_map(|word| Some(normalize(&join(&dirname(name), word.strip_prefix('@')?))));
    files.find(|file| file == SHARED || file == ROOT_RULE && fs::exists(&join(root, ROOT_RULE)))
}

/// Gemini CLI reads the files that its settings name instead of `GEMINI.md`.
fn gemini_file(root: &str) -> String {
    let settings = fs::read_text(&join(root, ".gemini/settings.json")).ok().and_then(|text| parse_json(strip_bom(&text)).ok()).unwrap_or(Json::Null);
    let names = settings.get("context").and_then(|context| context.get("fileName")).or(settings.get("contextFileName"));
    let names: Vec<&str> = names.map_or(&[][..], |names| names.as_arr().unwrap_or(std::slice::from_ref(names))).iter().filter_map(Json::as_str).collect();
    let is_plain = |name: &&str| !name.is_empty() && !name.contains(['/', '\\', ':']) && !name.starts_with('.');
    let known = [SHARED, "GEMINI.md"].into_iter().find(|known| names.contains(known));
    known.or_else(|| names.iter().copied().find(is_plain)).unwrap_or("GEMINI.md").to_string()
}

/// The text between the marks for a project that keeps its rules in `place`.
fn rule(place: Place) -> String {
    let rule = rule_for(place);
    rule.replace("`lessons` skill", "`oncebit` skill")
}

/// The file with the current block, in the place of an older one or at the end.
pub(super) fn with_block(text: &str, place: Place) -> Result<String, String> {
    let line_end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let block = format!("{START}\n{}\n{END}", rule(place)).replace('\n', line_end);
    Ok(match block_in(text)? {
        Some(place) => format!("{}{block}{}", &text[..place.start], &text[place.end..]),
        None if trim_end(text).is_empty() => format!("{block}{line_end}"),
        None => format!("{}{line_end}{line_end}{block}{line_end}", trim_end(text)),
    })
}

/// The file without a block, and without the gap in front of it.
pub(super) fn without_block(text: &str) -> Result<String, String> {
    let Some(place) = block_in(text)? else { return Ok(text.into()) };
    let (before, after) = (trim_end(&text[..place.start]), &text[place.end..]);
    Ok(format!("{before}{after}"))
}

/// Where the block is, with our marks or with the ones of AgentsMesh. A mark has a line of its own.
fn block_in(text: &str) -> Result<Option<Range<usize>>, String> {
    let is_alone = |at: usize, mark: &str| {
        let (before, after) = (text[..at].rsplit('\n').next(), text[at + mark.len()..].split('\n').next());
        [before, after].into_iter().flatten().all(|rest| rest.trim().is_empty())
    };
    let places = |mark: &str| text.match_indices(mark).map(|(at, _)| at).filter(|at| is_alone(*at, mark)).collect::<Vec<_>>();
    for (start, end) in [(START, END), (CONTRACT_START, CONTRACT_END)] {
        let (starts, ends) = (places(start), places(end));
        match (&starts[..], &ends[..]) {
            ([], []) => {}
            ([from], [to]) if from < to => return Ok(Some(*from..to + end.len())),
            _ => return Err(format!("its marks `{start}` and `{end}` are not one pair")),
        }
    }
    Ok(None)
}
