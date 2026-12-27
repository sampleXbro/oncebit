//! Refuses a wrong command line, so that a typing mistake never changes what is saved or shown.
use crate::host::ME;
use super::commands::{COMMANDS, INDEX};
use super::flags::Flag;
use super::parse::Parsed;
use super::spec::Command;
use crate::js::text;

/// Windows PowerShell 5.1 is the reason for many extra words.
fn lost_quotes() -> String {
    format!(" Windows PowerShell 5.1 takes the double quotes inside a value away: leave them out, or use the tools of `{ME} mcp`.")
}

/// Why this command line is refused.
pub fn problem(parsed: &Parsed, command: &Command, windows: bool) -> Option<String> {
    let usage = command.signature();
    if let Some(unknown) = &parsed.unknown {
        let advice = closest_option(command, unknown).map_or_else(String::new, |name| format!(" Did you mean --{name}?"));
        return Some(format!("Unknown option {unknown} for `{ME} {}`.{advice}\n{usage}", command.name));
    }
    let of_value = |(name, value): (&str, &Flag)| {
        let opt = command.option(name)?;
        if !opt.takes_value() {
            return (!matches!(value, Flag::On(_))).then(|| format!("--{name} takes no value. Write --{name}, or --{name}=false to switch it off.\n{usage}"));
        }
        let missing = match value {
            Flag::On(on) => *on,
            Flag::Text(text) => text.is_empty(),
            Flag::Many(all) => all.iter().any(String::is_empty),
        };
        match value {
            _ if missing => Some(format!("--{name} needs a value. To pass a value that starts with -, write --{name}=<value>.\n{usage}")),
            Flag::Many(all) if !opt.many => Some(format!("--{name} was given {} times; pass it once.\n{usage}", all.len())),
            _ => None,
        }
    };
    // Older rules for agents write `--session` behind every command. Only `query` reads it.
    let is_read = |name: &str| name != "session" || command.options.iter().any(|opt| opt.long == name);
    parsed.flags.iter().filter(|(name, _)| is_read(name)).find_map(of_value).or_else(|| extra_arguments(parsed, command, &usage, windows))
}

fn extra_arguments(parsed: &Parsed, command: &Command, usage: &str, windows: bool) -> Option<String> {
    let limit = command.args.len();
    let extra = parsed.args.get(limit..).filter(|extra| !extra.is_empty())?.join(" ");
    let takes = match limit {
        0 => "takes no arguments, only options.".to_string(),
        1 => "takes 1 argument; quote a value of several words.".to_string(),
        n => format!("takes {n} arguments; quote a value of several words."),
    };
    // The server takes only a folder, and an agent starts it.
    let hint = if windows && command.name != "mcp" { lost_quotes() } else { String::new() };
    Some(format!("Unexpected extra argument(s): {extra} — `{ME} {}` {takes}{hint}\n{usage}", command.name))
}

/// The option that was probably meant.
fn closest_option(command: &Command, unknown: &str) -> Option<&'static str> {
    let wanted = unknown.strip_prefix("--")?;
    // `--version` is near to many words and never what a line with a command wants.
    let names = command.all_options().filter(|opt| opt.is_shown() && opt.long != "version").flat_map(|opt| opt.old.iter().chain([&opt.long]).map(|name| (*name, opt.long)));
    closest(wanted, names)
}

/// The command that was probably meant.
fn closest_command(unknown: &str) -> Option<&'static str> {
    closest(unknown, COMMANDS.iter().chain(INDEX).map(|command| (command.name, command.name)))
}

/// The answer to a command that does not exist.
pub fn unknown_command(name: &str) -> String {
    let advice = closest_command(name).map_or_else(String::new, |name| format!(" Did you mean `{ME} {name}`?"));
    format!("Unknown command: {name}.{advice} Run `{ME} --help` to see all commands.")
}

fn closest(wanted: &str, names: impl Iterator<Item = (&'static str, &'static str)>) -> Option<&'static str> {
    let plain = |name: &str| text::lower(name).replace(['-', '_'], "");
    let letters = |name: &str| {
        let mut letters: Vec<char> = name.chars().collect();
        letters.sort_unstable();
        letters
    };
    let wanted = plain(wanted);
    // `flie` for `file` is one mistake.
    let distance = |name: String| if letters(&name) == letters(&wanted) { usize::from(name != wanted) } else { text::edit_distance(&wanted, &name) };
    let (distance, name) = names.map(|(name, now)| (distance(plain(name)), now)).min_by_key(|(distance, _)| *distance)?;
    (distance <= (text::len(&wanted) / 3).clamp(1, 2)).then_some(name)
}
