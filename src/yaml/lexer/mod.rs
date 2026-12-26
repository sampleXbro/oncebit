//! Cuts a YAML text into tokens. What a character means depends on the indentation and on the
//! brackets around it, so the lexer keeps track of both.
mod scalars;
mod states;

use super::token::{Kind, Token};

/// Where the next token is read from.
enum State {
    /// Between documents.
    Stream,
    Document,
    Flow,
}

struct Lexer<'t> {
    text: &'t str,
    bytes: &'t [u8],
    pos: usize,
    tokens: Vec<Token<'t>>,
    /// The next `\n` at or after `pos`, or the end of the text.
    newline: usize,
    /// The indentation of the current line, with its `- `, `? ` and `: `.
    indent: usize,
    /// The indentation that the next lines of a scalar need.
    indent_next: usize,
    /// How many flow collections are open.
    flow_level: usize,
    /// Whether a `:` may follow directly in a flow collection.
    flow_key: bool,
}

pub fn lex(text: &str) -> Vec<Token<'_>> {
    let mut lexer = Lexer {
        text,
        bytes: text.as_bytes(),
        pos: 0,
        tokens: Vec::new(),
        newline: text.find('\n').unwrap_or(text.len()),
        indent: 0,
        indent_next: 0,
        flow_level: 0,
        flow_key: false,
    };
    let mut state = State::Stream;
    while lexer.pos < text.len() {
        state = match state {
            State::Stream => lexer.stream(),
            State::Document => lexer.document(),
            State::Flow => lexer.flow(),
        };
    }
    lexer.tokens
}

/// White space, a line break or the end of the text.
fn is_empty(byte: Option<u8>) -> bool {
    matches!(byte, None | Some(b' ' | b'\n' | b'\r' | b'\t'))
}

fn is_flow_mark(byte: Option<u8>) -> bool {
    matches!(byte, Some(b',' | b'[' | b']' | b'{' | b'}'))
}

fn ends_anchor(byte: Option<u8>) -> bool {
    is_empty(byte) || is_flow_mark(byte)
}

impl Lexer<'_> {
    fn at(&self, index: usize) -> Option<u8> {
        self.bytes.get(index).copied()
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.at(self.pos + ahead)
    }

    /// The first `byte` in a range.
    fn find(&self, byte: u8, from: usize, to: usize) -> Option<usize> {
        self.bytes.get(from..to)?.iter().position(|b| *b == byte).map(|i| from + i)
    }

    fn spaces_at(&self, at: usize) -> usize {
        self.bytes.iter().skip(at).take_while(|byte| **byte == b' ').count()
    }

    /// The `\n` of a line break that starts at `at`.
    fn newline_at(&self, at: usize) -> Option<usize> {
        match (self.at(at), self.at(at + 1)) {
            (Some(b'\n'), _) => Some(at),
            (Some(b'\r'), Some(b'\n')) => Some(at + 1),
            _ => None,
        }
    }

    /// Whether a line with `---` or `...` starts at `at`.
    fn is_marker(&self, at: usize) -> bool {
        matches!(self.bytes.get(at..at + 3), Some(b"---" | b"...")) && is_empty(self.at(at + 3))
    }

    /// The end of the current line without its line break.
    fn line_end(&mut self) -> usize {
        if self.newline < self.pos {
            self.newline = self.find(b'\n', self.pos, self.bytes.len()).unwrap_or(self.bytes.len());
        }
        let end = self.newline;
        let has_return = end > self.pos && self.newline_at(end - 1) == Some(end);
        end - usize::from(has_return)
    }

    /// The next byte, if it is still in the current line.
    fn next_in_line(&mut self) -> Option<u8> {
        let end = self.line_end();
        self.peek(0).filter(|_| self.pos < end)
    }

    /// Adds a token without text.
    fn mark(&mut self, kind: Kind) {
        self.tokens.push(Token { kind, offset: self.pos, indent: 0, source: "" });
    }

    /// Adds a plain scalar, which may be empty.
    fn push_plain(&mut self, end: usize) {
        self.push(Kind::Plain, end);
    }

    /// Adds the token up to `end`, unless there is nothing.
    fn push_to(&mut self, end: usize) {
        if let Some(source) = self.text.get(self.pos..end).filter(|source| !source.is_empty()) {
            self.push(Kind::of(source), end);
        }
    }

    fn push(&mut self, kind: Kind, end: usize) {
        let source = self.text.get(self.pos..end).unwrap_or("");
        self.tokens.push(Token { kind, offset: self.pos, indent: 0, source });
        self.pos += source.len();
    }

    fn push_until(&mut self, stop: impl Fn(Option<u8>) -> bool) {
        let mut end = self.pos;
        while !stop(self.at(end)) {
            end += 1;
        }
        self.push_to(end);
    }

    fn push_spaces(&mut self, tabs: bool) {
        self.push_until(|byte| !(byte == Some(b' ') || tabs && byte == Some(b'\t')));
    }

    fn push_line(&mut self) {
        let end = self.line_end();
        self.push_to(end);
    }

    fn push_newline(&mut self) {
        if let Some(newline) = self.newline_at(self.pos) {
            self.push_to(newline + 1);
        }
    }
}
