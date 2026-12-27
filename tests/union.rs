//! The union of two branches against answers of AgentsMesh.
mod common;

use common::{Report, field, golden, text};
use oncebit::js::{Json, to_json};
use oncebit::lessons::graph::{graph_to_json, stable_json};
use oncebit::lessons::union::sides::{
    MergedSides, Side, describe_unreadable_base, describe_unreadable_side, misses_merge_result, parse_graph_text, union_graph_texts,
};

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";

fn answer(union: &MergedSides) -> Vec<(&'static str, Option<Json>)> {
    let merged = &union.merged;
    let keys = [merged.lessons.keys().collect::<Vec<_>>(), merged.topics.keys().collect(), merged.triggers.keys().collect()];
    let ids = [("ours", Some(Json::strings(&union.lesson_ids.ours))), ("theirs", Some(Json::strings(&union.lesson_ids.theirs)))];
    vec![
        ("merged", Some(Json::from(stable_json(&graph_to_json(merged)).as_str()))),
        ("keys", Some(Json::Arr(keys.into_iter().map(Json::strings).collect()))),
        ("lessonIds", Some(Json::object(ids))),
        ("introduced", Some(Json::strings(&union.introduced))),
        ("baseUnreadable", union.base_unreadable.as_deref().map(Json::from)),
        ("baseText", union.base_unreadable.as_deref().map(|detail| Json::from(describe_unreadable_base(GRAPH, detail).as_str()))),
    ]
}

#[test]
fn two_branches_become_one_graph_as_in_the_host() {
    let golden = golden("union");
    let mut report = Report::default();
    for case in golden.as_arr().unwrap() {
        let input = || to_json(case).chars().take(3000).collect::<String>();
        let got = match union_graph_texts(field(case, "base"), field(case, "ours"), field(case, "theirs")) {
            Ok(union) => {
                for file in case.get("files").and_then(Json::as_arr).unwrap_or_default() {
                    let [graph, misses] = file.as_arr().unwrap() else { panic!("{file:?}") };
                    let graph = parse_graph_text(text(graph)).unwrap().0;
                    report.check((input(), file), Json::Bool(misses_merge_result(&union, &graph)), misses.clone());
                }
                answer(&union)
            }
            Err(side) => vec![
                ("side", Some(Json::from(if side.side == Side::Ours { "ours" } else { "theirs" }))),
                ("detail", Some(Json::from(side.detail.as_str()))),
                ("newer", side.newer_version.map(Json::Num)),
                ("text", Some(Json::from(describe_unreadable_side(GRAPH, &side).as_str()))),
            ],
        };
        for (name, got) in got {
            report.check((name, input()), got, case.get(name).cloned());
        }
    }
}

/// Rust text cannot hold half of a pair. Combining such a side would write another character.
#[test]
fn half_a_unicode_pair_is_not_combined() {
    let graph = |rule: &str| {
        let lesson = format!(r#"{{"rule":"{rule}","topics":["t"],"triggers":[],"evidence":[],"status":"active","createdAt":"2026-06-01"}}"#);
        format!(r#"{{"version":2,"lessons":{{"a":{lesson}}},"topics":{{"t":{{"summary":"T."}}}},"triggers":{{}}}}"#)
    };
    let (good, half) = (graph("A."), graph(r"A \ud83d."));
    let failure = union_graph_texts(None, Some(&good), Some(&half)).unwrap_err();
    assert_eq!((failure.side, failure.newer_version), (Side::Theirs, None));
    assert_eq!(
        describe_unreadable_side(GRAPH, &failure),
        ".agentsmesh/lessons/lessons.json on the incoming branch is not a valid lessons graph (half of a Unicode pair, such as \
         \\ud83d, which oncebit cannot keep), so the two sides cannot be combined automatically."
    );
    // The ancestor is only compared, never written.
    let union = union_graph_texts(Some(&half), Some(&good), Some(&good)).unwrap();
    assert_eq!((union.base_unreadable, union.lesson_ids.theirs), (None, vec!["a".to_string()]));
    assert!(union_graph_texts(None, Some(&good), Some(&graph(r"\ud83d\ude00"))).is_ok());
}
