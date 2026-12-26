//! Words in front of the program a command really runs: assignments (`A="b c"`, `V=$(date)`)
//! and programs that start another one (`sudo -u www`, `env A=1`).
use super::program_name;
use crate::js::text::is_word;

struct Wrapper {
    name: &'static str,
    /// Short flags that take the next word as their value.
    short: &'static str,
    long: &'static [&'static str],
    /// Leading flags after which it runs nothing: `command -v git` only looks up.
    inert: &'static [&'static str],
}

const SUDO_VALUES: &[&str] = &[
    "--close-from", "--chdir", "--group", "--prompt", "--chroot", "--role", "--command-timeout", "--type",
    "--other-user", "--user",
];

static WRAPPERS: [Wrapper; 7] = [
    Wrapper { name: "sudo", short: "CDgpRrTtUu", long: SUDO_VALUES, inert: &[] },
    Wrapper { name: "env", short: "CSu", long: &["--chdir", "--split-string", "--unset"], inert: &[] },
    Wrapper { name: "time", short: "fo", long: &["--format", "--output"], inert: &[] },
    Wrapper { name: "nice", short: "n", long: &["--adjustment"], inert: &[] },
    Wrapper { name: "nohup", short: "", long: &[], inert: &[] },
    Wrapper { name: "command", short: "", long: &[], inert: &["-v", "-V"] },
    Wrapper { name: "exec", short: "a", long: &[], inert: &[] },
];

impl Wrapper {
    fn find(word: &str) -> Option<&'static Self> {
        let name = program_name(word);
        WRAPPERS.iter().find(|wrapper| wrapper.name == name)
    }

    /// `-u www`, `--user www`, `-Eu www`. Text glued to a value flag is its value.
    fn takes_value(&self, flag: &str) -> bool {
        if flag.starts_with("--") {
            return self.long.contains(&flag);
        }
        flag.find(|c| self.short.contains(c)).is_some_and(|at| at + 1 == flag.len())
    }

    fn is_inert(&self, args: &[&str]) -> bool {
        args.iter().take_while(|word| is_flag(word)).any(|flag| self.inert.contains(flag))
    }
}

/// `words` without the leading assignments and wrapper programs with their flags.
pub fn unwrap_words<'w, 't>(words: &'w [&'t str]) -> &'w [&'t str] {
    let mut rest = words;
    while let [head, args @ ..] = rest {
        if assigns(head, |c| is_word(c) || c == '.' || c == '-') {
            rest = &rest[word_span(rest)..];
            continue;
        }
        match Wrapper::find(head) {
            Some(wrapper) if !wrapper.is_inert(args) => rest = skip_flags(args, |flag| wrapper.takes_value(flag)),
            _ => break,
        }
    }
    rest
}

/// False for a flag, a `$` expansion or a quote: those are never the program.
pub fn is_usable_program(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphanumeric() || "_./~\\[:".contains(c))
}

/// `words` without the leading flags and their values; `--` ends the flags.
pub(super) fn skip_flags<'w, 't>(words: &'w [&'t str], takes_value: impl Fn(&str) -> bool) -> &'w [&'t str] {
    let mut rest = words;
    while let Some(flag) = rest.first().filter(|word| is_flag(word)) {
        rest = &rest[word_span(rest)..];
        if *flag == "--" {
            break;
        }
        if takes_value(flag) {
            rest = &rest[word_span(rest)..];
        }
    }
    rest
}

/// A bare `-` is an argument.
fn is_flag(word: &str) -> bool {
    word.len() > 1 && word.starts_with('-')
}

/// `NAME=…`
pub(super) fn is_assignment(word: &str) -> bool {
    assigns(word, is_word)
}

/// `env` takes names with `.` and `-` too, so what a name can hold is the caller's choice.
fn assigns(word: &str, in_name: fn(char) -> bool) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|c: char| is_word(c) && !c.is_ascii_digit()) && name.chars().all(in_name)
    })
}

/// How many of `words` the first shell word spreads over: `"My Project"`, `$(git rev-parse HEAD)`, `My\ Project`.
fn word_span(words: &[&str]) -> usize {
    let mut nesting = Nesting::default();
    for (i, word) in words.iter().enumerate() {
        word.chars().for_each(|c| nesting.read(c));
        if !nesting.is_open() {
            return i + 1;
        }
        nesting.read(' ');
    }
    words.len()
}

/// Follows the quotes and brackets of a text.
#[derive(Default)]
struct Nesting {
    quote: Option<char>,
    depth: usize,
    /// The next character has no meaning of its own.
    escaped: bool,
}

impl Nesting {
    fn read(&mut self, c: char) {
        match (self.quote, c) {
            _ if self.escaped => self.escaped = false,
            (None | Some('"'), '\\') => self.escaped = true,
            (Some(open), _) => if c == open { self.quote = None },
            (None, '\'' | '"' | '`') => self.quote = Some(c),
            (None, '(') => self.depth += 1,
            (None, ')') => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
    }

    fn is_open(&self) -> bool {
        self.quote.is_some() || self.depth > 0 || self.escaped
    }
}
