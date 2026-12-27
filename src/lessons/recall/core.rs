//! Recall over a graph that is already loaded. The command line, the hook and the MCP server all come
//! through here, so they rank the same query the same way.
use super::config::load_recall_config;
use super::telemetry::{Recalled, record_recall};
use crate::lessons::graph::Graph;
use crate::lessons::hook::{exact::own_rule_first, slots::share_slots};
use crate::lessons::logs::{outcome::load_effectiveness, outcome_log::OutcomeLog};
use crate::lessons::matching::normalize::normalize_recall_file;
use crate::lessons::ranking::{RankOptions, lexical::{MatchResult, match_lessons}, rank_lessons, within_token_budget};
use crate::lessons::session::cache::{SessionDedup, commit_seen, filter_unseen, open_session_dedup};
use crate::lessons::session::fastpath::{GraphStamp, refresh};
use crate::lessons::text::terms::{Corpus, query_terms};
use crate::lessons::types::{Matched, Query, Ranked, RecallOptions, RecallResult, TokenBudget};
use std::cell::OnceCell;
use std::collections::HashSet;

/// A ranked recall of which nothing is logged or counts as seen yet: the caller decides what it shows.
pub struct Draft<'g> {
    /// The query as it was matched, with the file relative to the project.
    pub query: Query,
    pub found: MatchResult<'g>,
    /// The matches that the agent does not have yet.
    pub fresh: Vec<Matched<'g>>,
    /// The fresh ones, the most relevant first, within the limits.
    pub ranked: Vec<Ranked>,
}

#[derive(Clone, Copy, Default)]
pub struct DraftOptions<'a> {
    pub limit: Option<usize>,
    pub max_tokens: TokenBudget,
    /// No limit and no budget.
    pub all: bool,
    /// Lessons that the caller shows anyway. They take no place.
    pub known: &'a [String],
    /// The outcome log, when the caller may have read it already.
    pub log: Option<&'a OnceCell<OutcomeLog>>,
}

/// What was shown of a draft.
pub struct Shown<'a> {
    pub lessons: &'a [Ranked],
    pub bypassed: bool,
    pub session: Option<&'a str>,
}

/// How many lessons and how many tokens a recall may return: its own limits, else the ones of the project. `all`
/// lifts both.
fn caps(root: &str, options: &DraftOptions) -> (Option<usize>, Option<usize>) {
    if options.all {
        return (None, None);
    }
    let config = load_recall_config(root);
    let max_tokens = match options.max_tokens {
        TokenBudget::Default => Some(config.max_tokens),
        TokenBudget::Unlimited => None,
        TokenBudget::Max(tokens) => Some(tokens),
    };
    (Some(options.limit.unwrap_or(config.limit)), max_tokens)
}

/// Matches and ranks each query on its own. The settings and the outcome log are read once.
pub fn draft_recalls<'g>(
    root: &str, graph: &'g Graph, queries: Vec<Query>, dedup: Option<&SessionDedup>, options: &DraftOptions,
) -> Vec<Draft<'g>> {
    let normalized = |query: Query| {
        let file = query.file.as_ref().map(|file| normalize_recall_file(file, root, None));
        Query { file, ..query }
    };
    let queries: Vec<Query> = queries.into_iter().map(normalized).collect();
    let corpus = Corpus::new(graph, queries.iter().flat_map(query_terms).collect());
    let matched = |query: Query| {
        let found = match_lessons(graph, &query, &corpus);
        // Leave out what was shown before ranking, so that new lessons fill the limits.
        let mut fresh = match dedup {
            Some(dedup) => filter_unseen(dedup, found.matches.clone()),
            None => found.matches.clone(),
        };
        fresh.retain(|matched| !options.known.iter().any(|id| id == matched.id));
        Draft { query, found, fresh, ranked: Vec::new() }
    };
    let mut drafts: Vec<Draft> = queries.into_iter().map(matched).collect();
    let ids: HashSet<&str> = drafts.iter().flat_map(|draft| &draft.fresh).map(|matched| matched.id).collect();
    if ids.is_empty() {
        return drafts; // nothing to rank, so the log need not be read
    }
    let own = OnceCell::new();
    let log = options.log.unwrap_or(&own).get_or_init(|| OutcomeLog::read(root));
    let effectiveness = load_effectiveness(log, graph, &ids);
    let (limit, max_tokens) = caps(root, options);
    let caps = RankOptions {
        limit,
        max_tokens,
        effectiveness: Some(&effectiveness),
        corpus: Some(&corpus),
    };
    for draft in &mut drafts {
        draft.ranked = rank_lessons(graph, &draft.query, &draft.fresh, &caps);
    }
    drafts
}

