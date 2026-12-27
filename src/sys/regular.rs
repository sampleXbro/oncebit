//! Reads a file that must be one of the project itself, not a link out of it, a device or a very large file.
use super::{fail::fail, retry::retry_transient};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

pub const MAX_BYTES: usize = 32 * 1024 * 1024;

pub fn read_regular(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err("expected a regular file, not a link or device".into());
    }
    let open = || File::open(path).map_err(|error| fail(&error, "open", "", None));
    // Another program can keep a file of Windows closed for a moment.
    let file = if cfg!(windows) { retry_transient(open) } else { open() }?;
    if !file.metadata()?.is_file() {
        return Err("expected regular file".into());
    }
    let mut text = String::new();
    file.take(MAX_BYTES as u64 + 1).read_to_string(&mut text)?;
    if text.len() > MAX_BYTES {
        return Err("input exceeds 32 MiB".into());
    }
    Ok(text)
}
