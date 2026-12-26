//! A lock between processes, shared with AgentsMesh. It is a folder, because only one process
//! can create it.
//!
//! The lock of a dead process is taken over at once, and any lock after `stale_ms`: its holder
//! may hang or run on another machine. A holder that lost its lock this way sees it in
//! [`HeldLock::is_held`]. Nothing cleans up when a process is killed: the next one does.
pub mod identity;
pub mod ops;
pub mod state;

use super::env;
use super::fs::{self, IoFail, IoResult};
use super::path::dirname;
use super::retry::is_transient;
use state::{Holder, LockState};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Tries in a row that need no wait, because the lock was just gone or taken over.
const MAX_IMMEDIATE_RETRIES: usize = 100;
/// Short Windows failures in a row before one counts as real.
const MAX_TRANSIENT_ERRORS: usize = 5;

#[derive(Clone, Copy)]
pub struct LockOptions<'a> {
    /// Names the lock in messages, such as `lessons lock`.
    pub label: &'a str,
    /// How many times to wait before giving up.
    pub retries: usize,
    pub retry_delay_ms: u64,
    /// The delay doubles up to this one.
    pub max_retry_delay_ms: u64,
    /// An older lock is taken over even when its holder still runs.
    pub stale_ms: i64,
    /// Called once, with the holder, when the wait has lasted `wait_notice_ms`.
    pub on_wait: &'a dyn Fn(&str),
    pub wait_notice_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LockError {
    /// Another process kept the lock for the whole wait. The text says which one.
    Held(String),
    Io(IoFail),
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Held(message) => f.write_str(message),
            Self::Io(fail) => fail.fmt(f),
        }
    }
}

impl std::error::Error for LockError {}

impl From<IoFail> for LockError {
    fn from(fail: IoFail) -> Self {
        Self::Io(fail)
    }
}

/// A lock this process has until the value is dropped.
#[derive(Debug)]
#[must_use = "dropping it gives the lock back"]
pub struct HeldLock {
    path: String,
    token: String,
}

impl HeldLock {
    /// False once another process took the lock over. Check it right before a write.
    pub fn is_held(&self) -> bool {
        fs::exists(&state::owner_path(&self.path, &self.token))
    }

    /// Gives the lock back, as dropping it does.
    pub fn release(self) {}
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        let _ = ops::evict_owners(&self.path, std::slice::from_ref(&self.token));
    }
}

/// Takes the lock at `path`, waiting for its holder if there is one.
pub fn acquire(path: &str, options: &LockOptions) -> Result<HeldLock, LockError> {
    fs::make_dirs_in_steps(&dirname(path))?;
    let waiting_since = Instant::now();
    let (mut waits, mut immediate, mut transient) = (0, 0, 0);
    let mut noticed = false;
    loop {
        let state = match claim(path) {
            Ok(Ok(lock)) => return Ok(lock),
            Ok(Err(state)) => state,
            Err(fail) => {
                transient += 1;
                if !is_transient(&fail) || transient >= MAX_TRANSIENT_ERRORS {
                    return Err(fail.into());
                }
                pause(transient, options);
                continue;
            }
        };
        transient = 0;
        if immediate < MAX_IMMEDIATE_RETRIES && free_now(path, &state, options.stale_ms)? {
            immediate += 1;
            continue;
        }
        if waits >= options.retries {
            return Err(LockError::Held(held_message(path, options.label, &state)));
        }
        waits += 1;
        immediate = 0;
        if !noticed && waiting_since.elapsed() >= Duration::from_millis(options.wait_notice_ms) {
            noticed = true;
            (options.on_wait)(&state.holder_text());
        }
        pause(waits, options);
    }
}

/// The lock, or what is in its way.
fn claim(path: &str) -> IoResult<Result<HeldLock, LockState>> {
    let token = env::random_id();
    let holder = Holder::this_process(&token).to_json();
    if ops::try_acquire(path, &token, &holder)? {
        return Ok(Ok(HeldLock { path: path.to_string(), token }));
    }
    state::inspect(path).map(Err)
}

/// True when the lock is gone or was just taken away from its holder.
fn free_now(path: &str, state: &LockState, stale_ms: i64) -> IoResult<bool> {
    let abandoned = match state {
        LockState::Gone => return Ok(true),
        LockState::Young => false,
        LockState::Orphan { .. } => true,
        LockState::Held { holder, .. } | LockState::Legacy { holder, .. } => holder.is_stale(stale_ms),
    };
    if abandoned {
        ops::evict(path, state)?;
    }
    Ok(abandoned)
}

fn held_message(path: &str, label: &str, state: &LockState) -> String {
    format!(
        "Could not acquire {label} at {path}: currently held by {}. Wait for the other process to finish, \
         or remove {path} manually if you are sure no agentsmesh process is running.",
        state.holder_text()
    )
}

fn pause(attempt: usize, options: &LockOptions) {
    // 53 bits fill the digits of a float.
    let random = (env::random() >> 11) as f64 / (1u64 << 53) as f64;
    sleep(Duration::from_micros((retry_delay_ms(attempt, options, random) * 1000.0) as u64));
}

/// The wait before retry `attempt`, counted from 1. `random`, from 0 to 1, spreads it over the
/// upper half of its window, so waiting processes do not come back all at once.
pub fn retry_delay_ms(attempt: usize, options: &LockOptions, random: f64) -> f64 {
    let base = options.retry_delay_ms as f64;
    let cap = base.max(options.max_retry_delay_ms as f64);
    let doublings = i32::try_from(attempt.saturating_sub(1)).unwrap_or(i32::MAX);
    (base * 2f64.powi(doublings)).min(cap) * (0.5 + random * 0.5)
}
