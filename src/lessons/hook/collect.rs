//! The rules that one tool call shows.
use super::emit::{HOOK_INJECT_LIMIT, Recalled, Rule};
use super::exact::own_rule_first;
use super::project::Project;
use super::slots::share_slots;
use crate::lessons::command::context_key::context_key;
use crate::lessons::graph::store::GraphLoad;
use crate::lessons::logs::{outcome::record_delivered, outcome_log::OutcomeLog};
use crate::lessons::recall::{config::load_recall_config, core::{DraftOptions, Shown, draft_recalls, record_draft}};
use crate::lessons::session::{cache::{commit_seen, open_session_dedup}, fastpath::refresh};
use crate::lessons::types::{Query, Ranked};
use std::cell::OnceCell;
use std::collections::HashSet;

/// Shares the places among the files, so that a broad first file cannot hide the exact rule of a later one.
/// There is one query for each file, by path, so the order inside a patch changes nothing.
/// Only what is shown counts as seen, and each rule is logged once, for the file it was shown for. The
/// `known` rules are in the answer already.
pub fn collect_recall(project: &Project, queries: &[Query], known: &[String], log: &OnceCell<OutcomeLog>) -> Recalled {
    let (stamp, GraphLoad::Ok(graph)) = project.loaded() else { return Recalled::default() };
    let root = &project.root;
    refresh(root, graph, *stamp);
    let dedup = open_session_dedup(root, project.session());
    let options = DraftOptions {
        all: true, // the limits come when the order is final
        known,
        log: Some(log),
        ..DraftOptions::default()
    };
    let mut drafts = draft_recalls(root, graph, queries.to_vec(), dedup.as_ref(), &options);
    for draft in &mut drafts {
        own_rule_first(graph, draft.query.file.as_deref(), &mut draft.ranked);
        draft.ranked.truncate(HOOK_INJECT_LIMIT);
    }
    let lists: Vec<&[Ranked]> = drafts.iter().map(|draft| draft.ranked.as_slice()).collect();
    let slots = share_slots(&lists, HOOK_INJECT_LIMIT, load_recall_config(root).max_tokens);
    let triggered: Vec<Rule> = slots.iter().map(|slot| Rule::from(slot.lesson.clone())).collect();
    if let Some(dedup) = &dedup {
        commit_seen(dedup, &triggered.iter().map(|rule| rule.id.clone()).collect::<Vec<_>>());
    }
    let session = dedup.as_ref().map(|dedup| dedup.session_id.as_str()).or(project.session.as_deref());
    for (list, draft) in drafts.iter().enumerate() {
        let lessons: Vec<Ranked> = slots.iter().filter(|slot| slot.list == list).map(|slot| slot.lesson.clone()).collect();
        record_draft(root, graph, draft, &Shown { lessons: &lessons, bypassed: false, session });
        let key = context_key(draft.query.file.as_deref(), draft.query.command.as_deref(), root);
        let ids: Vec<String> = lessons.into_iter().map(|lesson| lesson.id).collect();
        record_delivered(root, &ids, &key, project.session.as_deref());
    }
    let candidates: HashSet<&str> = drafts.iter().flat_map(|draft| &draft.fresh).map(|matched| matched.id).collect();
    Recalled { hidden: candidates.len() - triggered.len(), triggered, ..Recalled::default() }
}
