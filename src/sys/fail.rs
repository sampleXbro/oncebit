//! Failures of files with the texts Node.js users know: `EACCES: permission denied, open '/path'`.
use std::io::{self, ErrorKind};

#[derive(Clone, Debug, PartialEq)]
pub struct IoFail {
    /// The system code, such as `ENOENT`.
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for IoFail {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for IoFail {}

pub type IoResult<T> = Result<T, IoFail>;

/// The system code of a failure and its text.
pub fn describe(error: &io::Error) -> (&'static str, &'static str) {
    match error.kind() {
        ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        // Node.js has this code for every refusal of Windows (5).
        ErrorKind::PermissionDenied if error.raw_os_error() == Some(if cfg!(windows) { 5 } else { 1 }) => ("EPERM", "operation not permitted"),
        ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
        ErrorKind::AlreadyExists => ("EEXIST", "file already exists"),
        ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
        ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
        ErrorKind::DirectoryNotEmpty => ("ENOTEMPTY", "directory not empty"),
        ErrorKind::ReadOnlyFilesystem => ("EROFS", "read-only file system"),
        ErrorKind::StorageFull => ("ENOSPC", "no space left on device"),
        ErrorKind::ResourceBusy => ("EBUSY", "resource busy or locked"),
        _ if cfg!(windows) => match error.raw_os_error() {
            // Another process has the file open.
            Some(32 | 33) => ("EBUSY", "resource busy or locked"),
            // A name that no file can have.
            Some(123 | 161) => ("ENOENT", "no such file or directory"),
            _ => ("UNKNOWN", "unknown error"),
        },
        _ => match error.raw_os_error() {
            Some(22) => ("EINVAL", "invalid argument"),
            Some(40 | 62) => ("ELOOP", "too many symbolic links encountered"),
            Some(24) => ("EMFILE", "too many open files"),
            Some(36 | 63) => ("ENAMETOOLONG", "name too long"),
            _ => ("UNKNOWN", "unknown error"),
        },
    }
}

/// Describe a failed call. `target` is the second path of a rename.
pub fn fail(error: &io::Error, call: &str, path: &str, target: Option<&str>) -> IoFail {
    let (code, text) = describe(error);
    let end = target.map_or(String::new(), |to| format!(" -> '{to}'"));
    let place = if path.is_empty() { String::new() } else { format!(" '{path}'") };
    IoFail { code, message: format!("{code}: {text}, {call}{place}{end}") }
}
