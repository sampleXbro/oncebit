//! Unicode categories and normalization, from data written by Node.js (`unicode.txt`).
//! Text below U+0300 needs no table for NFC, so ordinary paths never load the data.
use std::collections::HashMap;
use std::sync::OnceLock;

struct Tables {
    format: Vec<(u32, u32)>,
    mark: Vec<(u32, u32)>,
    canon: HashMap<char, Vec<char>>,
    compat: HashMap<char, Vec<char>>,
    compose: HashMap<(char, char), char>,
    class: Vec<(u32, u32, u8)>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let row = |name: &str| {
            let line = include_str!("unicode.txt").lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(' '));
            line.unwrap_or("").split(' ')
        };
        let map = |name| row(name).filter_map(|e| e.split_once('=')).filter_map(|(k, v)| Some((chr(k)?, chrs(v)))).collect();
        let pair = |e: &str| {
            let (from, to) = e.split_once('=')?;
            let (a, b) = from.split_once('+')?;
            Some(((chr(a)?, chr(b)?), chr(to)?))
        };
        let class = |e: &str| {
            let (range, class) = e.split_once(':')?;
            let (from, to) = span(range)?;
            Some((from, to, class.parse().ok()?))
        };
        Tables {
            format: row("Cf").filter_map(span).collect(),
            mark: row("M").filter_map(span).collect(),
            canon: map("canon"),
            compat: map("compat"),
            compose: row("compose").filter_map(pair).collect(),
            class: row("ccc").filter_map(class).collect(),
        }
    })
}

fn hex(text: &str) -> Option<u32> {
    u32::from_str_radix(text, 16).ok()
}

fn chr(text: &str) -> Option<char> {
    char::from_u32(hex(text)?)
}

fn chrs(text: &str) -> Vec<char> {
    text.split('+').filter_map(chr).collect()
}

fn span(text: &str) -> Option<(u32, u32)> {
    let (from, to) = text.split_once('-').unwrap_or((text, text));
    Some((hex(from)?, hex(to)?))
}

fn within(ranges: &[(u32, u32)], c: char) -> bool {
    let at = ranges.partition_point(|(_, end)| *end < c as u32);
    ranges.get(at).is_some_and(|(start, _)| *start <= c as u32)
}

/// `\p{Cc}`
pub fn is_control(c: char) -> bool {
    matches!(c, '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

/// `\p{Cf}`
pub fn is_format(c: char) -> bool {
    c >= '\u{ad}' && within(&tables().format, c)
}

/// `\p{M}`
pub fn is_mark(c: char) -> bool {
    c >= '\u{300}' && within(&tables().mark, c)
}

fn class_of(c: char) -> u8 {
    if c < '\u{300}' {
        return 0;
    }
    let list = &tables().class;
    let at = list.partition_point(|(_, end, _)| *end < c as u32);
    list.get(at).filter(|(start, _, _)| *start <= c as u32).map_or(0, |(_, _, class)| *class)
}

/// `text.normalize('NFC')`
pub fn nfc(text: &str) -> String {
    if text.chars().all(|c| c < '\u{300}') {
        return text.to_string();
    }
    let mut out: Vec<char> = Vec::new();
    let mut starter: Option<usize> = None;
    let mut last_class = 0;
    for c in decompose(text, false) {
        let class = class_of(c);
        let open = starter.is_some_and(|s| s + 1 == out.len() || (last_class != 0 && last_class < class));
        if let Some(joined) = starter.filter(|_| open).and_then(|s| join(out[s], c)) {
            out[starter.unwrap_or(0)] = joined;
            continue;
        }
        if class == 0 {
            starter = Some(out.len());
        }
        last_class = class;
        out.push(c);
    }
    out.into_iter().collect()
}

/// `text.normalize('NFKD')`
pub fn nfkd(text: &str) -> String {
    if text.is_ascii() { text.to_string() } else { decompose(text, true).into_iter().collect() }
}

fn decompose(text: &str, compat: bool) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for c in text.chars() {
        let wide = if compat && c >= '\u{a0}' { tables().compat.get(&c) } else { None };
        match wide.or_else(|| if c >= '\u{c0}' { tables().canon.get(&c) } else { None }) {
            Some(parts) => out.extend(parts),
            None => hangul_parts(c, &mut out),
        }
    }
    let mut start = 0;
    while start < out.len() {
        let end = start + out[start..].iter().take_while(|c| class_of(**c) != 0).count();
        out[start..end].sort_by_key(|c| class_of(*c));
        start = end + 1;
    }
    out
}

fn hangul_parts(c: char, out: &mut Vec<char>) {
    let code = (c as u32).wrapping_sub(0xac00);
    if code >= 11_172 {
        return out.push(c);
    }
    let tail = code % 28;
    let parts = [0x1100 + code / 588, 0x1161 + code % 588 / 28, 0x11a7 + tail];
    out.extend(parts.iter().take(if tail == 0 { 2 } else { 3 }).filter_map(|p| char::from_u32(*p)));
}

fn join(a: char, b: char) -> Option<char> {
    let (x, y) = (a as u32, b as u32);
    if (0x1100..0x1113).contains(&x) && (0x1161..0x1176).contains(&y) {
        return char::from_u32(0xac00 + ((x - 0x1100) * 21 + (y - 0x1161)) * 28);
    }
    if (0xac00..0xd7a4).contains(&x) && (x - 0xac00) % 28 == 0 && (0x11a8..0x11c3).contains(&y) {
        return char::from_u32(x + y - 0x11a7);
    }
    tables().compose.get(&(a, b)).copied()
}
