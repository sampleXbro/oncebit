//! The checks for ids and dates against the patterns of AgentsMesh that they stand for.
mod common;

use common::{Report, random::Random};
use oncebit::js::Regex;
use oncebit::lessons::graph::shape::{is_date, is_id};

/// Letters next to the borders of the allowed ranges, and some that only look like digits.
const ID_PARTS: [&str; 20] = ["a", "z", "0", "9", "-", "abc-1", "`", "{", "/", ":", "A", "Z", "_", ".", " ", "\n", "é", "\u{212a}", "٣", "\0"];
const DATE_PARTS: [&str; 24] =
    ["2026", "-", "01", "T", ":", "00", ".", "1", "Z", "2", "/", ";", "t", "z", " ", "\n", "+", "２", "٣", "2026-01-01", "T00:00:00", ".123", "-01", ":59"];

#[test]
fn ids_have_the_same_letters() {
    let (pattern, mut report) = (Regex::new("^[a-z0-9-]+$", ""), Report::default());
    for code in 0..=0x3ff {
        let text = String::from_iter(char::from_u32(code));
        report.check(code, is_id(&text), pattern.is_match(&text));
    }
    let mut random = Random::new(1);
    for _ in 0..20_000 {
        let parts = if random.chance(50) { 6 } else { ID_PARTS.len() };
        let text = random.text(&ID_PARTS[..parts], 5);
        report.check(&text, is_id(&text), pattern.is_match(&text));
    }
}

#[test]
fn dates_have_the_same_form() {
    let pattern = Regex::new(r"^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}(\.\d{1,3})?Z?)?$", "");
    let (mut report, mut dates) = (Report::default(), 0);
    let mut check = |text: &str| {
        dates += usize::from(is_date(text));
        report.check(text, is_date(text), pattern.is_match(text));
    };
    let whole = ["2026-01-02", "2026-01-02T03:04:05", "2026-01-02T03:04:05Z", "2026-01-02T03:04:05.6", "2026-01-02T03:04:05.67Z", "2026-01-02T03:04:05.678Z", "2026-01-02T03:04:05.6789Z"];
    for text in whole {
        for end in (0..=text.len()).chain([usize::MAX]) {
            check(text.get(..end).unwrap_or(text));
        }
        // Every place with every letter that a wrong check could take for the right one.
        for at in 0..text.len() {
            for other in ["", "0", "9", "/", ":", ";", "-", ".", "T", "Z", "\n", "é", "３"] {
                check(&format!("{}{other}{}", &text[..at], &text[at + 1..]));
                check(&format!("{}{other}{}", &text[..at], &text[at..]));
            }
        }
        check(&format!("{text}\n"));
    }
    let mut random = Random::new(2);
    for _ in 0..20_000 {
        check(&random.text(&DATE_PARTS, 9));
    }
    drop(report);
    assert!(dates > 100, "only {dates} dates");
}
