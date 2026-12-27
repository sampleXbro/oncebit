//! Turns the words of a command line into a command with its options and arguments.
use super::commands::{find, find_index};
use super::flags::{Flag, Flags};
use super::spec::{Command, GLOBAL, Opt};
use crate::js::text::is_space;

pub enum Target {
    /// No command, or `help`: the list of all commands.
    Overview,
    /// `index` without a command.
    IndexOverview,
    Command(&'static Command),
    Unknown(String),
}

pub struct Parsed {
    pub target: Target,
    /// Behind the word `lessons`, as in the older forms.
    pub is_old: bool,
    pub flags: Flags,
    /// The options with a value, in the order of the command line and with their current names.
    pub values: Vec<(&'static str, String)>,
    pub args: Vec<String>,
    /// The first option that the command does not know, with its dashes.
    pub unknown: Option<String>,
}

/// `validate` was the check of the exact index when it stood alone with its store.
fn names_a_store(words: &[String]) -> bool {
    words.iter().any(|word| word.split('=').next() == Some("--db"))
}

/// `oncebit --root ../other query`: the word behind such an option is its value and no command.
fn names_a_setting(word: &str) -> bool {
    word.strip_prefix("--").is_some_and(|name| GLOBAL.iter().any(|opt| opt.long == name && opt.takes_value() && opt.is_shown()))
}

pub fn parse(argv: &[String]) -> Parsed {
    let mut words = argv.to_vec();
    let mut parsed = Parsed { target: Target::Overview, is_old: false, flags: Flags::new(), values: Vec::new(), args: Vec::new(), unknown: None };
    // Options that stand in front of the command count like those behind it.
    let take = |words: &mut Vec<String>| {
        let is_value = |at: usize| at > 0 && names_a_setting(&words[at - 1]);
        (0..words.len()).find(|at| !words[*at].starts_with('-') && !is_value(*at)).map(|at| words.remove(at))
    };
    let mut word = take(&mut words);
    if word.as_deref() == Some("lessons") {
        parsed.is_old = true;
        word = take(&mut words);
    }
    if word.as_deref() == Some("help") {
        parsed.flags.insert("help", Flag::On(true));
        word = take(&mut words);
    }
    parsed.target = match word.as_deref() {
        None | Some("") => Target::Overview,
        Some("index") => {
            let mut name = take(&mut words);
            if name.as_deref() == Some("help") {
                parsed.flags.insert("help", Flag::On(true));
                name = take(&mut words);
            }
            name.map_or(Target::IndexOverview, |name| {
                find_index(&name).map_or_else(|| Target::Unknown(format!("index {name}")), Target::Command)
            })
        }
        Some("validate") if !parsed.is_old && names_a_store(&words) => find_index("validate").map_or(Target::Overview, Target::Command),
        Some(name) => {
            let old = || find_index(name).filter(|command| !parsed.is_old && command.old == name);
            find(name).or_else(old).map_or_else(|| Target::Unknown(name.to_string()), Target::Command)
        }
    };
    parsed.read(&words);
    parsed
}

/// A switch that is on, a value, or a value that is missing.
fn joined(old: Option<&Flag>, new: Flag) -> Flag {
    match (old, new) {
        (Some(Flag::Many(old)), Flag::Text(new)) => Flag::Many(old.iter().cloned().chain([new]).collect()),
        (Some(Flag::Text(old)), Flag::Text(new)) => Flag::Many(vec![old.clone(), new]),
        // `--file $A --file $B` with an empty $A: the missing value must not vanish behind the next one.
        (Some(Flag::On(true)), Flag::Text(_)) => Flag::On(true),
        (_, new) => new,
    }
}

impl Parsed {
    fn command(&self) -> Option<&'static Command> {
        if let Target::Command(command) = self.target { Some(command) } else { None }
    }

