//! Compiled patterns, because one recall runs every pattern several times.
use super::{compile::compile_nfa, nfa::LinearMatcher, parse::parse_regex};
use std::collections::HashMap;
use std::sync::Arc;

/// How many states all patterns may have together. A real graph has a few thousand; one made to fill the memory
/// is compiled again and again instead.
pub const MAX_STATES: usize = 300_000;

#[derive(Default)]
pub struct Cache {
    known: HashMap<String, Option<Arc<LinearMatcher>>>,
    states: usize,
}

impl Cache {
    pub fn matcher(&mut self, pattern: &str) -> Option<Arc<LinearMatcher>> {
        if let Some(known) = self.known.get(pattern) {
            return known.clone();
        }
        let matcher = parse_regex(pattern).and_then(|parsed| compile_nfa(&parsed)).map(Arc::new);
        // A pattern that is refused takes room too.
        let states = matcher.as_ref().map_or(1, |matcher| matcher.states.len());
        if self.states + states > MAX_STATES {
            *self = Self::default();
        }
        self.states += states;
        self.known.insert(pattern.to_string(), matcher.clone());
        matcher
    }

    pub fn states(&self) -> usize {
        self.states
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }
}
