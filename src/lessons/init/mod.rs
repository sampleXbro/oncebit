//! Setting up lessons in a project. A second setup changes nothing: what the user owns is made only when it is
//! missing, and what we manage is brought up to date.
pub mod agents;
mod connect;
pub mod contract;
mod entry;
pub mod hook_hint;
pub mod hook_scaffold;
pub mod hooks_feature;
pub mod hooks_json;
pub mod ignores;
mod instructions;
mod json_text;
pub mod skill;

use super::error::Result;
use super::graph::paths::{find_lessons_root, lessons_paths};
use super::graph::{dir_guard::assert_lessons_dir_inside_project, mutate::mutate_graph_locked, place::{Place, two_places_warning}};
use super::legacy::auto_migrate::maybe_auto_migrate;
use super::recall::config::default_config;
use super::union::driver::{DriverSetup, attributes, ensure_merge_driver};
use crate::js::to_json_pretty;
use crate::sys::{contain::write_inside, fs, git_files::ensure_gitattributes_entries, path::{dirname, join}};
use agents::{AGENTS, Agent};
use hook_scaffold::{HookOutcome, TEMPLATE_HOOKS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChange {
    Created,
    /// One of our files had another text.
    Updated,
    Kept,
}

/// What a setup did.
#[derive(Debug, PartialEq)]
pub struct InitReport {
    /// By their absolute paths.
    pub files: Vec<(String, FileChange)>,
    pub gitignore_updated: bool,
    pub gitattributes_updated: bool,
    pub merge_driver: DriverSetup,
    pub tools: Tools,
    /// What the user should look at.
    pub warnings: Vec<String>,
}

/// How the rules reach the agents.
#[derive(Debug, PartialEq)]
pub enum Tools {
    /// `agentsmesh generate` brings the files in `.agentsmesh/` to them.
    AgentsMesh(HostSetup),
    /// Each one is connected in its own files.
    Agents(Vec<&'static Agent>),
}

#[derive(Debug, PartialEq)]
pub struct HostSetup {
    pub root_rule_updated: bool,
    pub recall_hook: HookOutcome,
    /// Why the recall hook cannot reach any tool.
    pub hooks_feature_warning: Option<String>,
    pub recall_hook_team_hint: Option<String>,
}

impl InitReport {
    pub fn files(&self, change: FileChange) -> impl Iterator<Item = &str> {
        self.files.iter().filter(move |(_, of_file)| *of_file == change).map(|(path, _)| path.as_str())
    }
}

/// Sets up everything that recall and capture need in the folder `root`. Without a choice it connects the agents that
/// the project uses.
pub fn init_lessons(root: &str, chosen: Option<&[&'static Agent]>) -> Result<InitReport> {
    assert_lessons_dir_inside_project(root)?;
    let paths = lessons_paths(root);
    fs::make_dirs(&paths.base)?;
    let graph = make_graph(root, &paths.graph)?;
    let config = make_config(root, &paths.config)?;
    let mut files = vec![(paths.graph, graph), (paths.config, config)];
    let mut warnings = Vec::new();
    let place = Place::of(root);
    let tools = if fs::exists(&join(root, "agentsmesh.yaml")) {
        let skill = join(root, skill::SKILL_PATH);
        let manual = skill::update_skill(root, &skill, place)?;
        files.push((skill, manual));
        Tools::AgentsMesh(HostSetup {
            root_rule_updated: contract::update_root_rule(root, place)?,
            recall_hook: hook_scaffold::wire_recall_hook(root, Some(TEMPLATE_HOOKS))?,
            hooks_feature_warning: hooks_feature::hooks_feature_off_warning(root),
            recall_hook_team_hint: hook_hint::recall_hook_team_hint(root),
        })
    } else {
        let agents = match chosen {
            // Each one once and in the order of the table, whatever the user typed.
            Some(chosen) => AGENTS.into_iter().filter(|agent| chosen.contains(agent)).collect(),
            None => agents::agents_of(root),
        };
        let connected = connect::connect(root, place, &agents);
        files.extend(connected.files);
        warnings = connected.warnings;
        warnings.extend(upper_rules_warning(root).filter(|_| graph == FileChange::Created));
        Tools::Agents(agents)
    };
    let (attributes_file, attribute) = attributes(place);
    let is_there = [ignores::ignore_file(place), attributes_file].map(|name| fs::exists(&join(root, name)));
    let gitignore_updated = ignores::ignore_runtime_files(root)?;
    let gitattributes_updated = ensure_gitattributes_entries(root, attributes_file, &[attribute])?;
    if matches!(tools, Tools::Agents(_)) {
        let change = |updated: bool, was_there: bool| match (updated, was_there) {
            (true, true) => FileChange::Updated,
            (true, false) => FileChange::Created,
            _ => FileChange::Kept,
        };
        files.push((join(root, ignores::ignore_file(place)), change(gitignore_updated, is_there[0])));
        files.push((join(root, attributes_file), change(gitattributes_updated, is_there[1])));
    }
    warnings.extend(two_places_warning(root));
    warnings.extend(ignores::hidden_graph_warning(root));
    Ok(InitReport { files, gitignore_updated, gitattributes_updated, merge_driver: ensure_merge_driver(root), tools, warnings })
}

fn make_graph(root: &str, path: &str) -> Result<FileChange> {
    // An empty graph would hide an old store for good, so that is imported first.
    maybe_auto_migrate(root)?;
    if fs::exists(path) {
        return Ok(FileChange::Kept);
    }
    // Under the lock: another program may be writing the first graph right now.
    mutate_graph_locked(root, None, |_| Ok(()))?;
    Ok(FileChange::Created)
}

/// Whoever starts it one folder too deep must not wonder where the rules are.
fn upper_rules_warning(root: &str) -> Option<String> {
    if fs::exists(&join(root, ".git")) {
        return None;
    }
    let upper = find_lessons_root(&dirname(root))?;
    let graph = join(&upper, Place::of(&upper).graph());
    Some(format!(
        "This folder now has rules of its own, so the ones in {graph} do not count here. If you want those, delete the new files in \
         this folder and run `oncebit init` in {upper}."
    ))
}

/// Whether two texts differ at most in their line ends. Git for Windows checks files out with `\r\n`, which is no change to
/// write back.
fn same_lines(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

/// Writes every setting with its default, so that people can see and change them.
fn make_config(root: &str, path: &str) -> Result<FileChange> {
    if fs::exists(path) {
        return Ok(FileChange::Kept);
    }
    write_inside(root, path, &format!("{}\n", to_json_pretty(&default_config())))?;
    Ok(FileChange::Created)
}
