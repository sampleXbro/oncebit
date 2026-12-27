//! The JavaScript-compatible primitives against answers written by Node.js.
mod common;

use common::Report;
use oncebit::js::{self, Json, Map, date, number, parse_json, sha1, text, to_json, to_json_pretty, unicode};

fn golden() -> Json {
    common::golden("js")
}

fn rows(golden: &Json, name: &str) -> Vec<Vec<Json>> {
    let rows = golden.get(name).unwrap().as_arr().unwrap();
    assert!(!rows.is_empty(), "{name} has no cases");
    rows.iter().map(|row| row.as_arr().unwrap().to_vec()).collect()
}

fn s(value: &Json) -> &str {
    value.as_str().unwrap()
}

fn check(report: &mut Report, input: impl std::fmt::Debug, got: &str, want: &str) {
    report.check(input, got, want);
}

#[test]
fn numbers_print_and_round_as_in_node() {
    let mut bad = Report::default();
    for row in rows(&golden(), "numbers") {
        let x = row[0].as_num().unwrap();
        check(&mut bad, x, &number::num(x), s(&row[1]));
        for (places, want) in [(1, &row[2]), (2, &row[3])] {
            if let Some(want) = want.as_str() {
                check(&mut bad, (x, places), &number::to_fixed(x, places), want);
            }
        }
        check(&mut bad, (x, "round"), &number::num(number::round(x)), &number::num(row[4].as_num().unwrap()));
    }
}

#[test]
fn whole_numbers_print_in_base_36_as_in_node() {
    let printed = [(0, "0"), (35, "z"), (36, "10"), (4_294_967_295, "1z141z3"), (1_766_534_400_000, "mjj8yyo0"), (9_007_199_254_740_991, "2gosa7pa2gv")];
    for (whole, want) in printed {
        assert_eq!(number::base36(whole), want);
    }
}

#[test]
fn json_reads_prints_and_fails_as_in_node() {
    let mut bad = Report::default();
    for row in rows(&golden(), "json") {
        let parsed = parse_json(s(&row[0]));
        let show = |print: fn(&Json) -> String| match &parsed {
            Ok(value) => print(value),
            Err(reason) => format!("! {reason}"),
        };
        check(&mut bad, &row[0], &show(to_json), s(&row[1]));
        check(&mut bad, &row[0], &show(to_json_pretty), s(&row[2]));
    }
}

