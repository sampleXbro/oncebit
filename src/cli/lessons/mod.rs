//! The commands that work on the rules of a project.
pub mod add;
pub mod curate;
pub mod hook;
pub mod import_md;
pub mod journal;
pub mod merge_driver;
pub mod prune;
pub mod query;
mod query_render;
pub mod resolve;
pub mod show;
pub mod stats;
pub mod topics;
pub mod validate;

use super::flags::Flags;
use super::outcome::Outcome;
use super::parse::Parsed;
use super::spec::Command;
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::graph::paths::{lessons_activated, lessons_setup_hint, resolve_lessons_root};
use crate::lessons::graph::{problem, root::is_home_directory, store};
use crate::lessons::legacy::auto_migrate::maybe_auto_migrate;

/// What a command gets.
pub struct Call<'a> {
    pub command: &'static Command,
    pub flags: &'a Flags,
    pub args: &'a [String],
    pub root: &'a str,
    pub cwd: &'a str,
    /// An old YAML store was imported just now.
    pub migrated: bool,
    /// Why that import failed; only `query` goes on after it.
    pub migration_error: Option<String>,
}

impl<'a> Call<'a> {
    pub fn arg(&self, at: usize) -> Option<&'a str> {
        self.args.get(at).map(String::as_str)
    }
}

const HOME_REFUSAL: &str = "This is your home folder, not a project. Run this inside your project (set it up once with \
    `oncebit init`).";

/// The advice for a project where agents were never told to recall.
fn setup_hint(root: &str) -> Option<&'static str> {
    (!lessons_activated(root)).then(lessons_setup_hint)
}

/// `1 lesson`, `2 lessons`.
fn counted(number: usize, noun: &str) -> String {
    format!("{number} {noun}{}", if number == 1 { "" } else { "s" })
}

/// Input that is refused before anything happens.
fn refused(message: impl Into<String>) -> Outcome {
    Outcome::failed(2, message, Json::Null)
}

/// Runs a command whose line is checked already.
pub fn run(command: &'static Command, parsed: &Parsed, cwd: &str) -> Result<Outcome> {
    let name = command.name;
    // The hook finds its project from the payload, the merge driver gets its files from Git.
    let own_place = matches!(name, "hook" | "merge-driver");
    let root = if own_place { cwd.to_string() } else { resolve_lessons_root(cwd) };
    if matches!(name, "add" | "import") && is_home_directory(&root) {
        return Ok(refused(HOME_REFUSAL));
    }
    let call = Call { command, flags: &parsed.flags, args: &parsed.args, root: &root, cwd, migrated: false, migration_error: None };
    let result = dispatch(name, call);
    if own_place || matches!(name, "query" | "validate" | "resolve") {
        return result;
    }
    // A failure caused by an unreadable graph gets the shared diagnosis, not parser text.
    let failed = result.as_ref().map_or(true, |done| done.exit == 1 && done.error.is_some());
    let problem = failed.then(|| problem::problem_from_load(&root, &store::load_resilient(&root))).flatten();
    match (problem, result) {
        (None, result) => result,
        (Some(problem), Ok(done)) => Ok(Outcome { error: Some(problem.message), code: None, ..done }),
        (Some(problem), Err(_)) => Ok(Outcome::failed(1, problem.message, Json::Null)),
    }
}

fn dispatch(name: &str, mut call: Call) -> Result<Outcome> {
    // Import an old YAML store first, so a new graph never leaves it behind. These skip it: the
    // hook must not delete files unseen, and the merge commands work on a conflicted graph.
    if !matches!(name, "import" | "resolve" | "merge-driver" | "hook") {
        match maybe_auto_migrate(call.root) {
            Ok(migrated) => call.migrated = migrated,
            Err(e) if name == "query" => call.migration_error = Some(e.message),
            Err(e) => return Err(e),
        }
    }
    match name {
        "query" => query::run(&call),
        "add" => add::run(&call),
        "topics" => topics::run(&call),
        "show" => show::run(&call),
        "deprecate" => curate::deprecate(&call),
        "merge" => curate::merge(&call),
        "untrigger" => curate::untrigger(&call),
        "strip-markers" => curate::strip_markers(&call),
        "list" => journal::run(&call),
        "validate" => validate::run(&call),
        "resolve" => resolve::run(&call),
        "stats" => stats::run(&call),
        "prune" => prune::run(&call),
        "import" => import_md::run(&call),
        "hook" => hook::run(&call),
        "merge-driver" => merge_driver::run(&call),
        _ => Ok(refused(super::check::unknown_command(name))),
    }
}
