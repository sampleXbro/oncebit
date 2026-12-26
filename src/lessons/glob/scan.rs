//! What `picomatch.scan` calls a glob. It looks no further than the first sign it knows, so
//! `[a*` is plain text.
use std::str::Chars;

pub fn is_glob(pattern: &str) -> bool {
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '*' | '?' | '(' => return true,
            '[' => return is_class(chars),
            '{' => return has_options(chars),
            // An escaped brace ends the search.
            '\\' => if chars.next() == Some('{') { return false },
            _ => {}
        }
    }
    false
}

/// Whether a `]` follows.
fn is_class(mut chars: Chars) -> bool {
    while let Some(c) = chars.next() {
        match c {
            ']' => return true,
            '\0' => return false,
            '\\' => drop(chars.next()),
            _ => {}
        }
    }
    false
}

/// Whether a `,` or `..` comes before the group ends.
fn has_options(mut chars: Chars) -> bool {
    let mut depth = 1;
    while let Some(c) = chars.next() {
        match c {
            ',' => return true,
            '\0' => return false,
            '\\' => drop(chars.next()),
            '{' => depth += 1,
            '}' => depth -= 1,
            // The character after a dot counts too, but not as an escape or a new group.
            '.' => match chars.next() {
                Some('.' | ',') => return true,
                Some('}') => depth -= 1,
                _ => {}
            },
            _ => {}
        }
        if depth == 0 {
            return false;
        }
    }
    false
}
