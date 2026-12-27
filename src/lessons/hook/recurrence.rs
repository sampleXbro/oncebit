//! A failure that keeps coming back although a lesson covers it: the agent saw the rule and did not apply
//! it. So before the next try the rule is shown once more, above everything else.
use super::emit::{Rule, fenced};
use super::exact::names_file;
use super::nudge::RECURRENCE_THRESHOLD;
use super::project::Project;
use crate::js::text;
use crate::lessons::command::context_key::context_key;
use crate::lessons::graph::{Graph, MAX_RULE_LENGTH, TriggerKind, store::GraphLoad};
use crate::lessons::linear::shortest::shortest_match;
use crate::lessons::logs::outcome::{self, record_delivered, recurring_failure};
use crate::lessons::logs::outcome_log::OutcomeLog;
use crate::lessons::matching::{normalize::normalize_recall_file, query_lessons};
use crate::lessons::ranking::{RankOptions, rank_lessons, signals::build_fanout};
use crate::lessons::session::{cache::{commit_seen, open_session_dedup}, fastpath::command_definitely_unmatched};
use crate::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, cap_rule_payload, safe_rule_line};
use crate::lessons::text::terms::{Corpus, query_terms};
use crate::lessons::types::{Matched, Query, Ranked};
use std::cell::OnceCell;
use std::collections::HashMap;

/// One warning per action and session.
const GATE_SENTINEL: &str = "__recurrence-gate__:";
/// Rules for each action.
pub(super) const MAX_RULES: usize = 2;
/// The other half is left for the recalled rules.
const MAX_CHARS: usize = MAX_RECALL_PAYLOAD_CHARS / 2;

/// The active lessons for an action. A plain look at the graph: a check must not count as a recall. The
/// command stays as it was typed, because command triggers are written for that.
pub(super) fn matching<'p>(project: &'p Project, file: Option<&str>, command: Option<&str>) -> Option<(&'p Graph, Query, Vec<Matched<'p>>)> {
    let GraphLoad::Ok(graph) = project.graph() else { return None };
    let query = as_matched(project, file, command);
    let matches = query_lessons(graph, &query);
    Some((graph, query, matches))
}

/// The same for a warning, which needs a lesson for the action. Most commands match nothing, and the small cache knows
/// that without the graph.
fn covering<'p>(project: &'p Project, file: Option<&str>, command: Option<&str>) -> Option<(&'p Graph, Query, Vec<Matched<'p>>)> {
    let unmatched = command.is_some_and(|command| file.is_none() && command_definitely_unmatched(&project.root, command));
    if unmatched { None } else { matching(project, file, command) }
}

fn as_matched(project: &Project, file: Option<&str>, command: Option<&str>) -> Query {
    let file = file.map(|file| normalize_recall_file(file, &project.root, None));
    Query { file, command: command.map(str::to_string), keyword: None }
}

/// How well a rule fits an action. First: a trigger names this very file, or is a pattern for this command. Then:
/// how much of the action the trigger fixes, less when many rules share it. The ranker gives all command patterns
/// the same narrowness, so here the length of what they match speaks for them.
fn fit(graph: &Graph, fanout: &HashMap<&str, usize>, file: Option<&str>, ranked: &Ranked) -> (bool, f64) {
    let weight = |id: &String| {
        let trigger = graph.triggers.get(id).filter(|trigger| trigger.kind == TriggerKind::CommandPattern)?;
        Some(shortest_match(&trigger.pattern) as f64 / *fanout.get(id.as_str())? as f64)
    };
    match ranked.reason.matched_triggers.iter().filter_map(weight).reduce(f64::max) {
        Some(weight) => (true, weight),
        None => (names_file(graph, file, ranked), ranked.reason.specificity),
    }
}

/// The rules that fit an action best, and equal ones in the order of the ranker. With two places, many broad
/// rules of one topic must not outvote the one that was written for the action. How well a rule worked so far
/// does not count: that puts a rule last that was shown and not applied, and this is the one to repeat.
pub(super) fn best_rules(graph: &Graph, query: &Query, matches: &[Matched], corpus: &Corpus) -> Vec<Rule> {
    let ranked = rank_lessons(graph, query, matches, &RankOptions { corpus: Some(corpus), ..RankOptions::default() });
    let fanout = build_fanout(graph);
    let fitting = |rule: Ranked| (fit(graph, &fanout, query.file.as_deref(), &rule), rule);
    let mut rules: Vec<((bool, f64), Ranked)> = ranked.into_iter().map(fitting).collect();
    rules.sort_by(|((a, a_weight), _), ((b, b_weight), _)| b.cmp(a).then(b_weight.total_cmp(a_weight)));
    rules.truncate(MAX_RULES);
    rules.into_iter().map(|(_, rule)| Rule::from(rule)).collect()
}

