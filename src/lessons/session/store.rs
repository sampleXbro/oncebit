//! The file that remembers which lessons a session was shown. It lives in the temp folder. It
//! only saves tokens, so no failure here ever reaches recall.
//!
//! Two forms: a list of ids, and `{"v":2,"lastAt":ms,"seen":{id: ms}}` for a session whose
//! entries expire.
use crate::lessons::graph::place;
use crate::js::{Json, Map, number::base36, parse_json, to_json};
use crate::sys::fs::{self, IoResult};
use crate::sys::path::join;
use crate::sys::{env, retry::is_transient};
use std::collections::HashSet;
use std::thread::sleep;
use std::time::{Duration, Instant};

const SEEN_DIR: &str = "oncebit-seen";
/// How long a write waits for another recall before it goes on without the lock.
const LOCK_WAIT: Duration = Duration::from_secs(2);
/// An older lock was left by a crash.
const LOCK_STALE_MS: i64 = 10_000;

/// A short, stable hash (djb2) in base 36.
pub fn short_hash(value: &str) -> String {
    let add = |hash: u32, unit: u16| hash.wrapping_mul(33).wrapping_add(unit.into());
    base36(value.encode_utf16().fold(5381, add).into())
}

/// Tells projects apart in the names of files in the temp folder, and the rules of a host from the usual ones.
pub fn root_hash(root: &str) -> String {
    let root = env::absolute(root);
    let folder = Some(place::folder()).filter(|folder| *folder != place::USUAL).map_or(String::new(), |folder| format!("/{folder}"));
    let root = root + &folder;
    short_hash(&if cfg!(windows) { root.replace('/', "\\") } else { root })
}

/// The file of a session. Projects that share a session id have separate files.
pub fn seen_store_path(id: &str, root: Option<&str>) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    // Every UTF-16 unit of another character becomes one `_`.
    let name = id.chars().flat_map(|c| std::iter::repeat_n(if safe(c) { c } else { '_' }, c.len_utf16()));
    let name: String = name.take(200).collect();
    let scope = root.map_or(String::new(), |root| format!("__{}", root_hash(root)));
    join(&env::temp_dir(), &format!("{SEEN_DIR}/{name}{scope}.json"))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredSeen {
    /// Each id once, in the order of the file.
    pub ids: Vec<String>,
    /// When each id was shown; `None` for the form without times.
    pub stamps: Option<Map<f64>>,
    /// The last recall of the session, even one that showed nothing.
    pub last_at: Option<f64>,
}

/// What to write: the form follows the data.
#[derive(Clone, Debug, PartialEq)]
pub enum SeenWrite {
    Ids(Vec<String>),
    Stamps(Map<f64>),
}

/// A file that is missing or cannot be read holds nothing.
pub fn read_seen_store(path: &str) -> StoredSeen {
    let stored = fs::read_text(path).ok().and_then(|text| parse_json(&text).ok());
    match stored {
        Some(Json::Arr(items)) => {
            let mut known = HashSet::new();
            let ids = items.iter().filter_map(Json::as_str).filter(|id| known.insert(*id));
            StoredSeen { ids: ids.map(str::to_string).collect(), ..StoredSeen::default() }
        }
        Some(stored) => stored.get("seen").and_then(stamps).map_or_else(StoredSeen::default, |stamps| StoredSeen {
            ids: stamps.keys().map(str::to_string).collect(),
            stamps: Some(stamps),
            last_at: stored.get("lastAt").and_then(Json::as_num),
        }),
        None => StoredSeen::default(),
    }
}

/// The entries with a number. A list counts as an object with its positions as keys.
fn stamps(seen: &Json) -> Option<Map<f64>> {
    let entries: Vec<(String, &Json)> = match seen {
        Json::Obj(map) => map.iter().map(|(id, at)| (id.to_string(), at)).collect(),
        Json::Arr(items) => items.iter().enumerate().map(|(i, at)| (i.to_string(), at)).collect(),
        _ => return None,
    };
    Some(entries.into_iter().filter_map(|(id, at)| Some((id, at.as_num()?))).collect())
}

/// Replaces the file; a failure leaves the old one.
pub fn write_seen_store(path: &str, data: &SeenWrite) {
    let body = match data {
        SeenWrite::Ids(ids) => Json::strings(ids),
        SeenWrite::Stamps(stamps) => Json::object([
            ("v", Some(Json::Num(2.0))),
            ("lastAt", Some(Json::Num(env::now_ms() as f64))),
            ("seen", Some(Json::Obj(stamps.iter().map(|(id, at)| (id, Json::Num(*at))).collect()))),
        ]),
    };
    let _ = fs::make_parent(path).and_then(|()| fs::replace_text(path, &to_json(&body)));
}

/// Forgets the session.
pub fn remove_seen_store(path: &str) {
    let _ = fs::remove_all(path);
}

/// Applies `update` to what is stored now, under a short lock: recalls that overlap add to
/// each other's ids. `update` returns `None` when there is nothing to write.
pub fn update_seen_store(path: &str, update: impl FnOnce(&StoredSeen) -> Option<SeenWrite>) {
    let lock = format!("{path}.lock");
    let locked = take_lock(&lock);
    if let Some(next) = update(&read_seen_store(path)) {
        write_seen_store(path, &next);
    }
    // It is empty, and a plain `rmdir` is the quick way for that.
    if locked && fs::remove_dir(&lock).is_err() {
        let _ = fs::remove_all(&lock);
    }
}

/// False when the lock stays busy; the caller goes on without it. A refusal of the system passes only on Windows, where it
/// means that another process is removing the folder. On Linux it is the folder of another user in `/tmp`.
fn take_lock(lock: &str) -> bool {
    let take = || -> IoResult<()> {
        fs::make_parent(lock)?;
        fs::make_dir(lock)
    };
    let started = Instant::now();
    loop {
        match take() {
            Ok(()) => return true,
            Err(fail) if fail.code != "EEXIST" && !(cfg!(windows) && is_transient(&fail)) => return false,
            Err(_) if started.elapsed() >= LOCK_WAIT => return false,
            Err(_) if fs::age_ms(lock).is_some_and(|age| age > LOCK_STALE_MS) => {
                let _ = fs::remove_all(lock);
            }
            Err(_) => sleep(Duration::from_millis(5)),
        }
    }
}
