//! Reading text files. The failures have the texts of Node.js.
use super::fs::{IoFail, IoResult, fail, is_dir, is_link};
use super::retry::retry_transient;
use std::fs;
use std::io::{self, ErrorKind, Read};

/// Node.js has no longer text, so no tool in JavaScript could read a larger file.
pub const MAX_TEXT_BYTES: u64 = 0x1fff_ffe7;

/// Reads the text of a file, but not through a link to a device: in a cloned project it may lead to one that never ends,
/// or to the terminal of the user.
pub fn read_text(path: &str) -> IoResult<String> {
    read_regular(path).map(lossy)
}

/// As `read_text`, but it fails for another encoding. Its letters would be lost when the text is written back.
pub fn read_utf8(path: &str) -> IoResult<String> {
    // UTF-16 without a mark is valid UTF-8 with a zero in each letter.
    String::from_utf8(read_regular(path)?).ok().filter(|text| !text.contains('\0')).ok_or_else(|| IoFail {
        code: "ERR_ENCODING",
        message: format!("the text of '{path}' is not UTF-8"),
    })
}

fn read_regular(path: &str) -> IoResult<Vec<u8>> {
    if is_link(path) && fs::metadata(path).is_ok_and(|meta| !meta.is_file() && !meta.is_dir()) {
        return Err(IoFail { code: "EINVAL", message: format!("EINVAL: not a regular file, open '{path}'") });
    }
    read_bytes(path)
}

fn lossy(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Reads text, also from a pipe. Bytes that are not UTF-8 become U+FFFD, as in Node.js.
pub fn read_any(path: &str) -> IoResult<String> {
    read_bytes(path).map(lossy)
}

fn read_bytes(path: &str) -> IoResult<Vec<u8>> {
    let explain = |e: io::Error| match e.kind() {
        // Windows does not even open a folder.
        ErrorKind::PermissionDenied if cfg!(windows) && is_dir(path) => fail(&ErrorKind::IsADirectory.into(), "read", "", None),
        ErrorKind::IsADirectory => fail(&e, "read", "", None),
        _ => fail(&e, "open", path, None),
    };
    let open = || fs::File::open(path).map_err(explain);
    // Another program can keep a file of Windows closed for a moment.
    let file = if cfg!(windows) { retry_transient(open) } else { open() }?;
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
    Ok(bytes)
}