/// The warning, and the rules it holds.
pub struct Warning {
    pub text: String,
    pub rule_ids: Vec<String>,
}

struct Recurring {
    key: String,
    count: usize,
    rules: Vec<Rule>,
}

impl Recurring {
    fn sentinel(&self) -> String {
        format!("{GATE_SENTINEL}{}", self.key)
    }
}

/// One warning for all actions of a tool call. Without the outcome log, which is one look at the disk,
/// there is nothing to do.
///
/// `log` stays as it is without a warning. A warning is logged, so what comes after one has to read the file again.
pub fn recurrence_warning(project: &Project, actions: &[Query], log: &OnceCell<OutcomeLog>) -> Option<Warning> {
    if !outcome::exists(&project.root) {
        return None;
    }
    let mut recurring = recurring_actions(project, actions, log.get_or_init(|| OutcomeLog::read(&project.root)));
    if recurring.is_empty() {
        return None;
    }
    let dedup = open_session_dedup(&project.root, project.session());
    if let Some(dedup) = &dedup {
        recurring.retain(|action| !dedup.seen.contains(&action.sentinel()));
    }
    let (rule_ids, lines) = lines_that_fit(&recurring);
    recurring.retain(|action| action.rules.iter().any(|rule| rule_ids.contains(&rule.id)));
    if recurring.is_empty() {
        return None;
    }
    for action in &recurring {
        let ids = action.rules.iter().map(|rule| rule.id.clone()).filter(|id| rule_ids.contains(id));
        record_delivered(&project.root, &ids.collect::<Vec<_>>(), &action.key, project.session.as_deref());
    }
    if let Some(dedup) = &dedup {
        let sentinels = recurring.iter().map(Recurring::sentinel);
        commit_seen(dedup, &sentinels.chain(rule_ids.iter().cloned()).collect::<Vec<_>>());
    }
    Some(Warning { text: format!("{}\n{}", header(&recurring), fenced(&lines)), rule_ids })
}

/// The actions that failed again with the same error although lessons cover them, each key once.
fn recurring_actions(project: &Project, actions: &[Query], log: &OutcomeLog) -> Vec<Recurring> {
    let key = |action: &Query| context_key(action.file.as_deref(), action.command.as_deref(), &project.root);
    let keys: Vec<String> = actions.iter().map(key).collect();
    let failures = log.failures_of(&keys.iter().map(String::as_str).collect());
    let corpus = OnceCell::new();
    let mut found: Vec<Recurring> = Vec::new();
    for (action, key) in actions.iter().zip(keys) {
        let (file, command) = (action.file.as_deref(), action.command.as_deref());
        let count = recurring_failure(&failures, &key).same_class_count;
        if count < RECURRENCE_THRESHOLD || found.iter().any(|known| known.key == key) {
            continue;
        }
        let Some((graph, query, matches)) = covering(project, file, command) else { continue };
        let corpus = corpus.get_or_init(|| {
            let queries = actions.iter().map(|action| as_matched(project, action.file.as_deref(), action.command.as_deref()));
            Corpus::new(graph, queries.flat_map(|query| query_terms(&query)).collect())
        });
        let rules = best_rules(graph, &query, &matches, corpus);
        if !rules.is_empty() {
            found.push(Recurring { key, count, rules });
        }
    }
    found
}

/// The ids and lines of the rules, each once, as far as there is room.
fn lines_that_fit(recurring: &[Recurring]) -> (Vec<String>, Vec<String>) {
    let mut rules: Vec<&Rule> = Vec::new();
    for rule in recurring.iter().flat_map(|action| &action.rules) {
        if rules.iter().all(|known| known.id != rule.id) {
            rules.push(rule);
        }
    }
    let line = |rule: &Rule| format!("- [{}] {}", rule.id, safe_rule_line(&rule.text, MAX_RULE_LENGTH));
    let lines: Vec<(String, String)> = rules.into_iter().map(|rule| (rule.id.clone(), line(rule))).collect();
    let (kept, _) = cap_rule_payload(lines, |(_, line)| text::len(line) + 1, MAX_CHARS);
    kept.into_iter().unzip()
}

fn header(recurring: &[Recurring]) -> String {
    let most = recurring.iter().map(|action| action.count).max().unwrap_or_default();
    match recurring.len() {
        1 => format!(
            "RECURRENT FAILURE: this action has failed {most}× in the last 24 hours with the same error and a captured \
             lesson covers it — apply the rule before retrying:"
        ),
        files => format!(
            "RECURRENT FAILURE: {files} of the files in this change have failed up to {most}× in the last 24 hours with \
             the same error and captured lessons cover them — apply the rules before retrying:"
        ),
    }
}
