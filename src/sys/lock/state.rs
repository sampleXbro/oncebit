//! What a lock folder says about its holder: `owner-<token>/` marks the one who has the lock
//! and `holder.json` describes it. A lock of an older program has only `holder.json`, without
//! a token.
use super::identity::{self, Process};
use crate::host::NAME;
use crate::js::{Json, number::num, parse_json, to_json};
use crate::sys::env::{self, host_name, now_ms};
use crate::sys::fs::{self, IoFail, IoResult};

const HOLDER_FILE: &str = "holder.json";
const OWNER_PREFIX: &str = "owner-";
/// A younger folder without a complete owner is being made or removed right now.
const YOUNG_LOCK_GRACE_MS: i64 = 2_000;
/// Work under a lock is short, so only an older holder can have lost its pid to another process.
const PID_REUSE_PROBE_AFTER_MS: f64 = 2_000.0;
/// Hosts that share a lock may differ a little in time. A lock from further ahead has no
/// running holder.
const CLOCK_SKEW_TOLERANCE_MS: i64 = 5 * 60 * 1000;

/// The content of `holder.json`. Numbers are kept as JavaScript has them.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder {
    pub pid: f64,
    /// Milliseconds since 1970.
    pub started: f64,
    pub hostname: Option<String>,
    pub token: Option<String>,
    /// The start identity of `pid`.
    pub proc_start: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LockState {
    Gone,
    /// Being made or removed.
    Young,
    Held { token: String, holder: Holder },
    /// From a version without owner markers.
    Legacy { holder: Holder, raw: String },
    /// Left behind while being made or removed.
    Orphan { tokens: Vec<String>, raw: Option<String> },
}

impl Holder {
    /// This process, taking a lock now.
    pub fn this_process(token: &str) -> Self {
        Self {
            pid: f64::from(env::pid()),
            started: now_ms() as f64,
            hostname: Some(host_name().to_string()),
            token: Some(token.to_string()),
            proc_start: identity::self_identity().map(str::to_string),
        }
    }

    pub fn to_json(&self) -> String {
        let text = |value: &Option<String>| value.as_deref().map(Json::from);
        to_json(&Json::object([
            ("pid", Some(Json::Num(self.pid))),
            ("started", Some(Json::Num(self.started))),
            ("hostname", text(&self.hostname)),
            ("token", text(&self.token)),
            ("procStart", text(&self.proc_start)),
        ]))
    }

    fn parse(raw: &str) -> Option<Self> {
        let value = parse_json(raw).ok()?;
        let number = |key: &str| value.get(key).and_then(Json::as_num);
        // A field of another type spoils the whole record.
        let text = |key: &str| match value.get(key) {
            None => Some(None),
            Some(Json::Str(text)) => Some(Some(text.clone())),
            Some(_) => None,
        };
        Some(Self {
            pid: number("pid")?,
            started: number("started")?,
            hostname: text("hostname")?,
            token: text("token")?,
            proc_start: text("procStart")?,
        })
    }

    /// Whether the lock may be taken over: the holder is dead, lost its pid to another process,
    /// is older than `stale_ms` or started in the future.
    pub fn is_stale(&self, stale_ms: i64) -> bool {
        let age = now_ms() as f64 - self.started;
        if age > stale_ms as f64 || age < -CLOCK_SKEW_TOLERANCE_MS as f64 {
            return true;
        }
        if self.hostname.as_deref().is_some_and(|name| !name.is_empty() && name != host_name()) {
            return false;
        }
        if self.is_from_other_side(cfg!(windows), env::is_wsl()) {
            return false;
        }
        match (identity::look_up(self.pid), &self.proc_start) {
            (Process::Gone, _) => true,
            (Process::Running(Some(now)), Some(recorded)) => age >= PID_REUSE_PROBE_AFTER_MS && now != *recorded,
            (Process::Running(_), _) => false,
        }
    }

    /// Windows and the Linux inside it (WSL) share the host name, but not their process numbers. Only Linux writes down when
    /// a process started.
    pub fn is_from_other_side(&self, windows: bool, wsl: bool) -> bool {
        if windows { self.proc_start.is_some() } else { wsl && self.proc_start.is_none() }
    }
}

impl LockState {
    /// Who has the lock, for messages.
    pub fn holder_text(&self) -> String {
        let (Self::Held { holder, .. } | Self::Legacy { holder, .. }) = self else {
            return "unknown (unreadable lock metadata)".into();
        };
        let host = holder.hostname.as_deref().filter(|name| !name.is_empty());
        let host = host.map_or(String::new(), |name| format!("{name}:"));
        let running = (now_ms() as f64 - holder.started).max(0.0);
        format!("{host}pid {} (running {}ms)", num(holder.pid), num(running))
    }
}

pub fn owner_path(lock: &str, token: &str) -> String {
    format!("{lock}/{OWNER_PREFIX}{token}")
}

pub fn holder_path(lock: &str) -> String {
    format!("{lock}/{HOLDER_FILE}")
}

/// The tokens of the owner markers, or `None` when there is no such folder.
pub fn owner_tokens(lock: &str) -> IoResult<Option<Vec<String>>> {
    match fs::list_dir(lock) {
        Ok(names) => {
            Ok(Some(names.iter().filter_map(|name| name.strip_prefix(OWNER_PREFIX)).map(str::to_string).collect()))
        }
        Err(fail) if fail.code == "ENOENT" => Ok(None),
        Err(fail) if fail.code == "ENOTDIR" => Err(IoFail {
            message: format!(
                "{lock} is a file, but {NAME} keeps its lock there as a folder. \
                 Delete it and run the command again."
            ),
            ..fail
        }),
        Err(fail) => Err(fail),
    }
}

pub fn read_holder(lock: &str) -> Option<String> {
    fs::read_text(&holder_path(lock)).ok()
}

/// The owner token recorded in the text of `holder.json`.
pub fn holder_token(raw: &str) -> Option<String> {
    Holder::parse(raw)?.token
}

pub fn inspect(lock: &str) -> IoResult<LockState> {
    let Some(tokens) = owner_tokens(lock)? else { return Ok(LockState::Gone) };
    let raw = read_holder(lock);
    let holder = raw.as_deref().and_then(Holder::parse);
    Ok(match (tokens.as_slice(), holder, raw) {
        ([only], Some(holder), _) if holder.token.as_ref() == Some(only) => {
            LockState::Held { token: only.clone(), holder }
        }
        ([], Some(holder), Some(raw)) if holder.token.is_none() => LockState::Legacy { holder, raw },
        (_, _, raw) => match fs::age_ms(lock) {
            None => LockState::Gone,
            Some(age) if (-CLOCK_SKEW_TOLERANCE_MS..YOUNG_LOCK_GRACE_MS).contains(&age) => LockState::Young,
            Some(_) => LockState::Orphan { tokens, raw },
        },
    })
}