/// One answer for several files. They share the places like the files of a patch in the hook, so a file with many broad
/// rules cannot hide the rules of the next one. The limits count for the whole answer. Each lesson comes with the
/// number of the draft it is shown for.
fn share_among_files(graph: &Graph, drafts: &mut [Draft], limit: Option<usize>, max_tokens: Option<usize>) -> Vec<(usize, Ranked)> {
    for draft in drafts.iter_mut() {
        own_rule_first(graph, draft.query.file.as_deref(), &mut draft.ranked);
    }
    let lists: Vec<&[Ranked]> = drafts.iter().map(|draft| draft.ranked.as_slice()).collect();
    let mut slots = share_slots(&lists, limit.unwrap_or(usize::MAX), usize::MAX);
    if let Some(budget) = max_tokens {
        slots.truncate(within_token_budget(&slots, budget, |slot| &slot.lesson.lesson.rule));
    }
    slots.into_iter().map(|slot| (slot.list, slot.lesson.clone())).collect()
}

/// One row in the recall log for a draft and what was shown of it.
pub fn record_draft(root: &str, graph: &Graph, draft: &Draft, shown: &Shown) {
    record_recall(root, graph, &draft.query, &Recalled {
        matches: &draft.found.matches,
        lessons: shown.lessons,
        lexical: draft.found.lexical_count,
        bypassed: shown.bypassed,
        session: shown.session,
    });
}

/// Several `queries` are one recall for several files. `before` is the stamp of the graph file from before it was read.
pub fn recall_from_graph(
    root: &str, graph: &Graph, queries: Vec<Query>, options: &RecallOptions, before: Option<GraphStamp>,
) -> RecallResult {
    refresh(root, graph, before);
    let dedup = open_session_dedup(root, options.session);
    let several = queries.len() > 1;
    let own = DraftOptions { limit: options.limit, max_tokens: options.max_tokens, all: options.all, ..DraftOptions::default() };
    // With several files the limits come after the files shared the places.
    let mut drafts = draft_recalls(root, graph, queries, dedup.as_ref(), &DraftOptions { all: several || own.all, ..own });
    let places: Vec<(usize, Ranked)> = if several {
        let (limit, max_tokens) = caps(root, &own);
        share_among_files(graph, &mut drafts, limit, max_tokens)
    } else {
        drafts.iter_mut().flat_map(|draft| std::mem::take(&mut draft.ranked)).map(|lesson| (0, lesson)).collect()
    };
    let (shown_for, ranked): (Vec<usize>, Vec<Ranked>) = places.into_iter().unzip();
    let lessons = match options.trim {
        Some(trim) => trim(ranked),
        None => ranked,
    };
    if let Some(dedup) = &dedup {
        commit_seen(dedup, &lessons.iter().map(|lesson| lesson.id.clone()).collect::<Vec<_>>());
    }
    let session = dedup.as_ref().map(|dedup| dedup.session_id.as_str()).or(options.session.id);
    for (at, draft) in drafts.iter().enumerate() {
        let own: Vec<Ranked> = lessons.iter().zip(&shown_for).filter(|(_, list)| **list == at).map(|(lesson, _)| lesson.clone()).collect();
        record_draft(root, graph, draft, &Shown { lessons: &own, bypassed: options.all, session });
    }
    let count = |ids: HashSet<&str>| ids.len();
    let total_matches = count(drafts.iter().flat_map(|draft| &draft.found.matches).map(|matched| matched.id).collect());
    let fresh = count(drafts.iter().flat_map(|draft| &draft.fresh).map(|matched| matched.id).collect());
    RecallResult { lessons, total_matches, suppressed: total_matches - fresh, ..RecallResult::default() }
}
