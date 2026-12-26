//! Setting up lessons in a project. A second setup changes nothing: what the user owns is made only when it is
//! missing, and what we manage is brought up to date.
pub mod contract;
pub mod hook_hint;
pub mod hook_scaffold;
pub mod hooks_feature;
pub mod ignores;
pub mod skill;

use super::error::Result;
use super::graph::{dir_guard::assert_lessons_dir_inside_project, mutate::mutate_graph_locked, paths::lessons_paths};
use super::legacy::auto_migrate::maybe_auto_migrate;
use super::recall::config::default_config;
use super::union::driver::{DriverSetup, GITATTRIBUTES_ENTRY, ensure_merge_driver};
use crate::js::to_json_pretty;
use crate::sys::{contain::write_inside, fs, git_files::ensure_gitattributes_entries, path::join};
use hook_scaffold::{HookOutcome, TEMPLATE_HOOKS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChange {
    Created,
    /// One of our files had another text.
    Updated,
    Kept,
}

/// What a setup did.
#[derive(Clone, Debug, PartialEq)]
pub struct InitReport {
    /// The graph, the settings and the manual by their absolute paths.
    pub files: Vec<(String, FileChange)>,
    pub root_rule_updated: bool,
    pub recall_hook: HookOutcome,
    pub gitignore_updated: bool,
    pub gitattributes_updated: bool,
    pub merge_driver: DriverSetup,
    /// Why the recall hook cannot reach any tool.
    pub hooks_feature_warning: Option<String>,
    pub recall_hook_team_hint: Option<String>,
}

impl InitReport {
    pub fn files(&self, change: FileChange) -> impl Iterator<Item = &str> {
        self.files.iter().filter(move |(_, of_file)| *of_file == change).map(|(path, _)| path.as_str())
    }
}

/// Sets up everything that recall and capture need in the folder `root`.
pub fn init_lessons(root: &str) -> Result<InitReport> {
    assert_lessons_dir_inside_project(root)?;
    let paths = lessons_paths(root);
    let skill = join(root, skill::SKILL_PATH);
    fs::make_dirs(&paths.base)?;
    let graph = make_graph(root, &paths.graph)?;
    let config = make_config(root, &paths.config)?;
    let manual = skill::update_skill(root, &skill)?;
    // The fields are filled in this order.
    Ok(InitReport {
        files: vec![(paths.graph, graph), (paths.config, config), (skill, manual)],
        root_rule_updated: contract::update_root_rule(root)?,
        recall_hook: hook_scaffold::wire_recall_hook(root, Some(TEMPLATE_HOOKS))?,
        gitignore_updated: ignores::ignore_runtime_files(root)?,
        gitattributes_updated: ensure_gitattributes_entries(root, &[GITATTRIBUTES_ENTRY])?,
        merge_driver: ensure_merge_driver(root),
        hooks_feature_warning: hooks_feature::hooks_feature_off_warning(root),
        recall_hook_team_hint: hook_hint::recall_hook_team_hint(root),
    })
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

/// Writes every setting with its default, so that people can see and change them.
fn make_config(root: &str, path: &str) -> Result<FileChange> {
    if fs::exists(path) {
        return Ok(FileChange::Kept);
    }
    write_inside(root, path, &format!("{}\n", to_json_pretty(&default_config())))?;
    Ok(FileChange::Created)
}
