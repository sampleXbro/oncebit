//! Repeats file calls that Windows refuses for a moment, while another process has the path
//! open or is removing it.
use super::fs::{IoFail, IoResult, rename};
use std::thread::sleep;
use std::time::Duration;

/// Whether the same call may work a moment later.
pub fn is_transient(fail: &IoFail) -> bool {
    matches!(fail.code, "EPERM" | "EACCES" | "EBUSY")
}

pub fn retry_transient<T>(call: impl FnMut() -> IoResult<T>) -> IoResult<T> {
    retry(is_transient, 25, call)
}

/// Renames a folder that was just written, which Windows can lock for longer.
pub fn rename_with_retry(from: &str, to: &str) -> IoResult<()> {
    let locked = |fail: &IoFail| is_transient(fail) || matches!(fail.code, "ENOTEMPTY" | "EEXIST");
    retry(locked, 50, || rename(from, to))
}

/// Up to five attempts while `again` holds for the failure; the pause doubles each time.
fn retry<T>(again: impl Fn(&IoFail) -> bool, pause_ms: u64, mut call: impl FnMut() -> IoResult<T>) -> IoResult<T> {
    for attempt in 0..4 {
        match call() {
            Err(fail) if again(&fail) => sleep(Duration::from_millis(pause_ms << attempt)),
            result => return result,
        }
    }
    call()
}
