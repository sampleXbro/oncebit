//! The linear pattern matcher against answers of AgentsMesh.
mod common;

use common::{Report, golden, list, text};
use oncebit::js::Json;
use oncebit::lessons::linear::{ast::Atom, compile_linear_matcher, parse::parse_regex, shortest::shortest_match};
use oncebit::lessons::matching::command::{get_command_matcher, is_safe_regex_pattern};
use oncebit::lessons::matching::command_breadth::{COMMAND_PROBE_CORPUS, is_broad_command_pattern};
use oncebit::lessons::types::WorkBudget;
use std::sync::Arc;

const PLENTY: i64 = 1_000_000;

/// Whether the pattern matches and the work it took; `None` for a refused pattern.
fn run(pattern: &str, input: &str, budget: i64) -> Option<(bool, i64)> {
    let mut work = WorkBudget { remaining: budget };
    let hit = get_command_matcher(pattern)?.test(input, &mut work);
    Some((hit, budget - work.remaining))
}

fn row(value: &Json) -> &[Json] {
    value.as_arr().unwrap()
}

fn int(value: &Json) -> i64 {
    value.as_num().unwrap() as i64
}

fn ints(value: &Json) -> Vec<i64> {
    row(value).iter().map(int).collect()
}

/// A long text is kept as `[piece, times]`.
fn long(parts: &Json) -> String {
    row(parts).iter().map(|part| text(&row(part)[0]).repeat(int(&row(part)[1]) as usize)).collect()
}

#[test]
fn patterns_match_and_spend_work_as_in_the_host() {
    let golden = golden("linear");
    let inputs: Vec<&str> = list(&golden, "inputs").iter().map(text).collect();
    let mut report = Report::default();
    for case in list(&golden, "known").iter().chain(list(&golden, "made")) {
        let pattern = text(&row(case)[0]);
        let verdict = (is_safe_regex_pattern(pattern), is_broad_command_pattern(pattern));
        let [_, broad, runs] = row(case) else {
            report.check(pattern, verdict, (false, false));
            continue;
        };
        report.check(pattern, verdict, (true, int(broad) == 1));
        for want in ints(runs).chunks(6) {
            let input = inputs[want[0] as usize];
            report.check((pattern, input), run(pattern, input, PLENTY), Some((want[1] == 1, want[2])));
            report.check((pattern, input, want[3]), run(pattern, input, want[3]), Some((want[4] == 1, want[5])));
        }
    }
}

#[test]
fn one_unit_patterns_take_the_same_units() {
    let mut report = Report::default();
    for case in list(&golden("linear"), "units") {
        let pattern = text(&row(case)[0]);
        let parsed = parse_regex(pattern).unwrap();
        let takes = |unit: &u16| match &parsed[0][0].atom {
            Atom::Unit(wanted) => unit == wanted,
            Atom::Class(units) => units.contains(*unit),
            other => panic!("{pattern}: {other:?}"),
        };
        let mut ranges: Vec<[u16; 2]> = Vec::new();
        for unit in (0..=u16::MAX).filter(takes) {
            match ranges.last_mut() {
                Some([_, to]) if *to + 1 == unit => *to = unit,
                _ => ranges.push([unit, unit]),
            }
        }
        let got: Vec<i64> = ranges.concat().into_iter().map(i64::from).collect();
        report.check(pattern, got, ints(&row(case)[1]));
    }
}

#[test]
fn patterns_fix_as_much_of_a_command_as_in_the_host() {
    let mut report = Report::default();
    for case in list(&golden("linear"), "shortest") {
        let pattern = text(&row(case)[0]);
        report.check(pattern, shortest_match(pattern) as i64, int(&row(case)[1]));
    }
    assert_eq!(shortest_match(&("(a{1000}".repeat(20) + &"){1000}".repeat(20))), usize::MAX);
}

#[test]
fn limits_are_the_same() {
    let mut report = Report::default();
    for case in list(&golden("linear"), "limits") {
        let want = match row(case) {
            [_, hit, spent] => Some((int(hit) == 1, int(spent))),
            _ => None,
        };
        report.check(case, run(&long(&row(case)[0]), "aaaab", PLENTY), want);
    }
}

#[test]
fn long_commands_stop_at_the_budget() {
    let mut report = Report::default();
    for case in list(&golden("linear"), "heavy") {
        let [pattern, input, budget, hit, spent] = row(case) else { panic!("{case:?}") };
        report.check(case, run(text(pattern), &long(input), int(budget)), Some((int(hit) == 1, int(spent))));
    }
}

#[test]
fn the_probe_commands_are_the_same() {
    let golden = golden("linear");
    let commands: Vec<&str> = list(&golden, "corpus").iter().map(text).collect();
    assert_eq!(commands, COMMAND_PROBE_CORPUS);
}

#[test]
fn one_budget_is_shared_by_all_patterns() {
    let mut work = WorkBudget { remaining: 50 };
    let costly = get_command_matcher("a{20}b").unwrap();
    assert!(!costly.test(&"a".repeat(100), &mut work));
    let left = work.remaining;
    assert!(left <= 0);
    assert!(!get_command_matcher("git").unwrap().test("git", &mut work));
    assert_eq!(work.remaining, left, "nothing is spent when nothing is left");
}

#[test]
fn a_pattern_is_compiled_once_for_all_threads() {
    let run = || compile_linear_matcher(r"\bonce\b").unwrap();
    let matchers: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8).map(|_| scope.spawn(run)).collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    });
    assert!(matchers.iter().all(|matcher| Arc::ptr_eq(matcher, &matchers[0])));
}

#[test]
fn huge_patterns_are_refused_without_a_crash() {
    for piece in ["(", "(a|", "(?:", "(?<n>", "[", "[a-", "\\\\", "{1", "{", "|", "a{1000}", ")"] {
        assert!(compile_linear_matcher(&piece.repeat(200_000)).is_none(), "{piece}");
    }
    for (open, close) in [("(", ")"), ("(", ")*"), ("(a|b", ")+"), ("(", "a)?")] {
        let nested = |depth: usize| compile_linear_matcher(&(open.repeat(depth) + &close.repeat(depth)));
        assert!(nested(250).is_some(), "{open}{close}");
        nested(500); // Accepted or not, it must fit on the stack.
        assert!(nested(501).is_none(), "{open}{close}");
        assert!(nested(100_000).is_none(), "{open}{close}");
    }
}
