//! The rules that are known already for a call that has just failed. They come before the reminder to write a new one.
use crate::host::NAME;
use super::emit::{Recalled, Rule, recall_text};
use super::project::Project;
use super::recurrence::{MAX_RULES, best_rules, matching};
use crate::lessons::logs::outcome::record_delivered;
use crate::lessons::matching::query_lessons;
use crate::lessons::session::cache::{commit_seen, open_session_dedup};
use crate::lessons::text::terms::{Corpus, query_terms};
use crate::lessons::types::{Matched, Query};

/// A failed call that acted on something.
pub struct Failed<'a> {
    pub file: Option<&'a str>,
    pub command: Option<&'a str>,
    /// The lines that name the error.
    pub words: Option<String>,
    /// The key of the action in the outcome log.
    pub key: &'a str,
}

#[derive(Default)]
pub struct Known {
    /// Some lesson is about this action or this error.
    pub covered: bool,
    /// What the agent does not have yet.
    pub text: Option<String>,
}

/// First the lessons with a keyword in the lines that name the error. Then the lessons for the file or command, but
/// only when the agent has none of them: a hook before the action has shown the best ones, and what is left is weaker.
pub fn known_rules(project: &Project, failed: Failed) -> Known {
    let Some((graph, action, for_action)) = matching(project, failed.file, failed.command) else { return Known::default() };
    let error = Query { keyword: failed.words, ..Query::default() };
    let for_error = query_lessons(graph, &error);
    let covered = !for_action.is_empty() || !for_error.is_empty();
    let dedup = open_session_dedup(&project.root, project.session());
    let is_new = |matched: &Matched| dedup.as_ref().is_none_or(|dedup| !dedup.seen.contains(matched.id));
    let recalled_before = !for_action.iter().all(is_new);
    let corpus = Corpus::new(graph, [&error, &action].into_iter().flat_map(query_terms).collect());
    let mut rules: Vec<Rule> = Vec::new();
    for (query, mut matches) in [(error, for_error), (action, for_action)] {
        if query.keyword.is_none() && recalled_before {
            continue;
        }
        matches.retain(|matched| is_new(matched) && rules.iter().all(|rule| rule.id != matched.id));
        rules.extend(best_rules(graph, &query, &matches, &corpus));
    }
    rules.truncate(MAX_RULES);
    if rules.is_empty() {
        return Known { covered, text: None };
    }
    let ids: Vec<String> = rules.iter().map(|rule| rule.id.clone()).collect();
    record_delivered(&project.root, &ids, failed.key, project.session.as_deref());
    if let Some(dedup) = &dedup {
        commit_seen(dedup, &ids);
    }
    let recalled = Recalled { triggered: rules, ..Recalled::default() };
    Known { covered, text: Some(recall_text(&format!("Recalled {NAME} lessons for this failure"), &recalled)) }
}
