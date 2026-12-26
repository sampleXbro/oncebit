//! Keyword triggers that will hardly ever match.
use crate::js::text::lower;
use crate::lessons::text::terms::{tokenize, words};

/// The words of a longer pattern rarely stand side by side in a query.
pub const MAX_RECOMMENDED_KEYWORD_TOKENS: usize = 5;

pub fn is_low_signal_keyword(pattern: &str) -> bool {
    tokenize(pattern).len() > MAX_RECOMMENDED_KEYWORD_TOKENS
}

/// True for a phrase with a stop word or a single letter. Recall leaves it out of the pattern but not
/// out of the query, so `state of the art` cannot match its own text.
pub fn keyword_needle_loses_tokens(pattern: &str) -> bool {
    let all = words(&lower(pattern)).count();
    all > 1 && tokenize(pattern).len() < all
}
