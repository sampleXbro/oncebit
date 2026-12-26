//! Command triggers. Their patterns come from a shared graph, so only the linear matcher runs
//! them: with a backtracking one a single bad pattern could hang every recall.
use crate::js::text;
use crate::lessons::linear::{LinearMatcher, compile_linear_matcher};
use std::sync::Arc;

/// Longer patterns are refused without a look at them.
const MAX_PATTERN_LENGTH: usize = 1000;

/// Whether recall can run the pattern. Capture drops others and validation reports them.
pub fn is_safe_regex_pattern(pattern: &str) -> bool {
    get_command_matcher(pattern).is_some()
}

/// The matcher for a command trigger; without one the trigger never matches.
pub fn get_command_matcher(pattern: &str) -> Option<Arc<LinearMatcher>> {
    if text::len(pattern) > MAX_PATTERN_LENGTH { None } else { compile_linear_matcher(pattern) }
}
