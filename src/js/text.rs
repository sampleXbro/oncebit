//! Text helpers with JavaScript semantics: lengths and slices count UTF-16 units.
use std::cmp::Ordering;

/// `s.length`
pub fn len(s: &str) -> usize {
    if s.is_ascii() { s.len() } else { s.chars().map(char::len_utf16).sum() }
}

/// `a < b` order: by UTF-16 unit, which differs from UTF-8 order above U+FFFF.
pub fn cmp(a: &str, b: &str) -> Ordering {
    if a.is_ascii() || b.is_ascii() { a.cmp(b) } else { a.encode_utf16().cmp(b.encode_utf16()) }
}

/// `list.sort()`
pub fn sort(list: &mut [String]) {
    list.sort_by(|a, b| cmp(a, b));
}

/// `s.slice(start, end)` for non-negative bounds. Half of a cut surrogate pair becomes
/// U+FFFD, which is what a JavaScript program writes for it.
pub fn slice(s: &str, start: usize, end: usize) -> String {
    if s.is_ascii() {
        let end = end.min(s.len());
        return s.get(start.min(end)..end).unwrap_or("").to_string();
    }
    let mut out = String::new();
    let mut at = 0;
    for c in s.chars() {
        let next = at + c.len_utf16();
        if at >= end {
            break;
        }
        if at >= start && next <= end {
            out.push(c);
        } else if next > start {
            out.push('\u{fffd}');
        }
        at = next;
    }
    out
}

/// `s.slice(start)`
pub fn slice_from(s: &str, start: usize) -> String {
    slice(s, start, usize::MAX)
}

/// `\s`: JavaScript white space plus line ends. Includes U+FEFF, leaves out U+0085.
pub fn is_space(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}'
        | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// The ends of a line for `.`, and for `^` and `$` with the `m` flag.
pub fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

pub fn trim_start(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

pub fn trim_end(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `s.toLowerCase()`
pub fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// `s.replace(/\s+/g, ' ')`
pub fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for c in s.chars() {
        let space = is_space(c);
        if !space {
            out.push(c);
        } else if !in_space {
            out.push(' ');
        }
        in_space = space;
    }
    out
}

/// Remove one leading byte-order mark.
pub fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

/// `[A-Za-z0-9_]`
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// How many letters must be added, removed or changed to turn one text into the other.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<u16> = b.encode_utf16().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, unit) in a.encode_utf16().enumerate() {
        let mut diagonal = i;
        let mut left = i + 1;
        row[0] = left;
        for (other, cell) in b.iter().zip(row.iter_mut().skip(1)) {
            let changed = diagonal + usize::from(unit != *other);
            diagonal = *cell;
            left = changed.min(left + 1).min(diagonal + 1);
            *cell = left;
        }
    }
    row.last().copied().unwrap_or_default()
}
