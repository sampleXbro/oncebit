//! Whether an action from the logs matches a lesson. The log keeps only the class of a command, such as
//! `git commit`, so a pattern that needs more of it does not match: the answer can be a wrong "no", never
//! a wrong "yes".
use super::QueryMatcher;
use crate::lessons::graph::Graph;
use crate::lessons::types::Query;
use std::collections::HashMap;

/// The query for a logged action; `None` when the key names neither a file nor a command.
pub fn query_from_context_key(key: &str) -> Option<Query> {
    if let Some(file) = key.strip_prefix("file:") {
        return Some(Query { file: Some(file.to_string()), ..Query::default() });
    }
    let command = key.strip_prefix("cmd:").filter(|command| !command.is_empty())?;
    Some(Query { command: Some(command.to_string()), ..Query::default() })
}

/// Matches the lessons of one graph. It keeps every answer, because a log asks for the same pair again and
/// again.
pub struct ActionMatcher<'a> {
    graph: &'a Graph,
    /// By lesson id and action key.
    known: HashMap<(&'a str, &'a str), bool>,
}

impl<'a> ActionMatcher<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self { graph, known: HashMap::new() }
    }

    /// Whether the action matches one of the lesson's own triggers, also when the lesson is retired.
    pub fn matches(&mut self, lesson_id: &'a str, context_key: &'a str) -> bool {
        let graph = self.graph;
        let answer = || matches_own_trigger(graph, lesson_id, context_key).unwrap_or(false);
        *self.known.entry((lesson_id, context_key)).or_insert_with(answer)
    }
}

/// `None` without such a lesson or action.
fn matches_own_trigger(graph: &Graph, lesson_id: &str, context_key: &str) -> Option<bool> {
    let query = query_from_context_key(context_key)?;
    let lesson = graph.lessons.get(lesson_id)?;
    let mut matcher = QueryMatcher { globs: None, ..QueryMatcher::new(&query) };
    let mut triggers = lesson.triggers.iter().filter_map(|id| graph.triggers.get(id));
    Some(triggers.any(|trigger| matcher.matches(trigger.kind, &trigger.pattern)))
}
