//! JavaScript-compatible primitives. Tools in JavaScript read and write the same files, so those keep its key order, number
//! format, text units and error texts. Everything here is pure.
pub mod date;
mod json_error;
pub mod map;
pub mod number;
pub mod parse;
mod parse_scalar;
pub mod regex;
pub mod sha1;
pub mod stringify;
pub mod text;
pub mod unicode;
pub mod value;

pub use map::Map;
pub use parse::{parse_json, parse_json_checked};
pub use regex::Regex;
pub use stringify::{quote, to_json, to_json_pretty};
pub use value::Json;
