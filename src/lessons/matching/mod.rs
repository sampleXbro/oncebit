//! Which lessons a query reaches.
pub mod action;
pub mod command;
pub mod command_breadth;
pub mod keyword;
pub mod normalize;
pub mod signal;

use super::glob::{cannot_match, get_glob_matcher};
use super::graph::{Graph, Lesson, Trigger, TriggerKind};
use super::types::{Matched, Query, WorkBudget};
use crate::js::text;
use command::get_command_matcher;
use keyword::{QueryWords, keyword_matches};
use std::cell::OnceCell;
use std::cmp::Ordering;
use std::collections::HashSet;

/// The work for all command patterns of one query. An ordinary query needs a tiny part of it.
const COMMAND_MATCH_BUDGET: i64 = 5_000_000;
/// The work for all file globs of one query.
const GLOB_MATCH_BUDGET: i64 = 2_000_000;

/// Tests triggers against one query. The patterns of a kind share their budget, so when a graph uses it
/// up, the triggers that are tested last do not match.
struct QueryMatcher<'q> {
    query: &'q Query,
    /// Split when the first keyword is tested.
    words: OnceCell<QueryWords>,
    commands: WorkBudget,
    /// Without it only the limit for a single glob counts.
    globs: Option<WorkBudget>,
}

impl<'q> QueryMatcher<'q> {
    fn new(query: &'q Query) -> Self {
        Self {
            query,
            words: OnceCell::new(),
            commands: WorkBudget { remaining: COMMAND_MATCH_BUDGET },
            globs: Some(WorkBudget { remaining: GLOB_MATCH_BUDGET }),
        }
    }

    /// A pattern that its matcher refuses never matches.
    fn matches(&mut self, kind: TriggerKind, pattern: &str) -> bool {
        match kind {
            TriggerKind::FileGlob => self.query.file.as_ref().is_some_and(|file| {
                !cannot_match(pattern, file)
                    && get_glob_matcher(pattern).is_some_and(|glob| glob.test(file, self.globs.as_mut()))
            }),
            TriggerKind::CommandPattern => self.query.command.as_ref().is_some_and(|command| {
                get_command_matcher(pattern).is_some_and(|regex| regex.test(command, &mut self.commands))
            }),
            TriggerKind::Keyword => keyword_matches(pattern, self.words.get_or_init(|| QueryWords::new(self.query))),
        }
    }
}

/// The ids of the triggers that match any field of the query.
pub fn matched_triggers<'g>(graph: &'g Graph, query: &Query) -> HashSet<&'g str> {
    let mut matcher = QueryMatcher::new(query);
    let hits = graph.triggers.iter().filter(|(_, trigger)| matcher.matches(trigger.kind, &trigger.pattern));
    hits.map(|(id, _)| id).collect()
}

/// Whether a command alone matches one of these patterns. It must agree with [`matched_triggers`]: a
/// wrong "no" would skip a recall.
pub fn command_could_match(command_patterns: &[String], keyword_patterns: &[String], command: &str) -> bool {
    let query = Query { command: Some(command.to_string()), ..Query::default() };
    let mut matcher = QueryMatcher::new(&query);
    command_patterns.iter().any(|pattern| matcher.matches(TriggerKind::CommandPattern, pattern))
        || keyword_patterns.iter().any(|pattern| matcher.matches(TriggerKind::Keyword, pattern))
}

/// The active lessons with a trigger that matches, by id. Always-on lessons are left out: every task
/// gets them without a trigger.
pub fn query_lessons<'g>(graph: &'g Graph, query: &Query) -> Vec<Matched<'g>> {
    let hits = matched_triggers(graph, query);
    let is_hit = |lesson: &Lesson| lesson.triggers.iter().any(|id| hits.contains(id.as_str()));
    let mut found: Vec<Matched> = active_lessons(graph, false).filter(|matched| is_hit(matched.lesson)).collect();
    found.sort_by(|a, b| text::cmp(a.id, b.id));
    found
}

/// The active always-on lessons, the newest first.
pub fn collect_always_lessons(graph: &Graph) -> Vec<Matched<'_>> {
    let mut found: Vec<Matched> = active_lessons(graph, true).collect();
    found.sort_by(newest_first);
    found
}

/// The active lessons that are always on, or those that are not.
pub(super) fn active_lessons(graph: &Graph, always: bool) -> impl Iterator<Item = Matched<'_>> {
    let lessons = graph.lessons.iter().filter(move |(_, lesson)| lesson.is_active() && lesson.always == always);
    lessons.map(|(id, lesson)| Matched { id, lesson, lexical: false })
}

/// The triggers of one kind that a recall can reach. Always-on lessons are delivered without theirs.
pub fn reachable_triggers(graph: &Graph, kind: TriggerKind) -> impl Iterator<Item = &Trigger> {
    let used: HashSet<&str> = active_lessons(graph, false).flat_map(|found| found.lesson.triggers.iter().map(String::as_str)).collect();
    graph.triggers.iter().filter(move |(id, trigger)| trigger.kind == kind && used.contains(id)).map(|(_, trigger)| trigger)
}

/// By date, then by id.
pub(super) fn newest_first(a: &Matched, b: &Matched) -> Ordering {
    text::cmp(&b.lesson.created_at, &a.lesson.created_at).then_with(|| text::cmp(a.id, b.id))
}
