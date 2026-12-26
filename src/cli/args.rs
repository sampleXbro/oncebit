//! Splits a command line into its command, flags and arguments.
use super::flags::{Flag, Flags};
use super::help;

pub struct Parsed {
    pub command: String,
    pub flags: Flags,
    pub args: Vec<String>,
}

/// These never take the next word as their value.
const VALUELESS: [&str; 3] = ["json", "verbose", "help"];

/// A flag given twice keeps both values; the commands decide whether that is allowed.
fn set(flags: &mut Flags, name: &str, value: Flag) {
    let joined = match (flags.get(name), value) {
        (Some(Flag::Many(old)), Flag::Text(new)) => Flag::Many(old.iter().cloned().chain([new]).collect()),
        (Some(Flag::Text(old)), Flag::Text(new)) => Flag::Many(vec![old.clone(), new]),
        // `--file $A --file $B` with an empty $A: the missing value must not vanish behind the next one.
        (Some(Flag::On(true)), Flag::Text(_)) => Flag::On(true),
        (_, value) => value,
    };
    flags.insert(name, joined);
}

pub fn parse(argv: &[String]) -> Parsed {
    let mut parsed = Parsed { command: "help".into(), flags: Flags::new(), args: Vec::new() };
    let mut words = argv.iter().peekable();
    while let Some(word) = words.next() {
        // Before the command these two stand alone.
        if parsed.command == "help" && (word == "--version" || word == "--help") {
            return Parsed { command: word[2..].to_string(), flags: Flags::new(), args: Vec::new() };
        }
        let Some(flag) = word.strip_prefix("--") else {
            if parsed.command == "help" { parsed.command = word.clone() } else { parsed.args.push(word.clone()) }
            continue;
        };
        let (name, value) = flag.split_once('=').map_or((flag, None), |(name, value)| (name, Some(value)));
        let boolean = VALUELESS.contains(&name) || help::takes_value(&parsed.command, name) == Some(false);
        let value = match (value, words.peek()) {
            (Some(value), _) if boolean => Flag::On(value != "false"),
            (Some(value), _) => Flag::Text(value.to_string()),
            (None, Some(next)) if !boolean && !next.starts_with("--") => {
                let value = Flag::Text(next.to_string());
                words.next();
                value
            }
            _ => Flag::On(true),
        };
        set(&mut parsed.flags, name, value);
    }
    parsed
}
