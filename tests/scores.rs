//! The scores of rules when only the words of the query are counted, against counts of every word in the graph.
mod common;

use common::{Report, random::Random};
use oncebit::js::{number::log, text::lower};
use oncebit::lessons::graph::{Graph, Lesson, Status};
use oncebit::lessons::matching::query_lessons;
use oncebit::lessons::ranking::{RankOptions, lexical::match_lessons, rank_lessons};
use oncebit::lessons::text::terms::{Corpus, bm25, query_terms, terms, tokenize};
use oncebit::lessons::types::Query;
use std::collections::{HashMap, HashSet};

const WORDS: [&str; 30] = [
    "build", "Build", "paths", "windows", "the", "must", "MUST", "a", "x", "42", "\u{212a}elvin", "kelvin", "\u{130}stanbul", "istanbul", "ı", "ſet", "set",
    "generated—files", "files", "übung", "bung", "生成", "installer", "graph", "cli", "ts", "src", "e\u{301}clair", "clair", "K",
];

/// All that the scores needed before.
struct Everything {
    idf: HashMap<String, f64>,
    average_length: f64,
}

fn count_everything(graph: &Graph) -> Everything {
    let rules: Vec<String> = graph.lessons.values().filter(|lesson| lesson.is_active()).map(|lesson| lower(&lesson.rule)).collect();
    let mut found: HashMap<&str, HashSet<usize>> = HashMap::new();
    let mut length = 0.0;
    for (i, rule) in rules.iter().enumerate() {
        for term in terms(rule) {
            length += 1.0;
            found.entry(term).or_default().insert(i);
        }
    }
    let n = rules.len() as f64;
    let weight = |f: f64| log(1.0 + (n - f + 0.5) / (f + 0.5));
    Everything { idf: found.into_iter().map(|(term, rules)| (term.to_string(), weight(rules.len() as f64))).collect(), average_length: length / n }
}

fn score(query: &[String], rule: &str, all: &Everything) -> f64 {
    let rule = tokenize(rule);
    let relative_length = (0.75 * rule.len() as f64) / all.average_length;
    let mut score = 0.0;
    for (_, term) in query.iter().enumerate().filter(|(i, term)| !query[..*i].contains(term)) {
        let f = rule.iter().filter(|word| *word == term).count() as f64;
        if f > 0.0 {
            let idf = all.idf.get(term).copied().unwrap_or(f64::NAN);
            score += (idf * (f * (1.5 + 1.0))) / (f + 1.5 * (1.0 - 0.75 + relative_length));
        }
    }
    score
}

fn sentence(random: &mut Random, max: usize) -> String {
    let words: Vec<&str> = (0..random.below(max + 1)).map(|_| random.pick(&WORDS)).collect();
    words.join(random.pick(&[" ", " ", "-", ", ", ""]))
}

fn graph(random: &mut Random) -> Graph {
    let mut graph = Graph::default();
    for i in 0..random.below(12) {
        let status = if random.chance(80) { Status::Active } else { Status::Deprecated };
        graph.lessons.insert(format!("l-{i}"), Lesson {
            rule: sentence(random, 14), rationale: None, topics: Vec::new(), triggers: Vec::new(), evidence: Vec::new(), status,
            superseded_by: None, created_at: "2026-01-01".into(), always: random.chance(10),
        });
    }
    graph
}

fn query(random: &mut Random) -> Query {
    let mut part = |percent| random.chance(percent).then(|| sentence(random, 10));
    Query { keyword: part(90), file: part(30), command: part(20) }
}

#[test]
fn scores_have_the_same_bits() {
    let mut report = Report::default();
    let (mut scored, mut lexical) = (0, 0);
    for seed in 0..4000 {
        let mut random = Random::new(seed);
        let graph = graph(&mut random);
        let all = count_everything(&graph);
        let queries: Vec<Query> = (0..1 + random.below(3)).map(|_| query(&mut random)).collect();
        // Several queries share one corpus.
        let corpus = Corpus::new(&graph, queries.iter().flat_map(query_terms).collect());
        for query in &queries {
            let asked = query_terms(query);
            for (id, lesson) in graph.lessons.iter() {
                let (got, want) = (bm25(&asked, &lesson.rule, &corpus), score(&asked, &lesson.rule, &all));
                scored += usize::from(want > 0.0);
                report.check((seed, id, query), (got.to_bits(), got.is_nan()), (want.to_bits(), want.is_nan()));
            }
            let found = match_lessons(&graph, query, &corpus);
            lexical += found.lexical_count;
            for limit in [None, Some(2)] {
                let shared = RankOptions { corpus: Some(&corpus), limit, ..RankOptions::default() };
                let own = RankOptions { limit, ..RankOptions::default() };
                report.check((seed, query), rank_lessons(&graph, query, &found.matches, &shared), rank_lessons(&graph, query, &found.matches, &own));
            }
        }
    }
    drop(report);
    assert!(scored > 5000 && lexical > 500, "{scored} scores, {lexical} found by their words");
}

/// How rules were found by their words before: every candidate is scored, then the best three are taken.
#[test]
fn the_same_rules_are_found_by_their_words() {
    let mut report = Report::default();
    for seed in 0..4000 {
        let mut random = Random::new(seed + 10_000);
        let graph = graph(&mut random);
        let task = sentence(&mut random, 12);
        let query = Query { keyword: Some(task.clone()), ..Query::default() };
        let (all, asked) = (count_everything(&graph), tokenize(&task));
        let known: Vec<&str> = query_lessons(&graph, &query).iter().map(|matched| matched.id).collect();
        // Of the words in this test these can be the reason to show a rule; the others are stop words or too short.
        let telling: HashSet<&str> = asked.iter().map(String::as_str).filter(|term| !["set"].contains(term)).collect();
        let shares = |rule: &str| tokenize(rule).iter().filter(|term| telling.contains(term.as_str())).collect::<HashSet<_>>().len() >= 2;
        let candidates = graph.lessons.iter().filter(|(id, lesson)| lesson.is_active() && !lesson.always && !known.contains(id) && shares(&lesson.rule));
        let mut best: Vec<(f64, &str)> = candidates.map(|(id, lesson)| (score(&asked, &lesson.rule, &all), id)).collect();
        best.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        let want: Vec<&str> = best.into_iter().take(3).map(|(_, id)| id).collect();
        let found = match_lessons(&graph, &query, &Corpus::new(&graph, query_terms(&query)));
        let got: Vec<&str> = found.matches.iter().filter(|matched| matched.lexical).map(|matched| matched.id).collect();
        report.check((seed, &task), got, want);
    }
}
