//! Reading flag values.
use crate::js::{Map, text};

#[derive(Clone, Debug, PartialEq)]
pub enum Flag {
    /// Present without a value, or switched with `=true` / `=false`.
    On(bool),
    Text(String),
    /// Given more than once.
    Many(Vec<String>),
}

pub type Flags = Map<Flag>;

pub fn is_on(flags: &Flags, name: &str) -> bool {
    flags.get(name) == Some(&Flag::On(true))
}

/// A single value that is not empty.
pub fn string<'f>(flags: &'f Flags, name: &str) -> Option<&'f str> {
    match flags.get(name) {
        Some(Flag::Text(value)) if !value.is_empty() => Some(value),
        _ => None,
    }
}

/// Every value of a flag that may repeat, each taken as it is.
pub fn repeated(flags: &Flags, name: &str) -> Vec<String> {
    let values = match flags.get(name) {
        Some(Flag::Many(values)) => values.clone(),
        Some(Flag::Text(value)) => vec![value.clone()],
        _ => Vec::new(),
    };
    values.into_iter().filter(|value| !value.is_empty()).collect()
}

/// Like `repeated`, but one value may also hold several, separated by commas.
pub fn list(flags: &Flags, name: &str) -> Vec<String> {
    match flags.get(name) {
        Some(Flag::Text(value)) => {
            value.split(',').map(|part| text::trim(part).to_string()).filter(|part| !part.is_empty()).collect()
        }
        _ => repeated(flags, name),
    }
}

/// A whole number above zero as JavaScript reads it, `None` when the flag is missing, or the message
/// for anything else. As a `usize` it stops at the largest one: "as many as there are".
pub fn positive(flags: &Flags, name: &str) -> Result<Option<f64>, String> {
    let invalid = || format!("Invalid --{name}: expected a positive integer.");
    match flags.get(name) {
        None | Some(Flag::On(false)) => Ok(None),
        Some(Flag::Text(value)) => {
            let digits = text::trim(value);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid());
            }
            let number: f64 = digits.parse().unwrap_or(0.0);
            if number.is_finite() && number >= 1.0 { Ok(Some(number)) } else { Err(invalid()) }
        }
        _ => Err(invalid()),
    }
}
