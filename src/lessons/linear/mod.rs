//! A regular expression matcher that never backtracks, for patterns stored in a graph.
pub mod ast;
pub mod cache;
pub mod compile;
pub mod helpers;
pub mod nfa;
pub mod parse;
pub mod shortest;
pub mod units;

pub use nfa::LinearMatcher;

use cache::Cache;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

/// The matcher for a pattern. `None` when the syntax is broken, needs look-around or back
/// references, or takes too many states: such a pattern never matches.
pub fn compile_linear_matcher(pattern: &str) -> Option<Arc<LinearMatcher>> {
    CACHE.lock().unwrap_or_else(PoisonError::into_inner).matcher(pattern)
}
