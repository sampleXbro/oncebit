//! Words that look like a key, a token or an e-mail address. The logs and the trigger hints must not keep them.
//! This is a net for known shapes: a short password in plain words cannot be told from other words.
use crate::js::{Regex, text::{is_space, lower}};
use std::sync::LazyLock;

static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(&TOKENS.join("|"), "gi"));
/// Slow in a long word, and only `@` can bring the second half in.
static TOKEN_OR_MAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("{}|{MAIL}", TOKENS.join("|")), "gi"));
const TOKENS: [&str; 4] = [
    r"\b(?:gh[oprsu]_|github_pat_|glpat-|dckr_[a-z]{3}_|sk-|[prs]k_(?:live|test)_|xox[a-z]-|xapp-|hvs\.|pypi-ag|aiza|eyj)[\w.-]{12,}",
    // Names in code start like these too, so only one long run counts.
    r"\b(?:hf|npm)_[a-z0-9]{20,}",
    r"\b(?:akia|asia)[a-z0-9]{12,}",
    r"\b[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\b",
];
/// An e-mail address, but not `vitest@4.1.4`.
const MAIL: &str = r"\b[\w.+-]{1,64}@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}\b";
static LONG_RUN: LazyLock<Regex> = LazyLock::new(|| Regex::new("[a-z0-9]{16,}", "gi"));
/// `base64`, `uint8`, `IPv4`, `V2`: numbers that belong to a name in code.
static NAME_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:base|int|float|utf|sha|http|oauth|v)\d+", "gi"));
/// `Test` and `Upload` in `TestS3ToEC2Upload`.
static CAPITAL_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new("[A-Z][a-z]{2,}", ""));

const NAME: &str = "(?:passw(?:or)?d|passphrase|[-_]pass|pwd|secret|token|(?:api|access|private)[-_ ]?key)";
/// What gives a value away, and the value.
static VALUES: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    let sign = r"\s*(?:=>|:=|={1,3}|:)\s*";
    [
        Regex::new(r"\b(bearer |authorization: basic )(\S+)", "gi"),
        Regex::new(r"(\s--?[\w-]+=)(\S+)", "g"),
        // `DB_PASSWORD=x`, `secretAccessKey: x`, but not `tokenizer: x`.
        Regex::new(&format!(r"((?:unexpected )?{NAME}(?:(?:access)?key|[-_][\w-]{{0,40}})?{sign})(\S+)"), "gi"),
        // `--auth-token x`.
        Regex::new(&format!(r"((?:^|\s)--?[\w-]*{NAME}\s+)([^\s-]\S*)"), "gi"),
    ]
});
/// `token: required` and `--token needs a value` say what is wrong and hide no secret.
const PLAIN_WORDS: [&str; 33] = [
    "yes", "no", "true", "false", "null", "none", "undefined", "empty", "missing", "required", "invalid", "incorrect",
    "wrong", "expired", "unknown", "token", "not", "is", "was", "must", "should", "cannot", "too", "and", "or", "for",
    "with", "requires", "needs", "expects", "option", "flag", "argument",
];

/// The text with `mask` in place of tokens and of the values that a name or an option gives away.
pub fn mask_secrets(text: &str, mask: &str) -> String {
    VALUES.iter().fold(mask_tokens(text, mask), |text, pattern| {
        pattern.replace_with(&text, |groups| {
            let [name, value] = [1, 2].map(|group| groups[group].map_or("", |(from, to)| &text[from..to]));
            let is_plain = lower(name).starts_with("unexpected ") || is_plain_word(value);
            format!("{name}{}", if is_plain { value } else { mask })
        })
    })
}

fn is_plain_word(value: &str) -> bool {
    let word = value.trim_end_matches([')', '.', ',', ':', ';', '!']);
    PLAIN_WORDS.iter().any(|plain| plain.eq_ignore_ascii_case(word))
}

fn mask_tokens(text: &str, mask: &str) -> String {
    // No shape holds a space, so each word can be searched alone.
    let by_word = |piece: &str| if piece.contains('@') { &TOKEN_OR_MAIL } else { &TOKEN }.replace_all(piece, mask);
    let text = if text.contains('@') { text.split_inclusive(is_space).map(by_word).collect() } else { by_word(text) };
    LONG_RUN.replace_with(&text, |groups| {
        let run = groups[0].map_or("", |(from, to)| &text[from..to]);
        if is_random(run) { mask.into() } else { run.into() }
    })
}

/// `a1b2` changes between letters and digits often, a name in code does not.
fn is_random(run: &str) -> bool {
    let rest = NAME_NUMBER.replace_all(run, "");
    let parts = rest.as_bytes().chunk_by(|a, b| a.is_ascii_digit() == b.is_ascii_digit()).count();
    parts > 5 || (parts > 3 && CAPITAL_WORD.replace_all(&rest, "").len() >= 10)
}

/// True for one word that looks like a key or a token.
pub fn looks_secret(word: &str) -> bool {
    mask_tokens(word, "") != word
}
