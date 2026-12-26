//! Refuses flags that a command does not know, so a typo never starts the real work.
use super::flags::Flags;
use super::help;
use crate::js::text;

/// Why the first unknown flag is refused, with the flag that was probably meant.
pub fn unknown_flag(command: &str, flags: &Flags) -> Option<String> {
    let accepted = help::accepted_flags(command);
    let unknown = flags.keys().find(|name| !accepted.contains(name))?;
    let advice = match closest_flag(unknown, &accepted) {
        Some(flag) => format!("Did you mean --{flag}?"),
        None => format!("Run `oncebit {command} --help` to see the accepted flags."),
    };
    Some(format!("Unknown flag --{unknown} for `{command}`. {advice}"))
}

fn closest_flag(name: &str, accepted: &[&'static str]) -> Option<&'static str> {
    let plain = |name: &str| text::lower(name).replace(['-', '_'], "");
    let wanted = plain(name);
    let distances = accepted.iter().map(|flag| (text::edit_distance(&wanted, &plain(flag)), *flag));
    let (distance, flag) = distances.min_by_key(|(distance, _)| *distance)?;
    (distance <= (text::len(&wanted) / 3).clamp(1, 2)).then_some(flag)
}
