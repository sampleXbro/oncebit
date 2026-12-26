//! Changes to a lock folder. A lock passes on only when someone removes the exact
//! `owner-<token>` marker, which works once. Only whoever removed it may clear the folder, so
//! neither a release nor a takeover can delete a lock that another process has by now.
use super::state::{LockState, holder_path, holder_token, owner_path, owner_tokens, read_holder};
use crate::sys::env::random_id;
use crate::sys::fs::{self, IoFail, IoResult};
use crate::sys::retry::{rename_with_retry, retry_transient};

/// Claims the lock for `token`, described by the text `holder`; false when another process has
/// it or wins it.
pub fn try_acquire(lock: &str, token: &str, holder: &str) -> IoResult<bool> {
    match fs::make_dir(lock) {
        Err(fail) if fail.code == "EEXIST" => return Ok(false),
        made => made?,
    }
    let owner = owner_path(lock, token);
    match mark(lock, &owner, holder) {
        Ok(true) if fs::exists(&owner) => Ok(true),
        // The claim was taken for an abandoned one while this process stalled.
        Ok(true) => {
            clear(lock, &[token.to_string()]);
            Ok(false)
        }
        lost => {
            // Removes only what is empty.
            let _ = fs::remove_dir(&owner);
            let _ = fs::remove_dir(lock);
            lost.or_else(|fail| if passed_on(&fail) { Ok(false) } else { Err(fail) })
        }
    }
}

/// Whether a claim failed because its folder was removed or belongs to another process by now.
/// macOS answers `EINVAL` when the folder vanishes during the call.
fn passed_on(fail: &IoFail) -> bool {
    matches!(fail.code, "ENOENT" | "EEXIST" | "EINVAL")
}

/// Writes the marker and `holder.json`; false when another process is in the same folder.
fn mark(lock: &str, owner: &str, holder: &str) -> IoResult<bool> {
    fs::make_dir(owner)?;
    if owner_tokens(lock)?.is_none_or(|tokens| tokens.len() != 1) {
        return Ok(false);
    }
    let path = holder_path(lock);
    match fs::write_new(&path, holder) {
        Err(fail) if !passed_on(&fail) => {
            // Half written.
            let _ = fs::remove_all(&path);
            Err(fail)
        }
        written => written.map(|()| true),
    }
}

/// Removes a lock that was judged abandoned, unless it changed since.
pub fn evict(lock: &str, judged: &LockState) -> IoResult<()> {
    match judged {
        LockState::Held { token, .. } => evict_owners(lock, std::slice::from_ref(token)),
        LockState::Orphan { tokens, .. } if !tokens.is_empty() => evict_owners(lock, tokens),
        LockState::Orphan { raw, .. } => drop_unowned(lock, raw.as_deref()),
        LockState::Legacy { raw, .. } => drop_unowned(lock, Some(raw)),
        LockState::Gone | LockState::Young => Ok(()),
    }
}

/// Ends the holds of `tokens`; one that has the lock no longer is skipped.
pub fn evict_owners(lock: &str, tokens: &[String]) -> IoResult<()> {
    let mut removed = Vec::new();
    for token in tokens {
        match retry_transient(|| fs::remove_dir(&owner_path(lock, token))) {
            Ok(()) => removed.push(token.clone()),
            Err(fail) if fail.code == "ENOENT" => {}
            Err(fail) => return Err(fail),
        }
    }
    if !removed.is_empty() {
        clear(lock, &removed);
    }
    Ok(())
}

/// Clears the folder after the markers of `tokens` were removed. If the lock passed on
/// meanwhile, its `holder.json` names another token and its folder is not empty: both stay.
fn clear(lock: &str, tokens: &[String]) {
    let token = read_holder(lock).and_then(|raw| holder_token(&raw));
    if token.is_some_and(|token| tokens.contains(&token)) {
        let _ = fs::remove_all(&holder_path(lock));
    }
    let _ = fs::remove_dir(lock);
}

/// Removes a folder without owner markers. It is moved aside and checked again first: if it is
/// not the one that was judged, it goes back.
fn drop_unowned(lock: &str, judged: Option<&str>) -> IoResult<()> {
    let aside = format!("{lock}.{}.stale", random_id());
    match rename_with_retry(lock, &aside) {
        Err(fail) if fail.code == "ENOENT" => return Ok(()),
        moved => moved?,
    }
    let unowned = owner_tokens(&aside)?.is_some_and(|tokens| tokens.is_empty());
    let same = unowned && read_holder(&aside).as_deref() == judged;
    let removed = if same { fs::remove_all(&aside) } else { Ok(()) };
    if (!same || removed.is_err()) && fs::rename(&aside, lock).is_err() {
        // Another process has made a new lock by now, so whoever made this one has lost it.
        let _ = fs::remove_all(&aside);
    }
    removed
}
