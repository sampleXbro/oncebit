//! The command line that starts Oncebit. A host program that starts it under a name of its own sets it, and our texts
//! show it, so that people and agents type what works there.
use std::fmt::{Display, Formatter, Result};
use std::sync::OnceLock;

static COMMAND: OnceLock<String> = OnceLock::new();

/// For our texts: `format!("Run `{ME} init`")`. The words of a user stay as they are, also when they name Oncebit.
pub struct Me;
pub const ME: Me = Me;

impl Display for Me {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str(command())
    }
}

/// The program alone, for a text about it: `format!("Upgrade {NAME}.")`. A person can upgrade only the host.
pub struct Name;
pub const NAME: Name = Name;

impl Display for Name {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str(program())
    }
}

pub fn command() -> &'static str {
    COMMAND.get().map_or("oncebit", String::as_str)
}

/// The first word of the command.
pub fn program() -> &'static str {
    command().split(' ').next().unwrap_or_default()
}

/// Whether a host program of another name starts us.
pub fn is_hosted() -> bool {
    program() != "oncebit"
}

/// Our name as a title, or `other` for a host.
pub fn title_or(other: &'static str) -> &'static str {
    if is_hosted() { other } else { "Oncebit" }
}

/// Counts for the whole run, so only the first one is taken.
pub fn set_command(command: String) {
    let _ = COMMAND.set(command);
}
