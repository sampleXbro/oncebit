//! Rules for the keys of maps.
use super::Composer;
use crate::js::number::num;
use crate::js::text::len;
use crate::js::{to_json, Json};
use crate::yaml::node::{Content, Node};
use crate::yaml::parser::tree::{has, Part};
use crate::yaml::token::{Kind, Token};
use std::collections::HashSet;

/// Whether a key with this value was seen before. `1` and `"1"` are different keys.
pub fn is_repeated(seen: &mut HashSet<String>, key: &Node) -> bool {
    let id = match &key.content {
        Content::Scalar(Json::Num(number)) if number.is_nan() => return false,
        Content::Scalar(Json::Num(number)) => num(*number),
        Content::Scalar(value) => to_json(value),
        _ => return false,
    };
    !seen.insert(id)
}

/// Whether a key goes over more than one line.
pub fn spans_lines(key: &Part) -> bool {
    let has_newline = |tokens: &[Token]| has(tokens, Kind::Newline);
    match key.kind() {
        Kind::Flow => key.items.iter().any(|item| {
            has_newline(&item.start)
                || item.sep.as_deref().is_some_and(has_newline)
                || [&item.key, &item.value].into_iter().flatten().any(|part| spans_lines(part))
        }),
        kind if kind.is_scalar() => key.token.source.contains('\n') || has_newline(&key.end),
        _ => true,
    }
}

impl Composer<'_> {
    /// Whether the `:` stands too far away from the start of its key.
    pub fn is_far(&self, key: usize, colon: usize) -> bool {
        colon > key + 1024 && self.text.get(key..colon).is_some_and(|between| len(between) > 1024)
    }
}
