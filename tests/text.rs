//! Text and keyword functions against answers of AgentsMesh.
mod common;

use common::{Report, field, golden, list, text};
use oncebit::js::{Json, number};
use oncebit::lessons::curate::strip_markers::strip_legacy_markers;
use oncebit::lessons::graph::{Graph, Lesson, MAX_RULE_LENGTH, Status};
use oncebit::lessons::matching::keyword::{QueryWords, keyword_matches};
use oncebit::lessons::matching::signal::{MAX_RECOMMENDED_KEYWORD_TOKENS, is_low_signal_keyword, keyword_needle_loses_tokens};
use oncebit::lessons::text::conflict::{ConflictSides, has_conflict_markers, split_conflict_sides};
use oncebit::lessons::text::diff::{diff_terms, term_bag};
use oncebit::lessons::text::patch::{PatchInfo, parse_patch, patch_from_tool_input};
use oncebit::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, RECALL_BLOCK_CLOSE, RECALL_BLOCK_OPEN};
use oncebit::lessons::text::rule_line::{cap_rule_payload, clamp_text, code_point_length, safe_rule_line};
use oncebit::lessons::text::terms::{Corpus, bm25, query_terms, tokenize};
use oncebit::lessons::text::{error_class::error_names, failure::failure_text, rule_key::loose_rule_key};
use oncebit::lessons::types::Query;

fn row(case: &Json) -> &[Json] {
    case.as_arr().unwrap()
}

fn texts(list: &Json) -> Vec<String> {
    row(list).iter().map(|item| text(item).to_string()).collect()
}

/// A text, or a list of `[text, times]`.
fn cook(recipe: &Json) -> String {
    match recipe.as_str() {
        Some(whole) => whole.to_string(),
        None => row(recipe).iter().map(|part| text(&row(part)[0]).repeat(count(&row(part)[1]))).collect(),
    }
}

fn count(value: &Json) -> usize {
    value.as_num().unwrap() as usize
}

/// The limit of a case, or the one the host uses by default.
fn limit(value: &Json, default: usize) -> usize {
    if value.is_null() { default } else { count(value) }
}

fn query(value: &Json) -> Query {
    let part = |key| field(value, key).map(str::to_string);
    Query { file: part("file"), command: part("command"), keyword: part("keyword") }
}

fn error_class(text: &str, from_command: bool) -> Option<String> {
    error_names(text, from_command).map(|names| names.class)
}

#[test]
fn constants_are_the_ones_of_the_host() {
    let golden = golden("text");
    let constant = |name| golden.get("constants").unwrap().get(name).unwrap();
    assert_eq!((text(constant("open")), text(constant("close"))), (RECALL_BLOCK_OPEN, RECALL_BLOCK_CLOSE));
    assert_eq!(count(constant("payload")), MAX_RECALL_PAYLOAD_CHARS);
    assert_eq!(count(constant("keywordTokens")), MAX_RECOMMENDED_KEYWORD_TOKENS);
}

#[test]
fn texts_and_queries_give_the_same_terms() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "terms").iter().map(row) {
        report.check(&case[0], tokenize(text(&case[0])), texts(&case[1]));
    }
    for case in list(&golden, "queries") {
        let asked = query(case.get("query").unwrap());
        report.check(&asked, query_terms(&asked), texts(case.get("out").unwrap()));
    }
}

fn graph(rules: &[Json]) -> Graph {
    let lesson = |rule: &Json| Lesson {
        rule: text(&row(rule)[0]).into(),
        rationale: None,
        topics: Vec::new(),
        triggers: Vec::new(),
        evidence: Vec::new(),
        status: row(rule).get(1).map_or(Status::Active, |name| Status::ALL.into_iter().find(|s| s.name() == text(name)).unwrap()),
        superseded_by: None,
        created_at: "2026-01-01".into(),
        always: false,
    };
    let lessons = rules.iter().enumerate().map(|(i, rule)| (format!("l{i}"), lesson(rule))).collect();
    Graph { lessons, ..Graph::default() }
}

#[test]
fn scores_and_logarithms_are_equal_to_the_last_digit() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "scores") {
        let rules = row(case.get("rules").unwrap());
        let graph = graph(rules);
        for ask in list(case, "asks").iter().map(row) {
            let terms = texts(&ask[0]);
            let corpus = Corpus::new(&graph, terms.clone());
            report.check((rules, ask), number::num(bm25(&terms, text(&ask[1]), &corpus)).as_str(), text(&ask[2]));
        }
    }
    for case in list(&golden, "logs").iter().map(row) {
        report.check(&case[0], number::num(number::log(text(&case[0]).parse().unwrap())).as_str(), text(&case[1]));
    }
}

