//! Reads the input line by line.
use std::io::{ErrorKind, Read};

/// A line may not be longer than this.
const MAX_LINE: usize = 10 * 1024 * 1024;

/// Hand over the complete lines of each piece of input, together, until the input ends or `take` wants no more.
/// False when a line grew too long: the rest of the input cannot be trusted then.
pub fn read_lines(mut input: impl Read, mut take: impl FnMut(&[&str]) -> bool) -> bool {
    let mut held: Vec<u8> = Vec::new();
    let mut piece = vec![0; 64 * 1024];
    loop {
        let size = match input.read(&mut piece) {
            Ok(0) => return true,
            Ok(size) => size,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return true,
        };
        if held.len() + size > MAX_LINE {
            return false;
        }
        let end = piece[..size].iter().rposition(|byte| *byte == b'\n').map(|at| held.len() + at);
        held.extend_from_slice(&piece[..size]);
        if let Some(end) = end {
            let rest = held.split_off(end + 1);
            let text = String::from_utf8_lossy(&held[..end]);
            if !take(&text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect::<Vec<_>>()) {
                return true;
            }
            held = rest;
        }
    }
}
