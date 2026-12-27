//! Changes one member of an object in the text of a JSON file. Everything else keeps its bytes.
use crate::js::{Json, to_json_pretty};
use std::ops::Range;

/// The text of an object with a new value for one of its members, or with the member at its end.
pub(super) fn with_member(text: &str, name: &str, value: &Json) -> Result<String, String> {
    let line_end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let unit = indent(text);
    let value = indented(value, unit).replace('\n', &format!("{line_end}{unit}"));
    let members = members(text);
    let mut same = members.iter().filter(|(key, _)| *key == name);
    if let Some((_, place)) = same.next() {
        // Only the last one of two would come back.
        if let Some(twice) = same.next().map(|_| name).or_else(|| named_twice(&text[place.clone()])) {
            return Err(format!("it holds `{twice}` twice"));
        }
        return Ok(format!("{}{value}{}", &text[..place.start], &text[place.end..]));
    }
    let close = text.rfind('}').ok_or("it does not hold an object")?;
    let head = text[..close].trim_end();
    let comma = if members.is_empty() { "" } else { "," };
    Ok(format!("{head}{comma}{line_end}{unit}\"{name}\": {value}{line_end}{}", &text[close..]))
}

/// What the file puts in front of its first member.
fn indent(text: &str) -> &str {
    let line = text.lines().skip(1).find(|line| line.trim_start().starts_with('"')).unwrap_or_default();
    Some(&line[..line.len() - line.trim_start().len()]).filter(|indent| !indent.is_empty()).unwrap_or("  ")
}

/// The value with `unit` for each step. A text in JSON never goes over the end of a line.
fn indented(value: &Json, unit: &str) -> String {
    let line = |line: &str| {
        let text = line.trim_start_matches(' ');
        unit.repeat((line.len() - text.len()) / 2) + text
    };
    to_json_pretty(value).split('\n').map(line).collect::<Vec<_>>().join("\n")
}

/// The place behind the string of valid JSON that starts at `at`.
fn string_end(bytes: &[u8], mut at: usize) -> usize {
    at += 1;
    while bytes[at] != b'"' {
        at += if bytes[at] == b'\\' { 2 } else { 1 };
    }
    at + 1
}

/// The members of the object in valid JSON: each key as it is written, and the place of its value.
fn members(text: &str) -> Vec<(&str, Range<usize>)> {
    let (mut found, mut depth, mut key, mut start) = (Vec::new(), 0, None, None);
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let from = at;
        at += 1;
        match bytes[from] {
            b'"' => {
                at = string_end(bytes, from);
                if depth == 1 && start.is_none() {
                    key = Some(&text[from + 1..at - 1]);
                }
            }
            b':' if depth == 1 => start = Some(at),
            b',' | b'}' if depth == 1 => {
                if let (Some(key), Some(start)) = (key.take(), start.take()) {
                    let value = &text[start..from];
                    let start = start + value.len() - value.trim_start().len();
                    found.push((key, start..start + value.trim().len()));
                }
                depth -= i32::from(bytes[from] == b'}');
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            _ => {}
        }
    }
    found
}

/// A key that some object in valid JSON holds twice.
fn named_twice(text: &str) -> Option<&str> {
    let (mut open, mut at) = (Vec::<Vec<&str>>::new(), 0);
    let bytes = text.as_bytes();
    while at < bytes.len() {
        let from = at;
        at += 1;
        match bytes[from] {
            b'"' => {
                at = string_end(bytes, from);
                let (key, keys) = (&text[from + 1..at - 1], open.last_mut());
                if let Some(keys) = keys.filter(|_| text[at..].trim_start().starts_with(':')) {
                    if keys.contains(&key) {
                        return Some(key);
                    }
                    keys.push(key);
                }
            }
            b'{' => open.push(Vec::new()),
            b'}' => drop(open.pop()),
            _ => {}
        }
    }
    None
}
