//! The key that ties an outcome to the action it is about. A delivered lesson and a later
//! failure of the same action must share it, so it never holds the arguments of a
//! command or an error.
use super::{CommandClass, command_class};
use crate::lessons::matching::normalize::normalize_recall_file;

/// `git commit -m 'wip'` → `git commit`. Empty when the command runs no program.
pub fn normalize_command(command: &str) -> String {
    match command_class(command) {
        Some(CommandClass { program, subcommand: Some(subcommand), .. }) => format!("{program} {subcommand}"),
        Some(CommandClass { program, .. }) => program,
        None => String::new(),
    }
}

/// `file:…`, else `cmd:…`, else `none`: a file says more than a command. An empty text counts
/// as missing.
pub fn context_key(file: Option<&str>, command: Option<&str>, root: &str) -> String {
    if let Some(file) = file.filter(|file| !file.is_empty()) {
        return format!("file:{}", normalize_recall_file(file, root, None));
    }
    match command.filter(|command| !command.is_empty()) {
        Some(command) => format!("cmd:{}", normalize_command(command)),
        None => "none".to_string(),
    }
}
