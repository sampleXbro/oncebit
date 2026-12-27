//! Finds lessons by the words of their rules. A lesson about a concept has only keyword triggers, and they
//! stay silent when a task is worded another way. This is for task text alone: beside a file or a command,
//! shared words are weaker than the trigger that matched.
use crate::js::text::{cmp, lower};
use crate::lessons::graph::Graph;
use crate::lessons::matching::{active_lessons, query_lessons};
use crate::lessons::text::terms::{Corpus, bm25, terms, tokenize};
use crate::lessons::types::{Matched, Query};
use std::collections::HashSet;

/// How many lessons one recall can get this way.
const LEXICAL_LIMIT: usize = 3;
/// How many different words a rule and the task must share. A single one is chance.
const LEXICAL_MIN_TERMS: usize = 2;

/// Words of any text. They add to the score, but they cannot be the reason to show a rule.
const GENERIC: &str = "top left right bottom before after first last next new old use used using run make keep set \
    get add all any each every not no never always only one two more less same other than then \
    into from over under out up down off via per so if else when where which what who how why \
    do does did done can could should would will may might has have had are was were been being \
    also still just even very both either such these those they them their we you your our he \
    she his her my me our us own same here there now then again once about above below between \
    during through until while because but by need needs needed way ways thing things";

pub struct MatchResult<'g> {
    /// The lessons with a matching trigger by id, then those found by their words, the best first.
    pub matches: Vec<Matched<'g>>,
    /// How many were found by their words.
    pub lexical_count: usize,
}

/// The lessons for a query, whose terms the corpus holds. Every recall starts here.
pub fn match_lessons<'g>(graph: &'g Graph, query: &Query, corpus: &Corpus) -> MatchResult<'g> {
    let mut matches = query_lessons(graph, query);
    let by_words = match query {
        Query { keyword: Some(task), file: None, command: None } => lexical_candidates(graph, task, &matches, corpus),
        _ => Vec::new(),
    };
    let lexical_count = by_words.len();
    matches.extend(by_words);
    MatchResult { matches, lexical_count }
}

fn lexical_candidates<'g>(graph: &'g Graph, task: &str, triggered: &[Matched], corpus: &Corpus) -> Vec<Matched<'g>> {
    let task = tokenize(task);
    let telling: HashSet<&str> = task.iter().map(String::as_str).filter(|term| !is_generic(term)).collect();
    if telling.len() < LEXICAL_MIN_TERMS {
        return Vec::new();
    }
    let known: HashSet<&str> = triggered.iter().map(|matched| matched.id).collect();
    let is_candidate = |matched: &Matched| !known.contains(matched.id) && shares_enough(&matched.lesson.rule, &telling);
    let score = |matched: Matched<'g>| (bm25(&task, &matched.lesson.rule, corpus), Matched { lexical: true, ..matched });
    let mut scored: Vec<(f64, Matched)> = active_lessons(graph, false).filter(is_candidate).map(score).collect();
    scored.sort_by(|(a_score, a), (b_score, b)| b_score.total_cmp(a_score).then_with(|| cmp(a.id, b.id)));
    scored.truncate(LEXICAL_LIMIT);
    scored.into_iter().map(|(_, matched)| matched).collect()
}

fn is_generic(term: &str) -> bool {
    GENERIC.split(' ').any(|word| word == term)
}

fn shares_enough(rule: &str, telling: &HashSet<&str>) -> bool {
    let rule = lower(rule);
    let mut shared: Vec<&str> = Vec::new();
    for term in terms(&rule).filter(|term| telling.contains(term)) {
        if !shared.contains(&term) {
            shared.push(term);
        }
        if shared.len() >= LEXICAL_MIN_TERMS {
            return true;
        }
    }
    false
}