#[test]
fn deep_json_is_read_without_a_crash() {
    let nested = |open: &str, inside: &str, close: &str, depth| format!("{}{inside}{}", open.repeat(depth), close.repeat(depth));
    let kept = nested("[", "[7]", "]", 999);
    assert_eq!(to_json(&parse_json(&kept).unwrap()), kept);
    // What is nested deeper becomes null.
    assert_eq!(to_json(&parse_json(&nested("[", "[7]", "]", 1000)).unwrap()), nested("[", "null", "]", 1000));
    let mixed = nested(r#"[{}, {"k" : [ ] , "l":"#, "0", "} ]", 200_000);
    assert_eq!(parse_json(&format!(r#"{{"x":{mixed}, "y": 2}}"#)).unwrap().get("y"), Some(&Json::Num(2.0)));
    // The texts of Node.js.
    for (inside, close, reason) in [
        ("", "", "Unexpected end of JSON input"),
        ("1,", "]", "Unexpected token ']', ...\"[[[[[[[[1,]]]]]]]]]]\"... is not valid JSON"),
        ("1 2", "]", "Expected ',' or ']' after array element in JSON at position 200002 (line 1 column 200003)"),
        ("{1", "]", "Expected property name or '}' in JSON at position 200001 (line 1 column 200002)"),
        ("{\"a\" 1", "]", "Expected ':' after property name in JSON at position 200005 (line 1 column 200006)"),
        ("{\"a\":1]", "]", "Expected ',' or '}' after property value in JSON at position 200006 (line 1 column 200007)"),
        ("{\"a\":1,}", "]", "Expected double-quoted property name in JSON at position 200007 (line 1 column 200008)"),
    ] {
        assert_eq!(parse_json(&nested("[", inside, close, 200_000)), Err(reason.into()), "{inside}");
    }
}

#[test]
fn objects_keep_their_order_and_read_fast() {
    // Every order of adding keys gives the same as reading them all at once.
    let words = ["7", "b", "10", "0", "a", "01", "7", "-1", "4294967294", "4294967295", "", "b", "2", "10"];
    for start in 0..words.len() {
        let keys = words.iter().cycle().skip(start).take(words.len()).enumerate();
        let entries: Vec<(&str, usize)> = keys.map(|(value, key)| (*key, value)).collect();
        let mut added = Map::new();
        for (key, value) in &entries {
            added.insert(*key, *value);
        }
        let mut read: Map<usize> = entries.into_iter().collect();
        assert_eq!(read, added);
        assert!(read.iter().all(|(key, value)| read.get(key) == Some(value)));
        for key in ["5", "c"] {
            assert_eq!(read.insert(key, 0), added.insert(key, 0));
        }
        assert_eq!(read, added);
    }
    // Takes minutes when each key moves the ones behind it.
    let fields: Vec<String> = (0..200_000).rev().map(|n| format!("\"{n}\":{n}")).collect();
    let Json::Obj(object) = parse_json(&format!("{{{}}}", fields.join(","))).unwrap() else { panic!("no object") };
    assert!(object.iter().enumerate().all(|(n, (key, _))| key == n.to_string()));
    assert_eq!(object.len(), 200_000);
}

#[test]
fn half_surrogates_are_reported() {
    assert_eq!(js::parse_json_checked(r#""\ud83d x""#), Ok((Json::from("\u{fffd} x"), true)));
    assert_eq!(js::parse_json_checked(r#""\ud83d\ude00""#), Ok((Json::from("😀"), false)));
}

#[test]
fn regex_syntax_errors_match_node() {
    let mut bad = Report::default();
    for row in rows(&golden(), "syntax") {
        let got = js::regex::syntax_error(s(&row[0])).unwrap_or("fine".into());
        check(&mut bad, &row[0], &got, row[1].as_str().unwrap_or("fine"));
    }
    let nested = |open: &str, n: usize| js::regex::syntax_error(&format!("{}{}", open.repeat(n), ")".repeat(n)));
    assert_eq!(nested("(", 32_767), None);
    assert_eq!(nested("(", 32_768).as_deref(), Some("Too many captures"));
    assert_eq!(nested("(?:", 60_000), None);
}

#[test]
fn built_in_patterns_match_and_replace_as_in_node() {
    let mut bad = Report::default();
    for row in rows(&golden(), "runs") {
        let regex = js::Regex::new(s(&row[0]), s(&row[1]));
        let input = s(&row[2]);
        let found = regex.find_all(input).into_iter().map(|groups| {
            Json::Arr(groups.into_iter().map(|g| g.map_or(Json::Null, |(from, to)| Json::from(&input[from..to]))).collect())
        });
        check(&mut bad, (&row[0], input), &to_json(&Json::Arr(found.collect())), &to_json(&row[3]));
        check(&mut bad, (&row[0], input), &regex.replace_all(input, "<$1|>"), s(&row[4]));
    }
}

#[test]
fn a_limited_repeat_does_not_try_every_combination() {
    for (pattern, input) in [("a{0,40}b", "a".repeat(60)), ("(?:ab?){1,40}c", "ab".repeat(40)), ("a{0,40}?b", "a".repeat(60))] {
        assert!(!js::Regex::new(pattern, "").is_match(&input), "{pattern}");
    }
}

#[test]
fn text_helpers_match_node() {
    let golden = golden();
    let mut bad = Report::default();
    for row in rows(&golden, "texts") {
        let input = s(&row[0]);
        assert_eq!(text::len(input) as f64, row[1].as_num().unwrap(), "{input:?}");
        check(&mut bad, (input, "slice(1, 3)"), &text::slice(input, 1, 3), s(&row[2]));
        check(&mut bad, (input, "slice(2)"), &text::slice(input, 2, usize::MAX), s(&row[3]));
        check(&mut bad, (input, "trim"), text::trim(input), s(&row[4]));
        check(&mut bad, (input, "lower"), &text::lower(input), s(&row[5]));
        check(&mut bad, (input, "collapse"), &text::collapse_spaces(input), s(&row[6]));
        check(&mut bad, (input, "quote"), &js::quote(input), s(&row[7]));
    }
    let sorted = rows(&golden, "sorted");
    let mut list: Vec<String> = sorted[0].iter().map(|v| s(v).to_string()).collect();
    text::sort(&mut list);
    assert_eq!(to_json(&Json::strings(list)), to_json(&Json::Arr(sorted[1].clone())));
}

#[test]
fn unicode_normalization_matches_node() {
    let mut bad = Report::default();
    for row in rows(&golden(), "unicode") {
        check(&mut bad, &row[0], &unicode::nfc(s(&row[0])), s(&row[1]));
        check(&mut bad, &row[0], &unicode::nfkd(s(&row[0])), s(&row[2]));
    }
}

#[test]
fn dates_and_hashes_match_node() {
    let golden = golden();
    let mut bad = Report::default();
    for row in rows(&golden, "dates") {
        let got = date::parse(s(&row[0]));
        let show = |ms: Option<f64>| ms.map_or("none".to_string(), number::num);
        check(&mut bad, &row[0], &show(got.map(|ms| ms as f64)), &show(row[1].as_num()));
        check(&mut bad, &row[0], &got.map_or("none".into(), date::iso), row[2].as_str().unwrap_or("none"));
    }
    for row in rows(&golden, "sha1") {
        check(&mut bad, &row[0], &sha1::sha1_hex(s(&row[0]).as_bytes()), s(&row[1]));
    }
}
