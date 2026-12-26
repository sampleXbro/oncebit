//! Scalars go on over several lines as long as these are indented enough.
use super::{is_empty, is_flow_mark, Lexer, State};

impl Lexer<'_> {
    pub fn after_scalar(&self) -> State {
        if self.flow_level > 0 { State::Flow } else { State::Document }
    }

    /// Where a scalar goes on in the line that starts at `line`, if it does.
    fn continue_scalar(&self, line: usize) -> Option<usize> {
        if self.indent_next == 0 {
            return if self.is_marker(line) { None } else { Some(line) };
        }
        let indent = self.spaces_at(line);
        self.newline_at(line + indent).or((indent >= self.indent_next).then_some(line + indent))
    }

    pub fn quoted_scalar(&mut self) -> State {
        let end = match self.closing_quote() {
            Some(quote) => self.outdented_line(quote).unwrap_or(quote + 1),
            None => self.bytes.len(),
        };
        self.push_to(end);
        self.after_scalar()
    }

    fn closing_quote(&self) -> Option<usize> {
        let quote = self.peek(0)?;
        let mut at = self.pos + 1;
        loop {
            match self.at(at)? {
                b'\\' if quote == b'"' => at += 2,
                byte if byte != quote => at += 1,
                b'\'' if self.at(at + 1) == Some(b'\'') => at += 2,
                _ => return Some(at),
            }
        }
    }

    /// The end of the last line before one that is not indented enough.
    fn outdented_line(&self, to: usize) -> Option<usize> {
        let mut from = self.pos;
        loop {
            let newline = self.find(b'\n', from, to)?;
            match self.continue_scalar(newline + 1) {
                Some(next) => from = next,
                None => return Some(newline - usize::from(self.newline_at(newline - 1) == Some(newline))),
            }
        }
    }

    pub fn plain_scalar(&mut self) -> State {
        let ends_flow = |byte| self.flow_level > 0 && is_flow_mark(byte);
        let mut end = self.pos;
        let mut at = self.pos;
        while let Some(byte) = self.at(at) {
            let next = self.at(at + 1);
            if !is_empty(Some(byte)) {
                if ends_flow(Some(byte)) || byte == b':' && (is_empty(next) || ends_flow(next)) {
                    break;
                }
                at += 1;
                end = at;
                continue;
            }
            let newline = self.newline_at(at);
            at = newline.unwrap_or(at) + 1;
            // A `\r` alone does not break a line.
            if byte == b'\r' && newline.is_none() {
                end = at;
            }
            if self.at(at) == Some(b'#') || ends_flow(self.at(at)) {
                break;
            }
            if newline.is_some() {
                match self.continue_scalar(at) {
                    // One step back: a `#` after white space starts a comment.
                    Some(next) => at = at.max(next - 1),
                    None => break,
                }
            }
        }
        self.push_plain(end);
        self.after_scalar()
    }

    pub fn block_scalar(&mut self) -> State {
        let marks = self.bytes[self.pos + 1..].iter().take_while(|byte| matches!(byte, b'+' | b'-' | b'1'..=b'9'));
        let is_kept = marks.clone().any(|byte| *byte == b'+');
        let explicit = marks.filter(|byte| byte.is_ascii_digit()).last().map(|digit| usize::from(digit - b'1'));
        self.push_until(|byte| is_empty(byte) || byte == Some(b'#'));
        self.push_spaces(true);
        self.push_line();
        self.push_newline();

        let mut newline = self.pos - 1;
        let mut indent = self.spaces_at(self.pos);
        while let Some(next) = self.newline_at(newline + 1 + indent) {
            newline = next;
            indent = self.spaces_at(newline + 1);
        }
        if indent >= self.indent_next {
            self.indent_next = explicit.map_or(indent, |extra| extra + self.indent_next.max(1));
            while let Some(from) = self.continue_scalar(newline + 1) {
                newline = self.find(b'\n', from, self.bytes.len()).unwrap_or(self.bytes.len());
                if newline == self.bytes.len() {
                    break;
                }
            }
        }
        let end = self.block_end(newline, if is_kept { None } else { Some(indent) });
        self.push_plain(end);
        self.line_start()
    }

    /// The end of a block scalar whose last line ends at `newline`. Empty lines at its end that have
    /// at most `drop` spaces do not belong to it.
    fn block_end(&self, newline: usize, drop: Option<usize>) -> usize {
        // Tabs that stand too far left stay in the text, where they are an error.
        let tab = newline + 1 + self.spaces_at(newline + 1);
        if self.at(tab) == Some(b'\t') {
            return tab + self.bytes[tab..].iter().take_while(|byte| is_empty(Some(**byte))).count();
        }
        let mut content = self.text.get(self.pos..newline).unwrap_or("");
        let mut end = (newline + 1).min(self.text.len());
        while let (Some(indent), Some((before, line))) = (drop, content.rsplit_once('\n')) {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.len() > indent || line.bytes().any(|byte| byte != b' ') {
                break;
            }
            content = before;
            end = self.pos + before.len() + 1;
        }
        end
    }
}
