//! Keyword triggers. The words of a pattern must follow each other in the keyword of the query, or in
//! its file and command. Only whole words count: `cat` does not match `category`.
use crate::js::text::lower;
use crate::lessons::text::terms::{tokenize, words};
use crate::lessons::types::Query;

/// The words of a query, split once for all patterns. Stop words stay in, so `read only` does not
/// match `read the only`.
pub struct QueryWords {
    keyword: Vec<String>,
    /// Of the file and the command.
    action: Vec<String>,
}

impl QueryWords {
    pub fn new(query: &Query) -> Self {
        let keyword = lower(query.keyword.as_deref().unwrap_or_default());
        let action = [&query.file, &query.command].into_iter().flatten().flat_map(|text| words(text));
        Self { keyword: words(&keyword).map(str::to_string).collect(), action: action.flat_map(with_parts).collect() }
    }
}

pub fn keyword_matches(pattern: &str, query: &QueryWords) -> bool {
    let needle = tokenize(pattern);
    contains_run(&query.keyword, &needle) || contains_run(&query.action, &needle)
}

fn contains_run(text: &[String], run: &[String]) -> bool {
    !run.is_empty() && text.windows(run.len()).any(|part| part == run)
}

/// The word, then its parts when it has several: `useLeaveGuard` also gives `use leave guard`, and
/// `HTMLParser` gives `html parser`.
fn with_parts(word: &str) -> Vec<String> {
    let bytes = word.as_bytes();
    let starts_part = |at: &usize| {
        let after_lower = !bytes[at - 1].is_ascii_uppercase();
        let before_lower = bytes.get(at + 1).is_some_and(u8::is_ascii_lowercase);
        bytes[*at].is_ascii_uppercase() && (after_lower || before_lower)
    };
    let mut found = vec![word.to_ascii_lowercase()];
    let mut from = 0;
    for start in (1..bytes.len()).filter(starts_part) {
        found.push(word[from..start].to_ascii_lowercase());
        from = start;
    }
    if from > 0 {
        found.push(word[from..].to_ascii_lowercase());
    }
    found
}
