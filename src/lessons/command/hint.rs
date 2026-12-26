//! The ready-to-paste trigger flag of a capture reminder, filled from what just failed.
use super::{CommandClass, command_class};
use crate::js::text::is_word;
use crate::js::unicode::{is_control, is_format};
use crate::lessons::glob::project::is_rooted;
use crate::lessons::matching::normalize::normalize_recall_file;

const FILE_PLACEHOLDER: &str = "<glob>";
const CMD_PLACEHOLDER: &str = "<regex matching the command>";

/// The flag for the failed file, else for the failed command.
pub fn trigger_hint(file: Option<&str>, command: Option<&str>, root: &str) -> String {
    match (file, command) {
        (None, Some(command)) => {
            let pattern = command_class(command).map(|class| class_pattern(&class));
            shell_flag("--trigger-cmd", pattern, CMD_PLACEHOLDER)
        }
        _ => shell_flag("--trigger-file", file.and_then(|file| project_path(file, root)), FILE_PLACEHOLDER),
    }
}

/// The value goes between single quotes, so text that could end them or hide a part of the
/// pasted line is left out.
fn shell_flag(name: &str, value: Option<String>, placeholder: &str) -> String {
    let safe = value.filter(|value| !value.contains(is_unsafe));
    format!("{name} '{}'", safe.as_deref().unwrap_or(placeholder))
}

fn is_unsafe(c: char) -> bool {
    matches!(c, '\'' | '\u{2028}' | '\u{2029}') || is_control(c) || is_format(c)
}

/// Relative to the project, because globs match such paths. `None` for a file outside it.
fn project_path(file: &str, root: &str) -> Option<String> {
    let path = normalize_recall_file(file, root, None);
    (!is_rooted(&path) && !path.starts_with("../")).then_some(path)
}

/// Matches the command that just failed, also with flags in front of its subcommand.
fn class_pattern(class: &CommandClass) -> String {
    match &class.subcommand {
        Some(subcommand) if class.gapped => format!("{}.*{}", bounded(&class.program), bounded(subcommand)),
        Some(subcommand) => bounded(&format!("{} {subcommand}", class.program)),
        None => bounded(&class.program),
    }
}

/// The text as a pattern for whole words: a bare `rm` would also match `pnpm run format`.
fn bounded(text: &str) -> String {
    let edge = |is_word: bool| if is_word { "\\b" } else { "" };
    let mut pattern = edge(text.starts_with(is_word)).to_string();
    for c in text.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern + edge(text.ends_with(is_word))
}
