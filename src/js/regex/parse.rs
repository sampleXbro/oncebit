//! Reads a pattern as Node.js does, including the old forgiving rules without the `u` flag.
use super::group::Frame;
use super::names::Names;
use super::node::{Node, Parsed};

/// Nesting below this level is checked but not kept, so the tree stays shallow.
const MAX_KEPT_DEPTH: usize = 200;
pub(super) const INFINITE: u32 = i32::MAX as u32;

pub(super) type Result<T> = std::result::Result<T, String>;

/// Why Node.js refuses `new RegExp(pattern)`, or `None` when it accepts it.
pub fn syntax_error(pattern: &str) -> Option<String> {
    parse(pattern, false).err()
}

pub(super) fn parse(pattern: &str, unicode: bool) -> Result<Parsed> {
    let input = if unicode { pattern.chars().map(u32::from).collect() } else { pattern.encode_utf16().map(u32::from).collect() };
    let mut p = Parser { input, at: 0, unicode, started: 0, total: 0, named: false, names: Names::default() };
    p.count_groups();
    let node = p.disjunction()?;
    p.names.check_references()?;
    Ok(Parsed { node, groups: p.started })
}

pub(super) struct Parser {
    pub input: Vec<u32>,
    pub at: usize,
    pub unicode: bool,
    /// Capture groups opened so far.
    pub started: usize,
    /// Capture groups in the whole pattern.
    pub total: usize,
    pub named: bool,
    pub names: Names,
}

impl Parser {
    pub(super) fn current(&self) -> Option<char> {
        self.ahead(0)
    }

    /// The character `n` places on; a lone surrogate reads as U+FFFD.
    pub(super) fn ahead(&self, n: usize) -> Option<char> {
        self.input.get(self.at + n).map(|u| char::from_u32(*u).unwrap_or('\u{fffd}'))
    }

    pub(super) fn is(&self, c: char) -> bool {
        self.current() == Some(c)
    }

    fn count_groups(&mut self) {
        let mut at = 0;
        let is = |i: usize, c: char| self.input.get(i) == Some(&(c as u32));
        while at < self.input.len() {
            if is(at, '\\') {
                at += 1;
            } else if is(at, '[') {
                at += 1;
                while at < self.input.len() && !is(at, ']') {
                    at += if is(at, '\\') { 2 } else { 1 };
                }
            } else if is(at, '(') {
                let name = is(at + 1, '?') && is(at + 2, '<') && !is(at + 3, '=') && !is(at + 3, '!');
                self.named |= name;
                self.total += usize::from(name || !is(at + 1, '?'));
            }
            at += 1;
        }
    }

    fn disjunction(&mut self) -> Result<Node> {
        let mut stack = vec![Frame::root()];
        loop {
            let depth = stack.len();
            let frame = stack.last_mut().ok_or("Unterminated group")?;
            let atom = match self.current() {
                None if depth > 1 => return Err("Unterminated group".into()),
                None => return Ok(stack.remove(0).finish()),
                Some(')') => {
                    if depth == 1 {
                        return Err("Unmatched ')'".into());
                    }
                    self.at += 1;
                    let closed = stack.pop().ok_or("Unmatched ')'")?;
                    self.names.close(&closed, &stack)?;
                    let node = if depth > MAX_KEPT_DEPTH { Node::Unsupported("deep nesting") } else { closed.close() };
                    let Some(parent) = stack.last_mut() else { return Err("Unmatched ')'".into()) };
                    parent.push(node);
                    self.quantifier(parent)?;
                    continue;
                }
                Some('|') => {
                    self.at += 1;
                    frame.next_alternative();
                    continue;
                }
                Some('*' | '+' | '?') => return Err("Nothing to repeat".into()),
                Some(edge @ ('^' | '$')) => {
                    self.at += 1;
                    frame.push(if edge == '^' { Node::Start } else { Node::End });
                    continue;
                }
                Some('(') => {
                    let opened = self.open_group()?;
                    stack.push(opened);
                    continue;
                }
                Some('\\') if matches!(self.ahead(1), Some('b' | 'B')) => {
                    frame.push(Node::Boundary { negated: self.ahead(1) == Some('B') });
                    self.at += 2;
                    continue;
                }
                Some('.') => {
                    self.at += 1;
                    Node::Any
                }
                Some('[') => self.class()?,
                Some('\\') => self.atom_escape(&stack)?,
                Some('{') if self.interval().is_some() => return Err("Nothing to repeat".into()),
                Some('{' | '}' | ']') if self.unicode => return Err("Lone quantifier brackets".into()),
                Some(_) => {
                    let unit = self.input[self.at];
                    self.at += 1;
                    char::from_u32(unit).map_or(Node::Unsupported("half of a surrogate pair"), Node::Char)
                }
            };
            let Some(frame) = stack.last_mut() else { return Err("Unterminated group".into()) };
            frame.push(atom);
            self.quantifier(frame)?;
        }
    }

    /// Apply `*`, `+`, `?` or `{…}` to the last item of the frame.
    fn quantifier(&mut self, frame: &mut Frame) -> Result<()> {
        let sign = match self.current() {
            Some('*') => Some((0, INFINITE)),
            Some('+') => Some((1, INFINITE)),
            Some('?') => Some((0, 1)),
            _ => None,
        };
        let (min, max) = match sign {
            Some(range) => {
                self.at += 1;
                range
            }
            None if !self.is('{') => return Ok(()),
            None => match self.interval() {
                Some((min, max)) if max < min => return Err("numbers out of order in {} quantifier".into()),
                Some(range) => range,
                None if self.unicode => return Err("Incomplete quantifier".into()),
                None => return Ok(()),
            },
        };
        let greedy = !self.is('?');
        self.at += usize::from(!greedy);
        frame.repeat(min, (max < INFINITE).then_some(max), greedy, self.unicode)
    }

    /// `{n}`, `{n,}` or `{n,m}`; anything else leaves the position unchanged.
    fn interval(&mut self) -> Option<(u32, u32)> {
        let start = self.at;
        self.at += 1;
        let parsed = self.interval_body();
        if parsed.is_none() {
            self.at = start;
        }
        parsed
    }

    fn interval_body(&mut self) -> Option<(u32, u32)> {
        let min = self.digits()?;
        let max = if self.is(',') {
            self.at += 1;
            if self.is('}') { INFINITE } else { self.digits()? }
        } else {
            min
        };
        let closed = self.is('}');
        self.at += usize::from(closed);
        closed.then_some((min, max))
    }

    fn digits(&mut self) -> Option<u32> {
        let first = self.at;
        let mut value: u32 = 0;
        while let Some(digit) = self.current().and_then(|c| c.to_digit(10)) {
            value = value.saturating_mul(10).saturating_add(digit).min(INFINITE);
            self.at += 1;
        }
        (self.at > first).then_some(value)
    }
}
