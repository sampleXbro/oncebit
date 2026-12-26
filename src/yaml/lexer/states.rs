//! What follows in each state of the lexer.
use super::{ends_anchor, is_empty, is_flow_mark, Lexer, State};
use crate::yaml::token::Kind;

impl Lexer<'_> {
    pub fn stream(&mut self) -> State {
        if self.text[self.pos..].starts_with('\u{feff}') {
            self.push_to(self.pos + '\u{feff}'.len_utf8());
        }
        let line = &self.text[self.pos..self.line_end()];
        if line.starts_with('%') {
            let comment = [" #", "\t#"].iter().filter_map(|mark| line.find(mark)).min();
            let directive = line[..comment.unwrap_or(line.len())].trim_end_matches([' ', '\t']);
            self.push_to(self.pos + directive.len());
            self.push_spaces(true);
            self.push_line();
            return State::Stream;
        }
        let content = line.trim_start_matches([' ', '\t']);
        if content.is_empty() || content.starts_with('#') {
            self.push_spaces(true);
            self.push_line();
            self.push_newline();
            return State::Stream;
        }
        self.mark(Kind::DocMode);
        self.line_start()
    }

    pub fn line_start(&mut self) -> State {
        if self.is_marker(self.pos) {
            let is_start = self.peek(0) == Some(b'-');
            self.push_to(self.pos + 3);
            self.indent = 0;
            self.indent_next = 0;
            return if is_start { State::Document } else { State::Stream };
        }
        self.indent = self.spaces_at(self.pos);
        self.push_spaces(false);
        if self.indent_next > self.indent && !self.is_one_character() {
            self.indent_next = self.indent;
        }
        while matches!(self.peek(0), Some(b'-' | b'?' | b':')) && is_empty(self.peek(1)) {
            let start = self.pos;
            self.push_to(start + 1);
            self.push_spaces(true);
            self.indent_next = self.indent + 1;
            self.indent += self.pos - start;
        }
        State::Document
    }

    /// Whether white space or the end follows the next UTF-16 unit.
    fn is_one_character(&self) -> bool {
        let first = self.text[self.pos..].chars().next();
        first.is_none_or(|first| first.len_utf16() == 1 && is_empty(self.peek(first.len_utf8())))
    }

    pub fn document(&mut self) -> State {
        self.push_spaces(true);
        self.push_indicators();
        match self.next_in_line() {
            None | Some(b'#') => {
                self.push_line();
                self.push_newline();
                self.line_start()
            }
            Some(b'{' | b'[') => {
                self.push_to(self.pos + 1);
                self.flow_key = false;
                self.flow_level = 1;
                State::Flow
            }
            Some(b'}' | b']') => {
                self.push_to(self.pos + 1);
                State::Document
            }
            Some(b'*') => {
                self.push_until(ends_anchor);
                State::Document
            }
            Some(b'"' | b'\'') => self.quoted_scalar(),
            Some(b'|' | b'>') => self.block_scalar(),
            Some(_) => self.plain_scalar(),
        }
    }

    pub fn flow(&mut self) -> State {
        if self.next_flow_line().is_some_and(|indent| self.leaves_flow(indent)) {
            self.flow_level = 0;
            self.mark(Kind::FlowBreak);
            return self.line_start();
        }
        while self.peek(0) == Some(b',') {
            self.push_to(self.pos + 1);
            self.push_spaces(true);
            self.flow_key = false;
        }
        self.push_indicators();
        match self.next_in_line() {
            None => {}
            Some(b'#') => self.push_line(),
            Some(b'{' | b'[') => {
                self.push_to(self.pos + 1);
                self.flow_key = false;
                self.flow_level += 1;
            }
            Some(b'}' | b']') => {
                self.push_to(self.pos + 1);
                self.flow_key = true;
                self.flow_level -= 1;
            }
            Some(b'*') => self.push_until(ends_anchor),
            Some(b'"' | b'\'') => {
                self.flow_key = true;
                return self.quoted_scalar();
            }
            Some(b':') if self.flow_key => {
                self.flow_key = false;
                self.push_to(self.pos + 1);
                self.push_spaces(true);
            }
            Some(_) => {
                self.flow_key = false;
                return self.plain_scalar();
            }
        }
        self.after_scalar()
    }

    /// Passes line breaks and white space. Gives the indentation when a new line has started.
    fn next_flow_line(&mut self) -> Option<usize> {
        let mut indent = None;
        loop {
            let start = self.pos;
            self.push_newline();
            if self.pos > start {
                self.indent = self.spaces_at(self.pos);
                indent = Some(self.indent);
                self.push_spaces(false);
            }
            self.push_spaces(true);
            if self.pos == start {
                return indent;
            }
        }
    }

    /// Whether the line is not indented enough for the open flow collection. Its last bracket may
    /// stand below the line that opened it.
    fn leaves_flow(&self, indent: usize) -> bool {
        let first = self.peek(0);
        let is_outside = indent < self.indent_next && first != Some(b'#');
        let is_end = indent + 1 == self.indent_next && self.flow_level == 1 && matches!(first, Some(b']' | b'}'));
        is_outside && !is_end || indent == 0 && self.is_marker(self.pos)
    }

    /// Anchors, tags and the marks `-`, `?` and `:`.
    fn push_indicators(&mut self) {
        loop {
            match self.peek(0) {
                Some(b'!') => self.push_tag(),
                Some(b'&') => self.push_until(ends_anchor),
                Some(b'-' | b'?' | b':') => {
                    let in_flow = self.flow_level > 0;
                    let next = self.peek(1);
                    if !is_empty(next) && !(in_flow && is_flow_mark(next)) {
                        return;
                    }
                    if in_flow { self.flow_key = false } else { self.indent_next = self.indent + 1 }
                    self.push_to(self.pos + 1);
                }
                _ => return,
            }
            self.push_spaces(true);
        }
    }

    fn push_tag(&mut self) {
        if self.peek(1) == Some(b'<') {
            let rest = self.bytes[self.pos..].iter();
            let len = rest.take_while(|byte| !is_empty(Some(**byte)) && **byte != b'>').count();
            return self.push_to(self.pos + len + usize::from(self.peek(len) == Some(b'>')));
        }
        let is_hex = |byte: Option<u8>| byte.is_some_and(|b| b.is_ascii_hexdigit());
        let mut end = self.pos + 1;
        loop {
            match self.at(end) {
                Some(b) if b.is_ascii_alphanumeric() || b"-#;/?:@&=+$_.!~*'()".contains(&b) => end += 1,
                Some(b'%') if is_hex(self.at(end + 1)) && is_hex(self.at(end + 2)) => end += 3,
                _ => return self.push_to(end),
            }
        }
    }
}
