//! The keys that rules are compared with.
use crate::js::text::{collapse_spaces, lower, trim, trim_end};

/// Two active lessons may not share this one: the rule in lower case with single spaces.
pub fn normalize_rule(rule: &str) -> String {
    lower(&collapse_spaces(trim(rule)))
}

/// A wider key for a new rule: `prefer x.` and `"prefer x"` are one rule, so a second capture
/// updates the first lesson. The normalized rule without closing `.!;:` and without quotes around
/// the whole text.
pub fn loose_rule_key(normalized_rule: &str) -> &str {
    let mut key = normalized_rule;
    loop {
        let next = unwrap_quotes(trim_end(key.trim_end_matches(['.', '!', ';', ':'])));
        if next == key {
            break;
        }
        key = next;
    }
    if key.is_empty() { normalized_rule } else { key }
}

/// The text inside one pair of quotes, or the text itself: `'a' and 'b'` is not a quoted text.
fn unwrap_quotes(text: &str) -> &str {
    let mut inner = text.chars();
    let (Some(open), Some(last)) = (inner.next(), inner.next_back()) else { return text };
    let close = match open {
        '"' | '\'' | '`' => open,
        '“' => '”',
        '‘' => '’',
        _ => return text,
    };
    let inner = inner.as_str();
    if last == close && !inner.contains([open, close]) { trim(inner) } else { text }
}
