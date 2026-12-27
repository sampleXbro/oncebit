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

pub fn command() -> &'static str {
    COMMAND.get().map_or("oncebit", String::as_str)
}

/// Counts for the whole run, so only the first one is taken.
pub fn set_command(command: String) {
    let _ = COMMAND.set(command);
}