#[test]
fn rule_lines_and_cuts_are_the_same() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "lines").iter().map(row) {
        let line = safe_rule_line(&cook(&case[0]), limit(&case[1], MAX_RULE_LENGTH));
        report.check((&case[0], &case[1]), line, cook(&case[2]));
    }
    for case in list(&golden, "clamps").iter().map(row) {
        let rule = cook(&case[0]);
        report.check((&case[0], &case[1]), clamp_text(&rule, limit(&case[1], MAX_RULE_LENGTH)), cook(&case[2]));
        report.check((&case[0], "length"), code_point_length(&rule), count(&case[3]));
    }
    for case in list(&golden, "caps").iter().map(row) {
        let sizes: Vec<usize> = row(&case[0]).iter().map(count).collect();
        let kept: Vec<usize> = row(&case[2]).iter().map(count).collect();
        let max = limit(&case[1], MAX_RECALL_PAYLOAD_CHARS);
        report.check(case, cap_rule_payload(sizes, |size| *size, max), (kept, count(&case[3])));
    }
}

#[test]
fn rule_keys_and_stripped_rules_are_the_same() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "keys").iter().map(row) {
        report.check(&case[0], loose_rule_key(text(&case[0])), text(&case[1]));
    }
    for case in list(&golden, "markers").iter().map(row) {
        report.check(&case[0], strip_legacy_markers(text(&case[0])).as_str(), text(&case[1]));
    }
}

#[test]
fn payload_texts_are_read_the_same() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "diffs").iter().map(row) {
        report.check(&case[0], diff_terms(&case[0]).as_str(), text(&case[1]));
        if let Some(content) = field(&case[0], "content").filter(|_| case[0].as_obj().unwrap().len() == 1) {
            report.check(content, term_bag(content).as_str(), text(&case[1]));
        }
    }
    for case in list(&golden, "failures") {
        report.check(case.get("payload"), failure_text(case.get("payload").unwrap()), field(case, "out"));
    }
    for case in list(&golden, "errors").iter().map(row) {
        report.check(&case[0], error_class(&cook(&case[0]), false).as_deref(), case[1].as_str());
    }
}

fn patch(value: &Json) -> PatchInfo {
    PatchInfo { paths: texts(value.get("paths").unwrap()), added: field(value, "added").unwrap().into() }
}

#[test]
fn patches_name_the_same_files() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "patches").iter().map(row) {
        report.check(&case[0], parse_patch(text(&case[0])), patch(&case[1]));
    }
    for case in list(&golden, "tools") {
        let want = case.get("out").filter(|out| !out.is_null()).map(patch);
        report.check(case, patch_from_tool_input(case.get("name"), case.get("input")), want);
    }
}

#[test]
fn conflicts_are_found_and_split_the_same() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "conflicts") {
        let file = field(case, "text").unwrap();
        report.check(file, has_conflict_markers(file), case.get("has").unwrap().as_bool().unwrap());
        let want = case.get("sides").filter(|sides| !sides.is_null()).map(|sides| {
            let side = |name| field(sides, name).map(str::to_string);
            ConflictSides { base: side("base"), ours: side("ours").unwrap(), theirs: side("theirs").unwrap() }
        });
        report.check(file, split_conflict_sides(file), want);
    }
}

#[test]
fn keywords_match_the_same() {
    let (golden, mut report) = (golden("text"), Report::default());
    for case in list(&golden, "keywords").iter().map(row) {
        let words = QueryWords::new(&query(&case[1]));
        report.check(case, keyword_matches(text(&case[0]), &words), case[2].as_bool().unwrap());
    }
    for case in list(&golden, "signals").iter().map(row) {
        let pattern = text(&case[0]);
        report.check(pattern, is_low_signal_keyword(pattern), case[1].as_bool().unwrap());
        report.check(pattern, keyword_needle_loses_tokens(pattern), case[2].as_bool().unwrap());
    }
}

/// A pattern that starts anew at every character needs minutes for these texts.
#[test]
fn long_texts_take_one_pass() {
    let long = |unit: &str| unit.repeat(50_000);
    let gap = format!("a{}b", long(" "));
    assert_eq!(safe_rule_line(&long("\0 "), MAX_RULE_LENGTH), "");
    assert_eq!(safe_rule_line(&gap, 14), "a …[truncated]");
    assert_eq!(strip_legacy_markers(&gap), gap);
    assert_eq!(strip_legacy_markers(&long("(also relevant ")), long("(also relevant ").trim_end());
    assert_eq!(error_class(&gap, false).as_deref(), Some("a b"));
    assert_eq!(error_class(&long("x"), false), Some("x".repeat(120)));
    let dots = long(".") + "x";
    assert_eq!(loose_rule_key(&dots), dots);
    assert_eq!(parse_patch(&format!("*** Move to: {gap}")).paths, [gap.as_str()]);
    let call = Json::object([("command", Some(format!("*** Begin Patch{}\n*** Move to: x", &gap[1..]).into()))]);
    assert_eq!(patch_from_tool_input(None, Some(&call)), None);
    assert!(!has_conflict_markers(&long("<")));
}
