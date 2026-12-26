//! Rules that hold for every task (`scope: always`). They have no query: every session gets them once,
//! the newest first, within their own small budget.
use super::migrate_first;
use crate::lessons::graph::store::{GraphLoad, load_resilient};
use crate::lessons::graph::{Graph, Lesson};
use crate::lessons::matching::collect_always_lessons;
use crate::lessons::ranking::within_token_budget;
use crate::lessons::session::cache::{commit_seen, filter_unseen, open_session_dedup};
use crate::lessons::types::{SessionOptions, TokenBudget};

pub const DEFAULT_ALWAYS_MAX_TOKENS: usize = 600;

#[derive(Clone, Copy, Default)]
pub struct AlwaysOptions<'a> {
    pub max_tokens: TokenBudget,
    pub session: SessionOptions<'a>,
    /// Leave an old YAML store alone.
    pub skip_migration: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlwaysLesson {
    pub id: String,
    pub lesson: Lesson,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlwaysResult {
    pub lessons: Vec<AlwaysLesson>,
    /// All active ones, before the budget.
    pub total: usize,
    /// Left out because this session has them.
    pub suppressed: usize,
    pub migration_error: Option<String>,
}

pub fn recall_always(root: &str, options: &AlwaysOptions) -> AlwaysResult {
    let migration_error = migrate_first(root, options.skip_migration);
    let found = match load_resilient(root) {
        GraphLoad::Ok(graph) => select_always(root, &graph, options),
        _ => AlwaysResult::default(),
    };
    AlwaysResult { migration_error, ..found }
}

/// The same for a graph that is already loaded. Only what is returned counts as shown.
pub fn select_always(root: &str, graph: &Graph, options: &AlwaysOptions) -> AlwaysResult {
    let all = collect_always_lessons(graph);
    let total = all.len();
    let dedup = open_session_dedup(root, options.session);
    let fresh = match &dedup {
        Some(dedup) => filter_unseen(dedup, all),
        None => all,
    };
    let suppressed = total - fresh.len();
    let budget = match options.max_tokens {
        TokenBudget::Default => DEFAULT_ALWAYS_MAX_TOKENS,
        TokenBudget::Unlimited => usize::MAX,
        TokenBudget::Max(tokens) => tokens,
    };
    let kept = within_token_budget(&fresh, budget, |matched| &matched.lesson.rule);
    let lessons = fresh[..kept].iter().map(|m| AlwaysLesson { id: m.id.to_string(), lesson: m.lesson.clone() });
    let lessons: Vec<AlwaysLesson> = lessons.collect();
    if let Some(dedup) = &dedup {
        commit_seen(dedup, &lessons.iter().map(|lesson| lesson.id.clone()).collect::<Vec<_>>());
    }
    AlwaysResult { lessons, total, suppressed, migration_error: None }
}
