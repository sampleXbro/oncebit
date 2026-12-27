//! Which lines of a failed command name the error. Tools print a banner or a bare path first, the same one for
//! every failure. The patterns are the ones of AgentsMesh.
use crate::js::{Regex, text::{lower, slice}};
use std::sync::LazyLock;

/// Longer lines are matched by their start.
const MAX_MATCHED: usize = 200;

/// Up to three words in front that are no plain words: `a.c:3:5:`, `[x]`, `│`, `#5`, `web test:`.
fn starts(options: &[&str], flags: &str) -> Regex {
    Regex::new(&format!(r"^(?:\w*[^\w\s]\S*\s+){{0,3}}(?:{})", options.join("|")), flags)
}

static PASSES: LazyLock<Regex> = LazyLock::new(|| {
    let options = [
        "[✓✔√] ",
        r"ok \d",
        r"pass(?:ed)?\b",
        r"\[?(?:warn(?:ing)?|info|debug|note|hint)\b",
        r"npm (?:warn|notice)\b",
        r".* \.\.\. ok$",
        r"● console\b",
    ];
    starts(&options, "i")
});
static FAILED_TEST: LazyLock<Regex> = LazyLock::new(|| {
    let options = [
        "Command timed out after ",
        r"FAIL(?:ED)?\s.*(?:\s>\s|::)", // vitest, pytest
        "FAIL: ", // go, unittest
        r"● \S", // jest
        r"not ok \d", // TAP
        r"^\d+\) \S", // mocha, playwright, phpunit
        r"\(fail\) ", // bun
        r"\S.* \.\.\. FAILED\b", // cargo, deno
        r"\S.* > .* FAILED$", // gradle
        r"Failed \S+ \[", // dotnet
        r"✖ .*\(\d[\d.]*ms\)$", // node
    ];
    starts(&options, "")
});
static ERROR_LABEL: LazyLock<Regex> = LazyLock::new(|| {
    let options = [
        r"(?:E\s+)?(?:[a-z][\w.$]*\s){0,2}[\w.$]*(?:error|exception|fatal|panic)(?:\s?\[\w+\])?:(?:\s|$)",
        r"(?:E\s+)?[\w.$]+(?:error|exception)$",
        r"\[?error\]?\s+\S",
        r"\[?err_\w+\]?\s+\S",
        r"npm\s+err(?:or|!)\s+\S",
        "(?:an|cmake) error ",
        "exception in thread ",
        "thread .* panicked at ",
        "what went wrong:", // gradle
        r"e:\s+\S", // apt, kotlin
        r"conflict \(",
        r"! \[(?:remote )?rejected\]",
        r"curl: \(\d",
        "gh: ",
    ];
    starts(&options, "i")
});
/// The wrapper reports that the program inside it failed; that one tells more.
static RELAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("exit(?:ed|ing)? (?:with )?(?:code|status)|previous error|to rerun pass|lifecycle|command failed", "i")
});
/// `./main.go:5:2: undefined: foo` or `subprocess.TimeoutExpired: …`.
static PLACED: LazyLock<Regex> = LazyLock::new(|| starts(&[r"\S+:\d+:\d+: \S", r"(?:\w+\.)+[A-Z]\w+: \S"], ""));

const PHRASES: [&str; 13] = [
    "no such file or directory", "command not found", "no matches found", "permission denied", "no test files found",
    "no tests found", "not recognized", "connection refused", "timed out", "undefined: ", "segmentation fault",
    "out of memory", "killed",
];
/// Prose holds these words too, so a phrase goes first.
const WORDS: [&str; 10] = [
    "cannot ", "can't ", "could not ", "couldn't ", "unable to ", "not found", "no such ", "denied", "refused",
    "unexpected ",
];

/// A command can print source code: `* a comment` names no error, and neither does a line with this at its end.
const CODE: [char; 4] = [',', ';', '(', '['];
static COMMENT: LazyLock<Regex> = LazyLock::new(|| starts(&["[*#] ", "/[/*]"], ""));

/// Words of a label: without other words the line does not name the error.
static LABEL_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    let words = "npm|err(?:or|no)?|exception|fatal|panic|code|path|syscall|command failed|compilation|during build|\
        test suite failed to run|thread|panicked at|what went wrong";
    Regex::new(&format!(r"\b(?:{words})\b"), "")
});

struct Line<'t> {
    text: &'t str,
    head: String,
    skipped: bool,
}

/// `class_of` gives the class of one line. The order: a failed test, an error label, a fixed phrase, a loose word, a
/// line about another program that failed, the first line with words. The name of a test does not say what went wrong,
/// so the line with its error follows when there is one.
pub(super) fn telling_lines<'t>(output: &'t [String], class_of: fn(&str) -> String) -> Vec<&'t str> {
    let lines: Vec<Line> = output.iter().filter(|line| !is_banner(line)).map(|line| read(line)).collect();
    let with_words = |line: &Line<'t>| has_words(&class_of(line.text)).then_some(line.text);
    let search = |names: &dyn Fn(&Line) -> bool| {
        let named = lines.iter().enumerate().filter(|(_, line)| !line.skipped && names(line));
        // A label can stand alone, with the error on the next line.
        let mut telling = named.filter_map(|(i, line)| {
            with_words(line).or_else(|| lines.get(i + 1).filter(|next| !next.skipped).and_then(with_words))
        });
        telling.next()
    };
    // A quoted value can hold the words too, and the class leaves it out.
    let says = |line: &Line, options: &[&str]| holds(&lower(&line.head), options) && holds(&class_of(line.text), options);
    let failed_test = search(&|line| FAILED_TEST.is_match(&line.head));
    let error = search(&|line| ERROR_LABEL.is_match(&line.head) && !RELAY.is_match(&line.head))
        .or_else(|| search(&|line| PLACED.is_match(&line.head) || says(line, &PHRASES)))
        .or_else(|| search(&|line| !COMMENT.is_match(&line.head) && says(line, &WORDS)));
    if failed_test.is_some() {
        return failed_test.into_iter().chain(error).collect();
    }
    let other = || search(&|line| ERROR_LABEL.is_match(&line.head)).or_else(|| lines.iter().find_map(with_words));
    error.or_else(other).into_iter().collect()
}

fn read(text: &str) -> Line<'_> {
    let head = slice(text, 0, MAX_MATCHED);
    let skipped = PASSES.is_match(&head) || text.ends_with(CODE);
    Line { text, head, skipped }
}

/// What a package manager prints before it runs a script.
fn is_banner(line: &str) -> bool {
    line.starts_with("> ") || line.starts_with("$ ")
}

fn holds(text: &str, options: &[&str]) -> bool {
    options.iter().any(|option| text.contains(option))
}

/// Three letters in a row, of any common script; `…` and `─` are no letters.
fn has_words(class: &str) -> bool {
    let is_letter = |c: char| matches!(c, 'a'..='z' | '\u{df}'..='\u{1fff}' | '\u{3040}'..='\u{d7ff}');
    LABEL_WORDS.replace_all(class, "").split(|c| !is_letter(c)).any(|word| word.chars().count() >= 3)
}
