//! Compare public results against an independent ordering of a known graph.
mod common;

use oncebit::{Error, Index, Lesson, Match, Query, Reason};
use std::sync::Arc;
use std::thread;

const SIZE: usize = 4096;

fn fixture() -> Result<Index, Error> {
    let mut index = Index::default();
    for offset in 0..SIZE {
        let n = (offset * 997) % SIZE;
        let mut rule = Lesson::new(&format!("id-{n:04}"), "Fixture")?.file("all.rs")?;
        if n % 7 == 0 {
            rule = rule.linked_file("reviewed.rs")?;
        }
        if n % 5 == 0 {
            rule = rule.symbol("all.rs", "run")?;
        }
        if n % 4 == 0 {
            rule = rule.check("common")?;
        }
        if n % 64 == 0 {
            rule = rule.check("rare")?;
        }
        index.teach(rule)?;
    }
    Ok(index)
}

fn mixed() -> Result<Query, Error> {
    Query::default()
        .failed_check("common")?
        .file("reviewed.rs")?
        .symbol("all.rs", "run")?
        .failed_check("rare")
}

// Every lesson has the broad path. The smaller of two matching lists wins
// within a reason. Numeric order matches the fixed-width IDs.
fn group(n: usize) -> u8 {
    if n % 64 == 0 {
        0
    } else if n % 4 == 0 {
        1
    } else if n % 5 == 0 {
        2
    } else if n % 7 == 0 {
        3
    } else {
        4
    }
}

