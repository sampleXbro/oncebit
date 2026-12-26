//! Removes what a crashed writer left in the lessons folder: a temporary file
//! (`<name>.<pid>.tmp`) or a lock set aside for a check (`<lock>.<id>.stale`).
use super::paths::lessons_paths;
use crate::js::Regex;
use crate::sys::fs;
use std::sync::LazyLock;

static LEFTOVER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(?:\d+\.tmp|[\w-]+\.stale)$", ""));

/// A younger entry may belong to a writer that still runs.
const LEFTOVER_AGE_MS: i64 = 60_000;

/// Every graph write calls this. A leftover that cannot be removed never stops the write.
pub fn sweep_leftovers(root: &str) {
    let dir = lessons_paths(root).base;
    for name in fs::list_dir(&dir).unwrap_or_default() {
        let path = format!("{dir}/{name}");
        if LEFTOVER.is_match(&name) && fs::age_ms(&path).is_some_and(|age| age > LEFTOVER_AGE_MS) {
            let _ = fs::remove_all(&path);
        }
    }
}
