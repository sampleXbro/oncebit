//! `JSON.parse` with the same accepted input and error texts as Node.js.
use super::json_error::{Fault, message};
use super::value::Json;

/// What is nested deeper is checked, but read as null: hostile data must not exhaust the stack.
const MAX_DEPTH: usize = 1000;

pub fn parse_json(text: &str) -> Result<Json, String> {
    parse_json_checked(text).map(|(value, _)| value)
}

/// Also reports whether the text held half of a surrogate pair (`"\ud83d"`), which Rust
/// text cannot carry: it is read as U+FFFD, so writing the value back would change it.
pub fn parse_json_checked(text: &str) -> Result<(Json, bool), String> {
    let mut p = Parser { text, bytes: text.as_bytes(), at: 0, lossy: false };
    let parsed = p.value(0).and_then(|value| {
        p.skip_space();
        if p.at < p.bytes.len() { Err(Fault::Trailing) } else { Ok(value) }
    });
    match parsed {
        Ok(value) => Ok((value, p.lossy)),
        Err(fault) => Err(message(text, p.at, fault)),
    }
}

pub(super) struct Parser<'a> {
    pub(super) text: &'a str,
    pub(super) bytes: &'a [u8],
    pub(super) at: usize,
    pub(super) lossy: bool,
}

impl Parser<'_> {
    pub(super) fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, Fault> {
        self.skip_space();
        match self.peek() {
            Some(b'"') => self.string().map(Json::Str),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b'[' | b'{') if depth >= MAX_DEPTH => self.skip_nested(),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.object(depth),
            _ => Err(Fault::Token),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, Fault> {
        for expected in word.bytes() {
            if self.peek() != Some(expected) {
                return Err(Fault::Token);
            }
            self.at += 1;
        }
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Json, Fault> {
        let mut items = Vec::new();
        let mut more = self.enter(b']');
        while more {
            items.push(self.value(depth + 1)?);
            more = self.has_next(b']')?;
        }
        Ok(Json::Arr(items))
    }

    fn object(&mut self, depth: usize) -> Result<Json, Fault> {
        let mut fields = Vec::new();
        let mut more = self.enter(b'}');
        while more {
            let key = self.key(if fields.is_empty() { Fault::FirstKey } else { Fault::NextKey })?;
            fields.push((key, self.value(depth + 1)?));
            more = self.has_next(b'}')?;
        }
        Ok(Json::Obj(fields.into_iter().collect()))
    }

    /// Checks an array or object without recursion. The value is not kept.
    fn skip_nested(&mut self) -> Result<Json, Fault> {
        let mut open = Vec::new();
        loop {
            self.skip_space();
            let close = match self.peek() {
                Some(b'[') => Some(b']'),
                Some(b'{') => Some(b'}'),
                _ => None,
            };
            match close {
                Some(close) if self.enter(close) => {
                    if close == b'}' {
                        self.key(Fault::FirstKey)?;
                    }
                    open.push(close);
                    continue;
                }
                Some(_) => {}
                None => drop(self.value(0)?),
            }
            // The value ended here, and maybe what it is in.
            while let Some(&close) = open.last() {
                if self.has_next(close)? {
                    if close == b'}' {
                        self.key(Fault::NextKey)?;
                    }
                    break;
                }
                open.pop();
            }
            if open.is_empty() {
                return Ok(Json::Null);
            }
        }
    }

    /// Steps over the opening bracket; false when the container is empty and ends here.
    fn enter(&mut self, close: u8) -> bool {
        self.at += 1;
        self.skip_space();
        let is_empty = self.peek() == Some(close);
        self.at += usize::from(is_empty);
        !is_empty
    }

    /// Steps over what comes after a value: a comma, or the closing bracket (false).
    fn has_next(&mut self, close: u8) -> Result<bool, Fault> {
        self.skip_space();
        let found = self.peek();
        if found != Some(b',') && found != Some(close) {
            return Err(if close == b']' { Fault::ArrayEnd } else { Fault::ObjectEnd });
        }
        self.at += 1;
        Ok(found == Some(b','))
    }

    fn key(&mut self, missing: Fault) -> Result<String, Fault> {
        self.skip_space();
        if self.peek() != Some(b'"') {
            return Err(missing);
        }
        let key = self.string()?;
        self.skip_space();
        if self.peek() != Some(b':') {
            return Err(Fault::Colon);
        }
        self.at += 1;
        Ok(key)
    }
}
