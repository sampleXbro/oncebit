//! Access to files, processes and the environment. Paths are text with forward slashes.
pub mod command;
pub mod console;
pub mod contain;
pub mod env;
mod fail;
pub mod fs;
pub mod git;
pub mod git_files;
pub mod launcher;
pub mod lock;
pub mod path;
pub mod patient;
pub mod retry;
