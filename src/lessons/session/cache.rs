//! Which lessons a session was already shown. Recall leaves them out, so each recall carries only what
//! is new. Without a session id nothing is remembered.
use super::store::{SeenWrite, StoredSeen, read_seen_store, remove_seen_store, seen_store_path, update_seen_store};
use super::window::{auto_session_candidates, is_idle_session, mark_shell_context, stamp_age_ms};
use crate::js::{Map, text};
use crate::lessons::logs::recall_log::session_id;
use crate::lessons::types::{Matched, SessionOptions};
use crate::sys::env::now_ms;
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct SessionDedup {
    pub session_id: String,
    /// The lessons to leave out now.
    pub seen: HashSet<String>,
    path: String,
    ttl_ms: Option<i64>,
    /// When a pause ended the session: entries that were stored before are gone.
    reset_at: Option<f64>,
}

/// `None` when nothing is to be remembered.
pub fn open_session_dedup(root: &str, options: SessionOptions) -> Option<SessionDedup> {
    if options.no_dedup {
        return None;
    }
    let named = options.id.map(text::trim).filter(|id| !id.is_empty()).map(str::to_string);
    let id = named.or_else(session_id)?;
    let path = seen_store_path(&id, Some(root));
    let stored = read_seen_store(&path);
    let idle = options.ttl_ms.is_some() && is_idle_session(stored.stamps.as_ref().map(Map::values), stored.last_at);
    Some(SessionDedup {
        session_id: id,
        seen: if idle { HashSet::new() } else { visible(stored, options.ttl_ms) },
        path,
        ttl_ms: options.ttl_ms,
        reset_at: idle.then(|| now_ms() as f64),
    })
}

/// With a time limit only entries with a fresh time count, and a store without times holds none.
fn visible(stored: StoredSeen, ttl_ms: Option<i64>) -> HashSet<String> {
    let Some(ttl) = ttl_ms else { return stored.ids.into_iter().collect() };
    let fresh = |at: f64| stamp_age_ms(at).is_some_and(|age| age <= ttl as f64);
    stored.stamps.into_iter().flatten().filter(|(_, at)| fresh(*at)).map(|(id, _)| id).collect()
}

/// Leave out what the session has seen. This runs before ranking, so new lessons fill the limits.
pub fn filter_unseen<'g>(dedup: &SessionDedup, matches: Vec<Matched<'g>>) -> Vec<Matched<'g>> {
    matches.into_iter().filter(|matched| !dedup.seen.contains(matched.id)).collect()
}

/// Remember what was really shown.
///
/// The form of the file stays as it was found: one session can have callers with and without a time
/// limit, and dropping the times would make every entry look expired to the first kind.
pub fn commit_seen(dedup: &SessionDedup, shown: &[String]) {
    update_seen_store(&dedup.path, |latest| {
        let ended = dedup.reset_at.is_some_and(|at| latest.last_at.unwrap_or(0.0) <= at);
        let nothing = StoredSeen::default();
        let stored = if ended { &nothing } else { latest };
        if shown.is_empty() {
            // Nothing new, but the session is alive; writing the file says so.
            return dedup.ttl_ms.and(stored.stamps.clone()).map(SeenWrite::Stamps);
        }
        if dedup.ttl_ms.is_none() && stored.stamps.is_none() {
            let mut ids = stored.ids.clone();
            for id in shown {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
            return (ids.len() > stored.ids.len()).then_some(SeenWrite::Ids(ids));
        }
        let now = now_ms() as f64;
        let alive = |at: f64| dedup.ttl_ms.is_none_or(|ttl| now - at <= ttl as f64);
        let old = stored.stamps.iter().flat_map(Map::iter).filter(|(_, at)| alive(**at)).map(|(id, at)| (id, *at));
        Some(SeenWrite::Stamps(old.chain(shown.iter().map(|id| (id.as_str(), now))).collect()))
    });
}

/// The model's context is gone, so what it was shown is gone too.
pub fn clear_seen(session_id: &str, root: &str) {
    remove_seen_store(&seen_store_path(session_id, Some(root)));
}

/// A host says that a session starts. Only `resume` brings the old context back; every other or
/// unknown source means it is gone. The agent's own recalls (`--session auto`, MCP) may use another id
/// than the host, resolved in another process, so every id they could have used is cleared too.
pub fn clear_seen_for_session_start(source: Option<&str>, session_id: Option<&str>, root: &str) {
    mark_shell_context(source, session_id);
    if source == Some("resume") {
        return;
    }
    if let Some(id) = session_id {
        clear_seen(id, root);
    }
    for id in auto_session_candidates(session_id) {
        clear_seen(&id, root);
    }
}