    fn option(&self, name: &str) -> Option<&'static Opt> {
        let of_all = || GLOBAL.iter().find(|opt| opt.long == name);
        self.command().map_or_else(of_all, |command| command.option(name))
    }

    fn short(&self, letter: char) -> Option<&'static Opt> {
        let of_all = || GLOBAL.iter().find(|opt| opt.short == Some(letter));
        self.command().map_or_else(of_all, |command| command.short(letter))
    }

    /// `--no-verify is forbidden` is a rule and no option: the name of an option has no space.
    fn is_text(&self, word: &str) -> bool {
        match word.strip_prefix("--") {
            Some(name) => name.split('=').next().unwrap_or_default().contains(is_space),
            None => word.contains(is_space) && !self.is_cluster(word),
        }
    }

    /// Whether each letter behind the one dash is an option, up to the first that has its value behind it: `-Aifx`.
    fn is_cluster(&self, word: &str) -> bool {
        let mut letters = word.chars().skip(1);
        while let Some(letter) = letters.next() {
            match self.short(letter) {
                None => return false,
                Some(opt) if opt.takes_value() => return letters.next().is_none_or(|next| !is_space(next)),
                Some(_) => {}
            }
        }
        true
    }

    /// Whether the word behind an option is its value and not the next option.
    fn is_value(&self, word: &str) -> bool {
        match word.strip_prefix('-') {
            None | Some("") => true,
            Some(rest) if rest.starts_with('-') => self.is_text(word),
            Some(_) => word.contains(is_space) || !self.is_cluster(word),
        }
    }

    fn set(&mut self, opt: &'static Opt, value: Flag) {
        if let Flag::Text(text) = &value {
            self.values.push((opt.long, text.clone()));
        }
        let value = joined(self.flags.get(opt.long), value);
        self.flags.insert(opt.long, value);
    }

    fn read(&mut self, words: &[String]) {
        let mut words = words.iter().peekable();
        while let Some(word) = words.next() {
            if word == "--" {
                self.args.extend(words.by_ref().cloned());
            } else if !word.starts_with('-') || word == "-" || self.is_text(word) {
                self.args.push(word.clone());
            } else if let Some(long) = word.strip_prefix("--") {
                let (name, value) = long.split_once('=').map_or((long, None), |(name, value)| (name, Some(value)));
                let Some(opt) = self.option(name) else {
                    self.unknown.get_or_insert_with(|| format!("--{name}"));
                    continue;
                };
                let value = match value {
                    Some(value) if opt.takes_value() => Flag::Text(value.to_string()),
                    // Anything else stays as it is, and the check refuses it: `--force=no` must not mean yes.
                    Some("true" | "false") => Flag::On(value == Some("true")),
                    Some(value) => Flag::Text(value.to_string()),
                    None if opt.takes_value() => words.next_if(|next| self.is_value(next)).map_or(Flag::On(true), |next| Flag::Text(next.clone())),
                    None => Flag::On(true),
                };
                self.set(opt, value);
            } else {
                self.read_short(&word[1..], &mut words);
            }
        }
    }

    /// `-f x`, `-fx`, `-f=x`, or several switches in one word.
    fn read_short<'w>(&mut self, letters: &str, words: &mut std::iter::Peekable<impl Iterator<Item = &'w String>>) {
        for (at, letter) in letters.char_indices() {
            let Some(opt) = self.short(letter) else {
                self.unknown.get_or_insert_with(|| format!("-{letter}"));
                return;
            };
            if !opt.takes_value() {
                self.set(opt, Flag::On(true));
                continue;
            }
            let rest = &letters[at + letter.len_utf8()..];
            let value = match rest.strip_prefix('=').unwrap_or(rest) {
                "" if rest.is_empty() => words.next_if(|next| self.is_value(next)).map_or(Flag::On(true), |next| Flag::Text(next.clone())),
                value => Flag::Text(value.to_string()),
            };
            return self.set(opt, value);
        }
    }
}
