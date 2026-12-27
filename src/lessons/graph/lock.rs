//! The lock around every write to the lessons graph, shared with AgentsMesh.
use super::dir_guard::assert_lessons_dir_inside_project;
use super::place::Place;
use crate::lessons::error::{LessonsError, Result};
use crate::sys::console;
use crate::sys::lock::{self, HeldLock, LockError, LockOptions};
use crate::sys::path::resolve;

const LESSONS_LOCK_FILENAME: &str = ".lessons.lock";

/// A lessons write takes milliseconds, so a lock older than a minute was abandoned. Many
/// captures can queue up: even with the shortest delays they wait longer than that minute.
const LESSONS_LOCK_OPTIONS: LockOptions = LockOptions {
    label: "lessons lock",
    retries: 500,
    retry_delay_ms: 25,
    max_retry_delay_ms: 250,
    stale_ms: 60_000,
    on_wait: &warn_waiting,
    wait_notice_ms: 2_000,
};

pub fn lessons_lock_path(root: &str) -> String {
    resolve(root, &format!("{}/{LESSONS_LOCK_FILENAME}", Place::of(root).folder()))
}

/// Takes the lock, waiting for other writers. `retries` limits the wait for callers that must
/// not take long.
pub fn acquire_lessons_lock(root: &str, retries: Option<usize>) -> Result<HeldLock> {
    assert_lessons_dir_inside_project(root)?;
    let retries = retries.unwrap_or(LESSONS_LOCK_OPTIONS.retries);
    Ok(lock::acquire(&lessons_lock_path(root), &LockOptions { retries, ..LESSONS_LOCK_OPTIONS })?)
}

fn warn_waiting(holder: &str) {
    console::warn(&format!(
        "Waiting for the lessons lock, held by {holder}; a lock older than {} s is taken over.",
        LESSONS_LOCK_OPTIONS.stale_ms / 1000
    ));
}

/// Call this right before saving: a process that was paused for long may have lost the lock to
/// a later writer, whose work it would overwrite.
pub fn assert_lock_held(lock: &HeldLock) -> Result<()> {
    if lock.is_held() {
        return Ok(());
    }
    Err(LessonsError::other(format!(
        "lost the lessons lock while writing (the process was paused longer than the {} s stale window?); \
         nothing was saved — retry the command",
        LESSONS_LOCK_OPTIONS.stale_ms / 1000
    )))
}

impl From<LockError> for LessonsError {
    fn from(error: LockError) -> Self {
        match error {
            LockError::Held(message) => Self::coded("AM_LOCK_ACQUISITION_FAILED", message),
            LockError::Io(fail) => fail.into(),
        }
    }
}
