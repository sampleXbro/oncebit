//! The YAML reader and what works with it, against the `yaml` package and AgentsMesh.
mod common;
use common::{golden, list, text, Report};
use oncebit::js::{number::num, quote, Json};
use oncebit::yaml::parse;

/// JSON text that also tells apart what JSON cannot: -0, NaN and the infinities.
fn show(value: &Json) -> String {
    match value {
        Json::Num(n) if *n == 0.0 && n.is_sign_negative() => "-0".into(),
        Json::Num(n) => num(*n),
        Json::Arr(items) => format!("[{}]", items.iter().map(show).collect::<Vec<_>>().join(",")),
        Json::Obj(map) => {
            let fields = map.iter().map(|(key, value)| format!("{}:{}", quote(key), show(value)));
            format!("{{{}}}", fields.collect::<Vec<_>>().join(","))
        }
        other => oncebit::js::to_json(other),
    }
}

fn compare(group: &str, brief: fn(String) -> String) {
    let golden = golden("yaml");
    let mut report = Report::default();
    for case in list(&golden, group) {
        let case = case.as_arr().unwrap();
        let got = parse(text(&case[0])).map(|value| show(&value)).map_err(brief);
        // A text may have a second problem that only the package reports.
        let is_refused = got.as_ref().is_err_and(|message| message.contains(" not supported"));
        match case {
            [_] => report.check(&case[0], got.is_err(), true),
            [_, _, _] if is_refused => {}
            [_, _, Json::Null] => report.check(&case[0], got.is_err(), true),
            [_, value] => report.check(&case[0], got, Ok(text(value).to_string())),
            [_, _, message] => report.check(&case[0], got, Err(text(message).to_string())),
            _ => panic!("{case:?}"),
        }
    }
}

#[test]
fn reads_texts_like_the_package() {
    compare("texts", |message| message);
}

#[test]
fn refuses_what_it_does_not_support() {
    compare("refused", |message| message);
}

#[test]
fn reads_random_texts_like_the_package() {
    compare("random", |message| message.split(":\n\n").next().unwrap_or_default().to_string());
}

#[test]
fn reads_broken_texts_without_a_panic() {
    for case in list(&golden("yaml"), "texts") {
        let whole = text(&case.as_arr().unwrap()[0]);
        // The long ones repeat a word or a line many times.
        for (at, c) in whole.char_indices().take(200) {
            let (before, after) = whole.split_at(at);
            let _ = (parse(before), parse(after), parse(&format!("{before}{}", &after[c.len_utf8()..])));
        }
    }
}

#[test]
fn limits_nesting_and_copies() {
    let nested: [fn(usize) -> String; 4] = [
        |depth| "[".repeat(depth) + &"]".repeat(depth),
        |depth| "{a: ".repeat(depth) + &"}".repeat(depth),
        |depth| "- ".repeat(depth),
        |depth| (0..depth).map(|column| " ".repeat(column) + "a:\n").collect(),
    ];
    let mut report = Report::default();
    for (kind, nested) in nested.iter().enumerate() {
        // The document is a level, too.
        report.check(kind, parse(&nested(99)).map(|_| ()), Ok(()));
        for depth in [100, 2000] {
            let message = parse(&nested(depth)).unwrap_err();
            report.check(kind, message.starts_with("Nesting of more than 100 levels is not supported at line "), true);
        }
    }
    let copied = |size: usize| parse(&format!("- &a {}\n{}", "x".repeat(size), "- *a\n".repeat(99))).map(|_| ());
    report.check("copies", copied(100_000), Ok(()));
    report.check("copies", copied(200_000), Err("The aliases copy too much text".into()));
}
