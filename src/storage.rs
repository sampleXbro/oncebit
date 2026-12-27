//! Bounded file reads and single-writer updates for standalone stores.
use super::Result;
use oncebit::sys::lock::{self, LockOptions};
use oncebit::sys::path::{dirname, from_system};
use oncebit::sys::{fs as sys, regular::{MAX_BYTES, read_regular}, retry::retry_transient};
use oncebit::{Index, Lesson};
use std::fs::{self, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The store of this checkout: the nearest one at or above `here`, else a new one at the top of the
/// checkout, because targets are repository-relative. Outside a checkout only `here` counts.
pub(super) fn default_store(here: &Path) -> PathBuf {
    const NAME: &str = "lessons.oncebit";
    let top = here.ancestors().find(|dir| dir.join(".git").exists()).unwrap_or(here);
    let mut inside = here.ancestors().take_while(|dir| dir.starts_with(top));
    inside.find(|dir| dir.join(NAME).exists()).unwrap_or(top).join(NAME)
}

pub(super) fn load(path: &Path) -> Result<Index> {
    Ok(Index::parse(&read(path)?)?)
}

pub(super) fn read(path: &Path) -> Result<String> {
    read_regular(path).map_err(|e| format!("cannot read {}: {e}", path.display()).into())
}

const LOCK: LockOptions = LockOptions {
    label: "the lock",
    retries: 500,
    retry_delay_ms: 25,
    max_retry_delay_ms: 250,
    stale_ms: 60_000,
    on_wait: &|_| {},
    wait_notice_ms: 0,
};

pub(super) fn teach(path: &Path, rule: Lesson) -> Result<()> {
    if path.extension().and_then(|e| e.to_str()) != Some("oncebit") {
        return Err("the name of a store must end in .oncebit".into());
    }
    let store = from_system(path);
    // The lock makes missing folders. A typing mistake must not.
    if !sys::is_dir(&dirname(&store)) {
        return Err(format!("cannot write {store}: its folder does not exist").into());
    }
    if standing(path)?.is_some() && !sys::is_writable(&store) {
        return Err(format!("{store} is read-only, so nothing was saved").into());
    }
    let lock = format!("{store}.lock");
    if fs::symlink_metadata(&lock).is_ok_and(|meta| !meta.is_dir()) {
        return Err(format!(
            "cannot acquire the lock: {lock} is a file, as older versions made it. Delete it when no `oncebit index add` is running"
        ).into());
    }
    let held = lock::acquire(&lock, &LOCK)
        .map_err(|e| e.to_string().replace("no agentsmesh process", "no oncebit process"))?;
    let standing = standing(path)?;
    let mut index = if standing.is_some() { load(path)? } else { Index::default() };
    index.teach(rule)?;
    let bytes = index.encode();
    if bytes.len() > MAX_BYTES { return Err("store exceeds 32 MiB".into()); }
    let tmp = format!("{store}.tmp");
    let saved = write_synced(&tmp, &bytes, standing).and_then(|()| {
        if !held.is_held() { return Err("another process took the lock over, so nothing was saved; try again".into()); }
        Ok(retry_transient(|| sys::rename(&tmp, &store))?)
    });
    if saved.is_err() { let _ = fs::remove_file(tmp); }
    saved
}

/// The rights of the store, or `None` when there is none yet.
fn standing(path: &Path) -> Result<Option<Permissions>> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some(meta.permissions())),
        Ok(_) => Err("refusing to replace non-regular file".into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn write_synced(path: &str, text: &str, rights: Option<Permissions>) -> Result<()> {
    // Left by a crash.
    let _ = fs::remove_file(path);
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    if let Some(rights) = rights { file.set_permissions(rights)?; }
    file.write_all(text.as_bytes())?;
    Ok(file.sync_all()?)
}
