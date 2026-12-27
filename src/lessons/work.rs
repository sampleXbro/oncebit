//! Counts the costly steps of this thread. A test compares them with what a call may need: a limit on the time would depend
//! on the computer.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Work {
    pub logs_read: usize,
    pub logs_written: usize,
    pub rows_parsed: usize,
    pub graphs_read: usize,
    /// Rules that were split into words for the whole graph.
    pub rules_counted: usize,
    pub globs_parsed: usize,
}

thread_local! {
    static DONE: Cell<Work> = Cell::default();
}

pub(super) fn note(add: impl FnOnce(&mut Work)) {
    let mut work = DONE.get();
    add(&mut work);
    DONE.set(work);
}

/// What this thread did since the last call.
pub fn take() -> Work {
    DONE.take()
}
