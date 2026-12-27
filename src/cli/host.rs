//! What a host program sets for a run: `--root`, `--folder`, `--as` and `--marker`.
use super::flags::{Flags, string};
use crate::host::set_command;
use crate::lessons::graph::place;
use crate::sys::env;

/// Takes the settings for the whole run, before anything asks for them. Git gives its merge driver the folder and the files,
/// so that one goes nowhere else.
pub(super) fn settle(flags: &Flags, is_driver: bool) -> Result<(), String> {
    let (folder, command) = (string(flags, "folder"), string(flags, "as"));
    if let Some(command) = command {
        set_command(plain(command)?.to_string());
    }
    if let Some(folder) = folder {
        place::choose(folder)?;
        // A text must name a command that finds these rules again.
        if command.is_none() && place::folder() != place::USUAL {
            set_command(format!("oncebit --folder={}", place::folder()));
        }
    }
    // Rules that exist are found without it, so no text needs to name it. An empty one is a mistake of the host.
    if flags.contains_key("marker") {
        place::mark(string(flags, "marker").unwrap_or_default())?;
    }
    string(flags, "root").filter(|_| !is_driver).map_or(Ok(()), env::start_in)
}

/// The command stands in texts and in the settings of Git, which a shell reads.
fn plain(command: &str) -> Result<&str, String> {
    let is_plain = |c: char| c.is_alphanumeric() || " ._-/:@=+".contains(c);
    if command.chars().all(is_plain) && command.trim() == command && !command.starts_with('-') {
        return Ok(command);
    }
    Err(format!("--as: {command:?} is no command. Give words of letters, digits and . _ - / : @ = +"))
}

/// Whether the rules or the command are those of a host.
pub(super) fn is_set(flags: &Flags) -> bool {
    string(flags, "as").is_some() || place::folder() != place::USUAL
}
