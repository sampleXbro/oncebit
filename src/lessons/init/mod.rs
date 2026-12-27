//! Setting up lessons in a project. A second setup changes nothing: what the user owns is made only when it is
//! missing, and what we manage is brought up to date.
pub mod agents;
mod connect;
mod entry;
pub mod hooks_json;
pub mod ignores;
pub mod instructions;
mod json_text;
mod skill;

use crate::host::ME;
use super::error::Result;
use super::graph::paths::{find_lessons_root, lessons_paths};
use super::graph::{dir_guard::assert_lessons_dir_inside_project, mutate::mutate_graph, place};
use super::recall::config::default_config;
use super::union::driver::{ATTRIBUTE, DriverSetup, ensure_merge_driver};
use crate::js::to_json_pretty;
use crate::sys::{contain::write_inside, fs, git_files::ensure_gitattributes_entries, path::{dirname, join}};
use agents::{AGENTS, Agent};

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
    /// The agents that were connected, each one in its own files.
    pub agents: Vec<&'static Agent>,
    /// What the user should look at.
    pub warnings: Vec<String>,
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
    let agents = match chosen {
        // Each one once and in the order of the table, whatever the user typed.
        Some(chosen) => AGENTS.into_iter().filter(|agent| chosen.contains(agent)).collect(),
        None => agents::agents_of(root),
    };
    let connected = connect::connect(root, &agents);
    files.extend(connected.files);
    let mut warnings = connected.warnings;
    warnings.extend(upper_rules_warning(root).filter(|_| graph == FileChange::Created));
    let git_files = [place::ignore_file(), place::attributes_file()].map(|name| join(root, name));
    let is_there = git_files.each_ref().map(|path| fs::exists(path));
    let gitignore_updated = ignores::ignore_runtime_files(root)?;
    let gitattributes_updated = ensure_gitattributes_entries(root, place::attributes_file(), &[ATTRIBUTE])?;
    for ((path, was_there), is_updated) in git_files.into_iter().zip(is_there).zip([gitignore_updated, gitattributes_updated]) {
        files.push((path, match (is_updated, was_there) {
            (true, true) => FileChange::Updated,
            (true, false) => FileChange::Created,
            _ => FileChange::Kept,
        }));
    }
    warnings.extend(ignores::hidden_graph_warning(root));
    Ok(InitReport { files, gitignore_updated, gitattributes_updated, merge_driver: ensure_merge_driver(root), agents, warnings })
}

fn make_graph(root: &str, path: &str) -> Result<FileChange> {
    if fs::exists(path) {
        return Ok(FileChange::Kept);
    }
    // Under the lock: another program may be writing the first graph right now.
    mutate_graph(root, None, |_| Ok(()))?;
    Ok(FileChange::Created)
}

/// Whoever starts it one folder too deep must not wonder where the rules are.
fn upper_rules_warning(root: &str) -> Option<String> {
    if fs::exists(&join(root, ".git")) {
        return None;
    }
    let upper = find_lessons_root(&dirname(root))?;
    let graph = join(&upper, place::graph());
    Some(format!(
        "This folder now has rules of its own, so the ones in {graph} do not count here. If you want those, delete the new files in \
         this folder and run `{ME} init` in {upper}."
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
