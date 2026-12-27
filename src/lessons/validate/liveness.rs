//! Triggers of active lessons that fire never, too seldom or always.
use crate::host::ME;
use crate::js::text::is_word;
use crate::lessons::finding::Finding;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::glob::breadth::is_broad_file_glob;
use crate::lessons::glob::get_glob_matcher;
use crate::lessons::glob::liveness::{MissingGlobState, missing_glob_state};
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::matching::command_breadth::is_broad_command_pattern;
use crate::lessons::text::rule_line::safe_rule_line;
use std::collections::HashSet;

/// A name from Git can hold line breaks and codes for the terminal.
const MAX_NAME: usize = 300;

/// File globs that match no file on disk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobLiveness<'g> {
    /// The Git history renamed or deleted what they matched, so they can go.
    pub dead: HashSet<&'g str>,
    /// Nothing proves that: the file may be new, ignored or on another branch. They stay.
    pub pending: HashSet<&'g str>,
}

fn active_trigger_ids(graph: &Graph) -> HashSet<&str> {
    let active = graph.lessons.values().filter(|lesson| lesson.is_active());
    active.flat_map(|lesson| &lesson.triggers).map(String::as_str).collect()
}

/// Id and pattern of each trigger of this kind that an active lesson uses.
pub fn active_triggers(graph: &Graph, kind: TriggerKind) -> impl Iterator<Item = (&str, &str)> {
    let active = active_trigger_ids(graph);
    let triggers = graph.triggers.iter().filter(move |(id, trigger)| trigger.kind == kind && active.contains(id));
    triggers.map(|(id, trigger)| (id, trigger.pattern.as_str()))
}

/// Looks for the files of each glob of an active lesson, or of the triggers `only`. Git is asked
/// when some glob matches nothing on disk.
pub fn file_glob_liveness<'g>(graph: &'g Graph, files: &ProjectFiles, only: Option<&[String]>) -> GlobLiveness<'g> {
    let wanted = only.map_or_else(|| active_trigger_ids(graph), |ids| ids.iter().map(String::as_str).collect());
    let mut found = GlobLiveness::default();
    for (id, trigger) in graph.triggers.iter() {
        // A glob that recall refuses has a finding of its own.
        if trigger.kind != TriggerKind::FileGlob || !wanted.contains(id) || get_glob_matcher(&trigger.pattern).is_none() {
            continue;
        }
        if matching_files(&trigger.pattern, files).next().is_some() {
            continue;
        }
        match missing_glob_state(&trigger.pattern, files.history()) {
            MissingGlobState::Dead => found.dead.insert(id),
            MissingGlobState::Pending => found.pending.insert(id),
            MissingGlobState::Live => false,
        };
    }
    found
}

fn matching_files<'f>(pattern: &str, files: &'f ProjectFiles) -> impl Iterator<Item = &'f String> {
    let matcher = get_glob_matcher(pattern);
    files.paths.iter().filter(move |path| matcher.as_ref().is_some_and(|matcher| matcher.test(path, None)))
}

pub fn file_glob_match_count(pattern: &str, files: &ProjectFiles) -> usize {
    matching_files(pattern, files).count()
}

pub fn dead_globs(graph: &Graph, files: &ProjectFiles, findings: &mut Vec<Finding>) {
    let dead = file_glob_liveness(graph, files, None).dead;
    for (id, trigger) in graph.triggers.iter().filter(|(id, _)| dead.contains(id)) {
        let message = format!(
            "file_glob trigger \"{id}\" ({}) matches no file, and git history shows its path was renamed or deleted — the \
             lesson is unreachable via this trigger. Re-point it at the current path, or detach it with `{ME} untrigger`, or \
             run `{ME} prune --apply`.{}",
            trigger.pattern,
            new_name(&trigger.pattern, files)
        );
        findings.push(Finding::warning("DEAD_FILE_GLOB", message).trigger(id));
    }
}

/// Says where the file is now, so nobody has to search for it. A glob is no path of the history.
pub(super) fn new_name(pattern: &str, files: &ProjectFiles) -> String {
    let now = files.history().and_then(|history| history.successor(pattern));
    now.map_or_else(String::new, |now| format!(" Git shows that the file is now \"{}\".", safe_rule_line(now, MAX_NAME)))
}

/// `^pnpm test` misses the same task when an agent types `npx vitest`.
pub fn runner_anchored(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, pattern) in active_triggers(graph, TriggerKind::CommandPattern).filter(|(_, pattern)| starts_with_runner(pattern)) {
        let message = format!(
            "command_pattern trigger \"{id}\" ({pattern}) is anchored to one runner — it won't fire for the same task via \
             another runner (e.g. `npx` vs `pnpm`). Drop the `^<runner>` anchor and key on the task (e.g. `\\bvitest\\b`)."
        );
        findings.push(Finding::warning("RUNNER_ANCHORED_PATTERN", message).trigger(id));
    }
}

/// `^\^(pnpm|npm|npx|yarn|bun)\b`
fn starts_with_runner(pattern: &str) -> bool {
    let rest = ["^pnpm", "^npm", "^npx", "^yarn", "^bun"].iter().find_map(|runner| pattern.strip_prefix(runner));
    rest.is_some_and(|rest| !rest.starts_with(is_word))
}

pub fn broad_commands(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, pattern) in active_triggers(graph, TriggerKind::CommandPattern).filter(|(_, pattern)| is_broad_command_pattern(pattern)) {
        let message = format!(
            "command_pattern trigger \"{id}\" ({pattern}) matches nearly every command, so the lesson fires on every recall. \
             Key it on the action (e.g. `\\bgit commit\\b`), or detach it with `{ME} untrigger`."
        );
        findings.push(Finding::warning("BROAD_COMMAND_PATTERN", message).trigger(id));
    }
}

/// Such a glob fires on nearly every edit and takes the place of the rule about the file.
pub fn broad_globs(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, pattern) in active_triggers(graph, TriggerKind::FileGlob).filter(|(_, pattern)| is_broad_file_glob(pattern)) {
        let message = format!(
            "file_glob trigger \"{id}\" ({pattern}) matches most of the repository, so it outranks nothing and crowds the \
             recall budget. Narrow it to the directory or file class the rule is really about, or detach it with `{ME} \
             untrigger`."
        );
        findings.push(Finding::warning("BROAD_FILE_GLOB", message).trigger(id));
    }
}
