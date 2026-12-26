//! Runs `git` and waits for it.
use super::command;
pub use super::command::Output as GitResult;
use std::process::Command;
use std::time::Duration;

pub fn run(cwd: &str, args: &[&str], timeout: Option<Duration>) -> GitResult {
    command::run(Command::new("git").args(args).current_dir(cwd), timeout)
}
