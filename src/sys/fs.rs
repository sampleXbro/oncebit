//! File access. Its failures have the texts of Node.js.
use super::env::{now_ms, pid};
pub use super::fail::{IoFail, IoResult, describe, fail};
use super::path::{dirname, from_system};
use super::retry::retry_transient;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};

/// Node.js has no longer text, so AgentsMesh cannot use a larger file either.
pub const MAX_TEXT_BYTES: u64 = 0x1fff_ffe7;

/// Reads the text of a file, but not through a link to a device: in a cloned project it may lead to one that never ends,
/// or to the terminal of the user.
pub fn read_text(path: &str) -> IoResult<String> {
    if is_link(path) && fs::metadata(path).is_ok_and(|meta| !meta.is_file() && !meta.is_dir()) {
        return Err(IoFail { code: "EINVAL", message: format!("EINVAL: not a regular file, open '{path}'") });
    }
    read_any(path)
}

/// Reads text, also from a pipe. Bytes that are not UTF-8 become U+FFFD, as in Node.js.
pub fn read_any(path: &str) -> IoResult<String> {
    let explain = |e: io::Error| match e.kind() {
        ErrorKind::IsADirectory => fail(&e, "read", "", None),
        _ => fail(&e, "open", path, None),
    };
    let file = fs::File::open(path).map_err(explain)?;
    let size = file.metadata().map_or(0, |meta| meta.len());
    let mut bytes = Vec::new();
    if size <= MAX_TEXT_BYTES {
        // A pipe has no size.
        file.take(MAX_TEXT_BYTES + 1).read_to_end(&mut bytes).map_err(explain)?;
    }
    if size.max(bytes.len() as u64) > MAX_TEXT_BYTES {
        let message = "Cannot create a string longer than 0x1fffffe8 characters".into();
        return Err(IoFail { code: "ERR_STRING_TOO_LONG", message });
    }
    Ok(String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

pub fn write_text(path: &str, text: &str) -> IoResult<()> {
    fs::write(path, text).map_err(|e| fail(&e, "open", path, None))
}

/// Creates the file; an existing one is an `EEXIST` failure.
pub fn write_new(path: &str, text: &str) -> IoResult<()> {
    let file = fs::OpenOptions::new().write(true).create_new(true).open(path);
    file.and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| fail(&e, "open", path, None))
}

pub fn append_text(path: &str, text: &str) -> IoResult<()> {
    let file = fs::OpenOptions::new().append(true).create(true).open(path);
    file.and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| fail(&e, "open", path, None))
}

/// The temporary name AgentsMesh uses too, so either program sweeps leftovers of both.
pub fn temp_name(path: &str) -> String {
    format!("{path}.{}.tmp", pid())
}

pub fn exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}

pub fn is_dir(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_dir())
}

pub fn is_link(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink())
}

/// The access rights of a file, or `None` when it cannot be read.
pub fn mode(path: &str) -> Option<fs::Permissions> {
    fs::metadata(path).ok().map(|meta| meta.permissions())
}

pub fn set_mode(path: &str, mode: fs::Permissions) -> IoResult<()> {
    fs::set_permissions(path, mode).map_err(|e| fail(&e, "chmod", path, None))
}

pub fn is_writable(path: &str) -> bool {
    match fs::metadata(path) {
        // Opening a pipe waits for a reader, maybe forever.
        Ok(meta) if !meta.is_file() => !meta.permissions().readonly(),
        _ => fs::OpenOptions::new().append(true).open(path).is_ok(),
    }
}

/// Creates one folder; an existing one is an `EEXIST` failure.
pub fn make_dir(path: &str) -> IoResult<()> {
    fs::create_dir(path).map_err(|e| fail(&e, "mkdir", path, None))
}

/// Creates a folder and those above it.
pub fn make_dirs(path: &str) -> IoResult<()> {
    fs::create_dir_all(path).map_err(|e| {
        let dangling_link = e.kind() == ErrorKind::AlreadyExists && !exists(path);
        fail(&if dangling_link { ErrorKind::NotFound.into() } else { e }, "mkdir", path, None)
    })
}

/// As `make_dirs`, but a failure names the first folder that could not be made. This is the
/// difference between `mkdir` and `mkdirSync`.
pub fn make_dirs_in_steps(path: &str) -> IoResult<()> {
    let parent = dirname(path);
    let made = match make_dir(path) {
        Err(fail) if fail.code == "ENOENT" && parent != path => make_dirs_in_steps(&parent).and_then(|()| make_dir(path)),
        made => made,
    };
    made.or_else(|fail| if is_dir(path) { Ok(()) } else { Err(fail) })
}

pub fn make_parent(path: &str) -> IoResult<()> {
    make_dirs(&dirname(path))
}

pub fn rename(from: &str, to: &str) -> IoResult<()> {
    fs::rename(from, to).map_err(|e| fail(&e, "rename", from, Some(to)))
}

/// Writes the file that will replace `path` and returns its name. What had this name before is a leftover, or a link
/// that someone put there to be followed.
pub fn write_beside(path: &str, text: &str) -> IoResult<String> {
    let temp = temp_name(path);
    let _ = fs::remove_file(&temp);
    write_new(&temp, text)?;
    Ok(temp)
}

/// Writes a file beside `path` and moves it into place, so no reader sees half of it.
pub fn replace_text(path: &str, text: &str) -> IoResult<()> {
    let temp = write_beside(path, text)?;
    retry_transient(|| rename(&temp, path))
}

/// `realpathSync`
pub fn real_path(path: &str) -> IoResult<String> {
    let real = fs::canonicalize(path).map_err(|e| fail(&e, "lstat", path, None))?;
    let text = from_system(real);
    Ok(match text.strip_prefix("//?/") {
        // A shared folder of the network.
        Some(real) if real.starts_with("UNC/") => format!("/{}", &real[3..]),
        Some(real) => real.to_string(),
        None => text,
    })
}

/// Removes an empty folder.
pub fn remove_dir(path: &str) -> IoResult<()> {
    fs::remove_dir(path).map_err(|e| fail(&e, "rmdir", path, None))
}

/// `rmSync`: removes a file or a whole folder; a missing one is fine. What cannot be removed does not keep the rest.
pub fn remove_all(path: &str) -> IoResult<()> {
    let removed = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path).or_else(|_| {
            for name in list_dir(path).unwrap_or_default() {
                let _ = remove_all(&format!("{path}/{name}"));
            }
            fs::remove_dir(path)
        }),
        Ok(_) => fs::remove_file(path),
        Err(e) => Err(e),
    };
    match removed {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            let (code, text) = describe(&e);
            let (first, rest) = text.split_at(1);
            Err(IoFail { code, message: format!("{code}, {}{rest}: '{path}'", first.to_uppercase()) })
        }
        _ => Ok(()),
    }
}

/// Names in a folder, sorted, so results do not depend on the file system.
pub fn list_dir(path: &str) -> IoResult<Vec<String>> {
    let entries = fs::read_dir(path).map_err(|e| fail(&e, "scandir", path, None))?;
    let mut names: Vec<String> = entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    Ok(names)
}

/// Milliseconds since the last change, or `None` when the path cannot be read.
pub fn age_ms(path: &str) -> Option<i64> {
    let changed = fs::metadata(path).ok()?.modified().ok()?;
    let since = changed.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(now_ms() - since.as_millis() as i64)
}
