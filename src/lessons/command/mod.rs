//! What a shell command does: the program it really runs and its subcommand. Outcomes and
//! command triggers bind to this class, so it leaves out everything that varies between runs.
pub mod context_key;
pub mod hint;
mod pathspec;
mod shell_words;
pub mod staging;
pub mod wrappers;

use crate::js::text::{is_space, is_word};
use crate::lessons::text::secret::{looks_secret, mask_secrets};
use wrappers::{is_usable_program, skip_flags, unwrap_words};

#[derive(Clone, Debug, PartialEq)]
pub struct CommandClass {
    pub program: String,
    pub subcommand: Option<String>,
    /// Flags stood between the program and the subcommand (`git -C x commit`).
    pub gapped: bool,
}

const GIT_VALUE_FLAGS: &[&str] =
    &["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--super-prefix", "--config-env"];
const KUBECTL_VALUE_FLAGS: &[&str] = &[
    "-n", "--namespace", "--context", "--kubeconfig", "--cluster", "-s", "--server", "--user", "--username",
    "--password", "--token",
];

/// Global flags that take a value, for programs whose first plain word is a subcommand.
/// With any other program a word behind a flag is an argument (`rm -rf build`).
const GLOBAL_VALUE_FLAGS: [(&str, &[&str]); 12] = [
    ("git", GIT_VALUE_FLAGS),
    ("npm", &["--prefix", "-w", "--workspace", "--userconfig", "--cache", "--loglevel"]),
    ("pnpm", &["-C", "--dir", "-F", "--filter", "--loglevel", "--reporter"]),
    ("yarn", &["--cwd"]),
    ("npx", &["-p", "--package", "-c", "--call"]),
    ("bun", &["--cwd", "--config"]),
    ("bunx", &["-p", "--package"]),
    ("make", &["-C", "--directory", "-f", "--file", "--makefile", "-I", "--include-dir"]),
    ("docker", &["-H", "--host", "--context", "-c", "--config", "-l", "--log-level"]),
    ("kubectl", KUBECTL_VALUE_FLAGS),
    ("cargo", &["-C", "--config", "-Z", "--color"]),
    ("go", &["-C"]),
];

/// Programs that only move around: a failed `cd` is no action to guard.
const NAVIGATION: [&str; 3] = ["cd", "pushd", "popd"];
/// Programs that only set up the shell. They count when nothing else runs.
const SHELL_SETUP: [&str; 11] = ["export", "set", "unset", "source", ".", "[", "[[", "test", "true", "false", ":"];
/// Shell words that stand in front of a command.
const SHELL_PREFIX: [&str; 8] = ["if", "then", "else", "elif", "do", "while", "until", "!"];
/// Shell words that start or end a block and run nothing.
const BLOCK_SYNTAX: [&str; 7] = ["for", "case", "select", "function", "done", "fi", "esac"];

/// Their words are text, not a subcommand: `echo password:x` gives a value away.
const PRINTS_TEXT: [&str; 2] = ["echo", "printf"];

/// A `#` behind one of these starts a comment.
const WORD_END: &[u8] = b" \t\r\n;&|()";

const SEPARATORS: [&[u8]; 6] = [b"&&", b"||", b"|&", b";", b"|", b"\n"];

/// The class of the first part that runs a real program, else of the first setup step.
pub fn command_class(command: &str) -> Option<CommandClass> {
    let command = command.replace("\\\r\n", " ").replace("\\\n", " ");
    let mut setup = None;
    for class in split_segments(&command).into_iter().filter_map(segment_class) {
        let program = class.program.as_str();
        if SHELL_SETUP.contains(&program) {
            setup.get_or_insert(CommandClass { subcommand: None, gapped: false, ..class });
        } else if !NAVIGATION.contains(&program) {
            return Some(class);
        }
    }
    setup
}

/// Splits at the separators outside quotes, comments and `$( )`. As in AgentsMesh the next equal quote ends
/// one, also behind a backslash.
fn split_segments(command: &str) -> Vec<&str> {
    let bytes = command.as_bytes();
    let mut parts = Vec::new();
    let (mut start, mut at) = (0, 0);
    let (mut quote, mut depth, mut in_word) = (None, 0_usize, false);
    while let Some(&byte) = bytes.get(at) {
        let rest = &bytes[at..];
        if quote.is_none() && byte == b'#' && !in_word {
            at += rest.iter().position(|byte| *byte == b'\n').unwrap_or(rest.len());
            continue;
        }
        in_word = quote.is_some() || !WORD_END.contains(&byte);
        let mut width = 1;
        match (quote, byte) {
            (Some(open), _) => if byte == open { quote = None },
            (None, b'\'' | b'"' | b'`') => quote = Some(byte),
            (None, b'\\') => width = 2,
            (None, b'$') if rest.starts_with(b"$(") => {
                depth += 1;
                width = 2;
            }
            (None, b'(') if depth > 0 => depth += 1,
            (None, b')') if depth > 0 => depth -= 1,
            (None, _) if depth > 0 => {}
            (None, _) => if let Some(separator) = SEPARATORS.iter().find(|separator| rest.starts_with(separator)) {
                parts.push(&command[start..at]);
                width = separator.len();
                start = at + width;
            },
        }
        at += width;
    }
    parts.push(&command[start..]);
    parts
}

fn segment_class(segment: &str) -> Option<CommandClass> {
    let inside = segment.trim_start_matches(|c| is_space(c) || c == '(' || c == '{');
    let inside = inside.trim_end_matches(|c| is_space(c) || c == ')' || c == '}');
    let words = inside.split(is_space).filter(|word| !word.is_empty());
    let words: Vec<&str> = words.skip_while(|word| SHELL_PREFIX.contains(word)).collect();
    let first = words.first()?;
    if first.starts_with('#') || BLOCK_SYNTAX.contains(first) {
        return None;
    }
    let (head, args) = unwrap_words(&words).split_first()?;
    if !is_usable_program(head) {
        return None;
    }
    let program = program_name(head);
    // `TOKEN= <token> gh pr list`: a stray space makes the shell run the token.
    if looks_secret(program) {
        return None;
    }
    let value_flags = GLOBAL_VALUE_FLAGS.iter().find(|(name, _)| *name == program);
    let rest = value_flags.map_or(args, |(_, flags)| skip_flags(args, |flag| flags.contains(&flag)));
    let subcommand = rest.first().filter(|word| is_subcommand(word) && !hides_secret(program, word));
    Some(CommandClass {
        program: program.to_string(),
        subcommand: subcommand.map(|word| word.to_string()),
        gapped: subcommand.is_some() && rest.len() < args.len(),
    })
}

/// `node_modules/.bin/vitest` → `vitest`, with either kind of slash.
fn program_name(word: &str) -> &str {
    let name = word.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next();
    name.filter(|name| !name.is_empty()).unwrap_or(word)
}

/// `echo <token> | gh auth login`: the class goes into a log. `pnpm token:refresh` is a script.
fn hides_secret(program: &str, word: &str) -> bool {
    looks_secret(word) || (PRINTS_TEXT.contains(&program) && mask_secrets(word, "") != word)
}

/// `test` or `test:unit`.
fn is_subcommand(word: &str) -> bool {
    let is_plain = |part: &str| !part.is_empty() && part.chars().all(|c| is_word(c) || c == '-');
    word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.split(':').all(is_plain)
}
