//! Splits a shell command into words as a POSIX shell does, but keeps Windows paths whole.
use crate::js::text::is_space;

/// Besides white space, a backslash escapes only these. Before anything else it belongs to a
/// Windows path.
const ESCAPABLE: &str = "\"'`$\\;&|()<>*?[#~!{}";
/// What it escapes inside double quotes.
const QUOTED_ESCAPABLE: &str = "\"`$\\\n";

/// The words of each simple command, without quotes and comments. A command can be empty.
pub(super) fn simple_commands(text: &str) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let mut words = Vec::new();
    // `Some` while inside a word, which can be empty (`""`).
    let mut word: Option<String> = None;
    let mut quote = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some('"'), '\\') => {
                let escaped = chars.next_if(|next| QUOTED_ESCAPABLE.contains(*next));
                word.get_or_insert_default().push(escaped.unwrap_or(c));
            }
            (Some(_), _) => word.get_or_insert_default().push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None, '\\') => match chars.next_if(|next| is_space(*next) || ESCAPABLE.contains(*next)) {
                Some('\n') => {}
                escaped => word.get_or_insert_default().push(escaped.unwrap_or(c)),
            },
            (None, '#') if word.is_none() => while chars.next_if(|next| *next != '\n').is_some() {},
            (None, '\n' | ';' | '&' | '|' | '(' | ')') => {
                words.extend(word.take());
                commands.push(std::mem::take(&mut words));
            }
            (None, _) if is_space(c) => words.extend(word.take()),
            (None, _) => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    commands.push(words);
    commands
}
