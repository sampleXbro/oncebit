//! Bounded file reads and single-writer updates for standalone stores.
use super::Result;
use oncebit::{Index, Lesson};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAX_BYTES: usize = 32 * 1024 * 1024;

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

fn read_regular(path: &Path) -> Result<String> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err("expected a regular file, not a link or device".into());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() { return Err("expected regular file".into()); }
    let mut text = String::new();
    file.take(MAX_BYTES as u64 + 1).read_to_string(&mut text)?;
    if text.len() > MAX_BYTES { return Err("input exceeds 32 MiB".into()); }
    Ok(text)
}

pub(super) fn teach(path: &Path, rule: Lesson) -> Result<()> {
    if path.extension().and_then(|e| e.to_str()) != Some("oncebit") {
        return Err("teach requires a standalone .oncebit file".into());
    }
    let lock = path.with_extension("oncebit.lock");
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut tmp = options.open(&lock)
        .map_err(|e| format!("cannot acquire {}: {e}", lock.display()))?;
    let update = (|| -> Result<()> {
        let mut index = match fs::symlink_metadata(path) {
            Ok(meta) if meta.is_file() => {
                tmp.set_permissions(meta.permissions())?;
                load(path)?
            }
            Ok(_) => return Err("refusing to replace non-regular file".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Index::default(),
            Err(e) => return Err(e.into()),
        };
        index.teach(rule)?;
        let bytes = index.encode();
        if bytes.len() > MAX_BYTES { return Err("store exceeds 32 MiB".into()); }
        tmp.write_all(bytes.as_bytes())?;
        tmp.sync_all()?;
        drop(tmp);
        fs::rename(&lock, path)?;
        Ok(())
    })();
    if update.is_err() { let _ = fs::remove_file(lock); }
    update
}
