//! The words of a text, and the BM25 score of a rule for the words of a query.
use crate::js::{number::log, text::lower};
use crate::lessons::{graph::Graph, types::Query, work::note};
use std::cell::OnceCell;
use std::collections::HashMap;

const K1: f64 = 1.5;
const B: f64 = 0.75;

const STOP: [&str; 20] = [
    "the", "a", "an", "to", "of", "in", "and", "or", "for", "is", "on", "at", "with", "be", "as", "it", "that", "this", "its",
    "must",
];

/// Runs of ASCII letters and digits.
pub fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty())
}

/// The words of a lower-case text without stop words and single letters.
pub fn terms(lower_case: &str) -> impl Iterator<Item = &str> {
    words(lower_case).filter(|word| word.len() > 1 && !STOP.contains(word))
}

/// The terms of any text.
pub fn tokenize(text: &str) -> Vec<String> {
    terms(&lower(text)).map(str::to_string).collect()
}

pub fn query_terms(query: &Query) -> Vec<String> {
    let fields = [&query.keyword, &query.file, &query.command];
    fields.into_iter().flatten().flat_map(|text| tokenize(text)).collect()
}

/// What BM25 knows about all active rules, for the terms of some queries. The rules are counted when the first score needs
/// it, because many recalls have nothing to rank.
#[derive(Debug)]
pub struct Corpus<'g> {
    graph: &'g Graph,
    terms: Vec<String>,
    counts: OnceCell<Counts>,
}

#[derive(Debug)]
struct Counts {
    idf: HashMap<String, f64>,
    /// Terms per rule. It is 0 or NaN when no rule has a term, and then no score needs it.
    average_length: f64,
}

impl<'g> Corpus<'g> {
    pub fn new(graph: &'g Graph, terms: Vec<String>) -> Self {
        Self { graph, terms, counts: OnceCell::new() }
    }

    fn counts(&self) -> &Counts {
        self.counts.get_or_init(|| {
            // For each term the last rule that has it and the number of rules.
            let mut seen: HashMap<&str, (usize, f64)> = self.terms.iter().map(|term| (term.as_str(), (usize::MAX, 0.0))).collect();
            let (mut rules, mut length) = (0, 0.0);
            for lesson in self.graph.lessons.values().filter(|lesson| lesson.is_active()) {
                for term in terms(&lower(&lesson.rule)) {
                    length += 1.0;
                    if let Some((last, count)) = seen.get_mut(term).filter(|(last, _)| *last != rules) {
                        (*last, *count) = (rules, *count + 1.0);
                    }
                }
                rules += 1;
            }
            note(|work| work.rules_counted += rules);
            let n = rules as f64;
            let known = seen.into_iter().filter(|(_, (_, f))| *f > 0.0);
            let idf = known.map(|(term, (_, f))| (term.to_string(), log(1.0 + (n - f + 0.5) / (f + 0.5))));
            Counts { idf: idf.collect(), average_length: length / n }
        })
    }
}

/// The score of a rule for the terms of a query. It must be an active rule of the corpus, and the corpus must
/// have the terms: one that it does not know has no weight, which makes the score NaN.
pub fn bm25(query: &[String], rule: &str, corpus: &Corpus) -> f64 {
    let corpus = corpus.counts();
    let rule = lower(rule);
    let mut counts: HashMap<&str, f64> = HashMap::new();
    let mut length = 0.0;
    for term in terms(&rule) {
        *counts.entry(term).or_default() += 1.0;
        length += 1.0;
    }
    let relative_length = (B * length) / corpus.average_length;
    let mut score = 0.0;
    for term in query {
        // Taken out, so a repeated term counts once.
        let Some(f) = counts.remove(term.as_str()) else { continue };
        let idf = corpus.idf.get(term).copied().unwrap_or(f64::NAN);
        score += (idf * (f * (K1 + 1.0))) / (f + K1 * (1.0 - B + relative_length));
    }
    score
}