fn verify(hits: &[Match<'_>], expected: &[usize]) {
    assert_eq!(hits.len(), expected.len());
    for (hit, &n) in hits.iter().zip(expected) {
        assert_eq!(hit.lesson.id(), format!("id-{n:04}"));
        let reason = match group(n) {
            0 | 1 => Reason::FailedCheck,
            2 => Reason::Symbol,
            _ => Reason::File,
        };
        assert_eq!(hit.reason, reason);
    }
}

#[test]
fn partial_selection_matches_the_reference_across_group_boundaries() -> Result<(), Error> {
    let index = fixture()?;
    let query = mixed()?;
    let mut order: Vec<_> = (0..SIZE).collect();
    order.sort_by_key(|&n| (group(n), n));
    for limit in [0, 1, 5, 63, 64, 65, 100, 1024, 1025, SIZE - 1, SIZE, usize::MAX] {
        verify(&index.recall(&query, limit), &order[..limit.min(SIZE)]);
    }
    order.retain(|&n| group(n) != 4);
    verify(&index.linked_candidates(&query), &order);
    Ok(())
}

#[test]
fn one_posting_breaks_ties_by_id_and_excludes_unmatched_targets() -> Result<(), Error> {
    let index = fixture()?;
    let query = Query::default().file("missing.rs")?.file("all.rs")?.file("all.rs")?;
    for limit in [0, 1, 5, 100, SIZE - 1, SIZE, SIZE + 1] {
        let hits = index.recall(&query, limit);
        assert_eq!(hits.len(), limit.min(SIZE));
        for (n, hit) in hits.iter().enumerate() {
            assert_eq!(hit.lesson.id(), format!("id-{n:04}"));
            assert_eq!(hit.reason, Reason::File);
        }
    }
    assert!(index.linked_candidates(&query).is_empty());
    Ok(())
}

#[test]
fn concurrent_readers_share_one_index_without_sharing_query_state() -> Result<(), Error> {
    let index = Arc::new(fixture()?);
    let before = index.encode();
    let mut workers = Vec::new();
    for limit in 1..=8 {
        let shared = Arc::clone(&index);
        let query = mixed()?;
        workers.push(thread::spawn(move || {
            let expected: Vec<_> = (0..limit).map(|i| i * 64).collect();
            for _ in 0..5 {
                verify(&shared.recall(&query, limit), &expected);
            }
        }));
    }
    for worker in workers {
        worker.join().expect("query thread failed");
    }
    assert_eq!(index.encode(), before);
    Ok(())
}

/// Recalled lessons against answers of AgentsMesh.
mod recalled {
    use super::common::{Report, field, golden, list, text};
    use oncebit::js::Json;
    use oncebit::lessons::graph::{Graph, Lesson, Status, TriggerKind, parse_graph};
    use oncebit::lessons::matching::action::{ActionMatcher, query_from_context_key};
    use oncebit::lessons::matching::{collect_always_lessons, command_could_match, matched_triggers};
    use oncebit::lessons::ranking::{RankOptions, lexical::match_lessons, rank_lessons, signals::build_fanout};
    use oncebit::lessons::text::terms::{Corpus, query_terms};
    use oncebit::lessons::types::{Matched, Query, RankReason, Ranked};
    use std::collections::HashMap;

    fn row(value: &Json) -> &[Json] {
        value.as_arr().unwrap()
    }

    fn num(value: &Json) -> f64 {
        value.as_num().unwrap()
    }

    fn texts(value: &Json) -> Vec<&str> {
        row(value).iter().map(text).collect()
    }

    fn numbers(value: &Json) -> HashMap<String, f64> {
        value.as_obj().unwrap().iter().map(|(key, value)| (key.to_string(), num(value))).collect()
    }

    fn query(value: &Json) -> Query {
        let part = |key| field(value, key).map(str::to_string);
        Query { file: part("file"), command: part("command"), keyword: part("keyword") }
    }

    fn hits<'g>(graph: &'g Graph, query: &Query) -> Vec<&'g str> {
        let mut ids: Vec<&str> = matched_triggers(graph, query).into_iter().collect();
        ids.sort_unstable();
        ids
    }

    fn patterns(graph: &Graph, kind: TriggerKind) -> Vec<String> {
        graph.triggers.values().filter(|trigger| trigger.kind == kind).map(|trigger| trigger.pattern.clone()).collect()
    }

    /// `[id, score, triggers, bm25, specificity, coherence]`, and one more when the lesson was reached by its wording.
    fn ranked(graph: &Graph, value: &Json) -> Ranked {
        let row = row(value);
        let reason = RankReason {
            matched_triggers: texts(&row[2]).into_iter().map(str::to_string).collect(),
            bm25: num(&row[3]),
            specificity: num(&row[4]),
            topic_coherence: num(&row[5]),
            lexical: row.len() > 6,
        };
        Ranked { id: text(&row[0]).into(), lesson: graph.lessons.get(text(&row[0])).unwrap().clone(), score: num(&row[1]), reason }
    }

    #[test]
    fn queries_find_and_rank_the_same_lessons() {
        let mut report = Report::default();
        for case in list(&golden("ranking"), "cases") {
            let graph = parse_graph(case.get("graph").unwrap()).unwrap();
            for ask in list(case, "asks") {
                let want = |key: &str| ask.get(key).unwrap();
                let query = query(want("query"));
                report.check(("triggers", ask), hits(&graph, &query), texts(want("hits")));
                if let Some(command) = &query.command {
                    let [commands, keywords] = [TriggerKind::CommandPattern, TriggerKind::Keyword].map(|kind| patterns(&graph, kind));
                    report.check(("command", ask), command_could_match(&commands, &keywords, command), want("could").as_bool().unwrap());
                }

                let found = match_lessons(&graph, &query, &Corpus::new(&graph, query_terms(&query)));
                let (ids, lexical) = (texts(want("found")), num(want("lexical")) as usize);
                let by_wording = |at: usize| at >= ids.len() - lexical;
                let expected: Vec<(&str, bool)> = ids.iter().enumerate().map(|(at, id)| (*id, by_wording(at))).collect();
                report.check(("found", ask), found.matches.iter().map(|m| (m.id, m.lexical)).collect(), expected);
                report.check(("by wording", ask), found.lexical_count, lexical);

                let pick = |id: &str| found.matches.iter().copied().find(|m| m.id == id);
                let given: Vec<Matched> = match ask.get("given") {
                    Some(given) => texts(given).into_iter().filter_map(pick).collect(),
                    None => found.matches.clone(),
                };
                let effectiveness = ask.get("effectiveness").map(numbers);
                let cap = |key: &str| ask.get(key).map(|cap| num(cap) as usize);
                let options = RankOptions { limit: cap("limit"), max_tokens: cap("maxTokens"), effectiveness: effectiveness.as_ref(), ..RankOptions::default() };
                let rows: Vec<Ranked> = row(want("ranked")).iter().map(|row| ranked(&graph, row)).collect();
                report.check(("ranked", ask), rank_lessons(&graph, &query, &given, &options), rows);
            }
        }
    }

    #[test]
    fn always_on_lessons_and_shared_triggers_are_the_same() {
        let mut report = Report::default();
        for case in list(&golden("ranking"), "cases") {
            let graph = parse_graph(case.get("graph").unwrap()).unwrap();
            let always: Vec<&str> = collect_always_lessons(&graph).iter().map(|m| m.id).collect();
            report.check("always", always, texts(case.get("always").unwrap()));
            let fanout = build_fanout(&graph).into_iter().map(|(id, lessons)| (id.to_string(), lessons as f64)).collect();
            report.check("fan-out", fanout, numbers(case.get("fanout").unwrap()));
        }
    }

    #[test]
    fn lessons_match_logged_actions_the_same() {
        let (golden, mut report) = (golden("ranking"), Report::default());
        for case in list(&golden, "cases") {
            let graph = parse_graph(case.get("graph").unwrap()).unwrap();
            let mut matcher = ActionMatcher::new(&graph);
            let actions = row(case.get("actions").unwrap());
            // The second round reads the answers that were kept.
            for action in actions.iter().chain(actions).map(row) {
                report.check(action, matcher.matches(text(&action[0]), text(&action[1])), action[2].as_bool().unwrap());
            }
        }
        for case in list(&golden, "keys").iter().map(row) {
            report.check(&case[0], query_from_context_key(text(&case[0])), Some(&case[1]).filter(|want| !want.is_null()).map(query));
        }
    }

    #[test]
    fn work_is_shared_by_kind_in_stored_order() {
        let (golden, mut report) = (golden("ranking"), Report::default());
        let work = golden.get("work").unwrap();
        let graph = parse_graph(work.get("graph").unwrap()).unwrap();
        for run in list(work, "runs") {
            let part = |key| field(run, key).unwrap();
            let times = num(run.get("times").unwrap()) as usize;
            for (times, want) in [(times, run.get("enough").unwrap()), (times + 1, run.get("short").unwrap())] {
                let long = "a".repeat(times) + part("end");
                let key = format!("{}{long}", part("prefix"));
                let mut query = query(run.get("other").unwrap());
                *(if part("field") == "file" { &mut query.file } else { &mut query.command }) = Some(long);
                report.check((part("field"), times), hits(&graph, &query), texts(want.get("hits").unwrap()));
                let own = ActionMatcher::new(&graph).matches(part("field"), &key);
                report.check((part("field"), times, "own"), own, want.get("own").unwrap().as_bool().unwrap());
            }
        }
    }

    #[test]
    fn generic_words_do_not_reach_a_lesson() {
        let mut report = Report::default();
        for case in list(&golden("ranking"), "words").iter().map(row) {
            let rule = format!("{} zebra", text(&case[0]));
            let lesson = Lesson {
                rule: rule.clone(),
                rationale: None,
                topics: Vec::new(),
                triggers: Vec::new(),
                evidence: Vec::new(),
                status: Status::Active,
                superseded_by: None,
                created_at: "2026-06-01".into(),
                always: false,
            };
            let graph = Graph { lessons: [("l", lesson)].into_iter().collect(), ..Graph::default() };
            let query = Query { keyword: Some(rule), ..Query::default() };
            let found = match_lessons(&graph, &query, &Corpus::new(&graph, query_terms(&query)));
            report.check(&case[0], found.lexical_count == 1, case[1].as_bool().unwrap());
        }
    }
}
