//! The text of plain and quoted scalars: folded lines and escapes.
use crate::js::text::slice;
use crate::yaml::fault::Fault;
use crate::yaml::token::{Kind, Token};

pub fn flow_text(token: Token) -> Result<String, Fault> {
    match token.kind {
        Kind::SingleQuoted => single_quoted(token),
        Kind::DoubleQuoted => double_quoted(token),
        _ => plain(token),
    }
}

fn plain(token: Token) -> Result<String, Fault> {
    let start = match token.source.chars().next() {
        Some(',') => "flow indicator character ,".into(),
        Some('%') => "directive indicator character %".into(),
        Some(mark @ ('|' | '>')) => format!("block scalar indicator {mark}"),
        Some(mark @ ('@' | '`')) => format!("reserved character {mark}"),
        _ => return Ok(fold_lines(token.source)),
    };
    Err(Fault::at(token.offset, format!("Plain value cannot start with {start}")))
}

fn single_quoted(token: Token) -> Result<String, Fault> {
    let text = token.source.get(1..).and_then(|rest| rest.strip_suffix('\''));
    let text = text.ok_or_else(|| Fault::at(token.end(), "Missing closing 'quote"))?;
    Ok(fold_lines(text).replace("''", "'"))
}

/// One line break is a space, and n + 1 line breaks are n of them. White space around them goes.
fn fold_lines(source: &str) -> String {
    let blank = [' ', '\t'];
    let mut lines = source.split('\n').peekable();
    let mut text = String::with_capacity(source.len());
    let mut separator = "";
    while let Some(line) = lines.next() {
        let is_last = lines.peek().is_none();
        let line = if is_last { line } else { line.strip_suffix('\r').unwrap_or(line).trim_end_matches(blank) };
        if separator.is_empty() {
            text.push_str(line);
            separator = " ";
            continue;
        }
        let line = line.trim_start_matches(blank);
        if is_last || !line.is_empty() {
            text.push_str(separator);
            text.push_str(line);
            separator = " ";
        } else if separator == "\n" {
            text.push('\n');
        } else {
            separator = "\n";
        }
    }
    text
}

/// Reads the escapes of a double-quoted scalar. It collects UTF-16 units, because an escape can be
/// half of a character.
struct Escapes<'t> {
    token: Token<'t>,
    bytes: &'t [u8],
    at: usize,
    units: Vec<u16>,
}

fn double_quoted(token: Token) -> Result<String, Fault> {
    let last = token.source.char_indices().next_back().map_or(0, |(i, _)| i);
    let mut reader = Escapes { token, bytes: token.source.as_bytes(), at: 1, units: Vec::new() };
    while reader.at < last {
        reader.next()?;
    }
    if last == 0 || !token.source.ends_with('"') {
        return Err(Fault::at(token.end(), "Missing closing \"quote"));
    }
    String::from_utf16(&reader.units).map_err(|_| token.fault("Half of a surrogate pair is not supported"))
}

impl Escapes<'_> {
    fn next(&mut self) -> Result<(), Fault> {
        let start = self.at;
        match self.bytes[start] {
            b'\\' => return self.escape(),
            b'\r' if self.is_newline() => self.at += 1,
            b'\n' => {
                while self.is_newline() || self.is_blank() {
                    self.at += 1;
                }
                let more = self.bytes[start + 1..self.at].iter().filter(|byte| **byte == b'\n').count();
                self.units.extend(std::iter::repeat_n(u16::from(b'\n'), more));
                if more == 0 {
                    self.units.push(b' '.into());
                }
            }
            b' ' | b'\t' => {
                self.skip_blank();
                if !self.is_newline() {
                    self.push_from(start);
                }
            }
            _ => {
                let ends = |byte: &u8| matches!(byte, b'\\' | b'\r' | b'\n' | b' ' | b'\t' | b'"');
                self.at += 1 + self.bytes[start + 1..].iter().take_while(|byte| !ends(byte)).count();
                self.push_from(start);
            }
        }
        Ok(())
    }

    fn is_blank(&self) -> bool {
        matches!(self.bytes.get(self.at), Some(b' ' | b'\t'))
    }

    fn is_newline(&self) -> bool {
        matches!(self.bytes.get(self.at..), Some([b'\n', ..] | [b'\r', b'\n', ..]))
    }

    fn skip_blank(&mut self) {
        while self.is_blank() {
            self.at += 1;
        }
    }

    fn push_from(&mut self, start: usize) {
        self.units.extend(self.token.source.get(start..self.at).unwrap_or("").encode_utf16());
    }

    fn escape(&mut self) -> Result<(), Fault> {
        self.at += 1;
        if self.is_newline() {
            self.at += if self.bytes.get(self.at) == Some(&b'\r') { 2 } else { 1 };
            self.skip_blank();
            return Ok(());
        }
        let unit = match self.bytes.get(self.at) {
            Some(b'0') => 0,
            Some(b'a') => 0x07,
            Some(b'b') => 0x08,
            Some(b'e') => 0x1b,
            Some(b'f') => 0x0c,
            Some(b'n') => 0x0a,
            Some(b'r') => 0x0d,
            Some(b't' | b'\t') => 0x09,
            Some(b'v') => 0x0b,
            Some(b'N') => 0x85,
            Some(b'_') => 0xa0,
            Some(b'L') => 0x2028,
            Some(b'P') => 0x2029,
            Some(byte @ (b' ' | b'"' | b'/' | b'\\')) => u16::from(*byte),
            Some(b'x') => return self.code(2),
            Some(b'u') => return self.code(4),
            Some(b'U') => return self.code(8),
            _ => return Err(self.invalid(1)),
        };
        self.units.push(unit);
        self.at += 1;
        Ok(())
    }

    fn code(&mut self, length: usize) -> Result<(), Fault> {
        let digits = self.token.source.get(self.at + 1..self.at + 1 + length);
        let digits = digits.filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let code = digits.and_then(|digits| u32::from_str_radix(digits, 16).ok());
        let code = code.ok_or_else(|| self.invalid(1 + length))?;
        match (u16::try_from(code), char::from_u32(code)) {
            (Ok(unit), _) => self.units.push(unit),
            (_, Some(c)) => self.units.extend(c.encode_utf16(&mut [0; 2]).iter()),
            _ => return Err(Fault::new(format!("Invalid code point {code}"))),
        }
        self.at += 1 + length;
        Ok(())
    }

    /// The error for an escape whose `\` stands before the current place.
    fn invalid(&self, length: usize) -> Fault {
        let escape = slice(&self.token.source[self.at - 1..], 0, 1 + length);
        Fault::at(self.token.offset + self.at - 1, format!("Invalid escape sequence {escape}"))
    }
}
