//! The folder of a project that holds its rules.
use crate::sys::{fs, path::join};

/// Relative to the project, like the two files in it.
pub const fn folder() -> &'static str {
    ".oncebit"
}

pub const fn graph() -> &'static str {
    ".oncebit/lessons.json"
}

pub const fn config() -> &'static str {
    ".oncebit/config.json"
}

/// Whether a project has rules or settings. The snapshot and the links of the exact index do not count.
pub fn is_used(root: &str) -> bool {
    fs::exists(&join(root, graph())) || fs::exists(&join(root, config()))
}
