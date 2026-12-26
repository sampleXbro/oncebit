//! Reads the small parts of a pattern: numbers, escapes and `[…]`.
use super::ast::{Assert, Atom};
use super::units::Units;

/// A pattern and the position in it.
pub struct Reader {
    units: Vec<u16>,
    at: usize,
}

impl Reader {
    pub fn new(source: &str) -> Self {
        Self { units: source.encode_utf16().collect(), at: 0 }
    }

    pub fn take(&mut self) -> Option<u16> {
        let unit = self.units.get(self.at).copied();
        self.at += usize::from(unit.is_some());
        unit
    }

    /// The character `ahead` places on.
    pub fn peek(&self, ahead: usize) -> Option<char> {
        self.units.get(self.at + ahead).map(|unit| as_char(*unit))
    }

    pub fn skip(&mut self, c: char) -> bool {
        let found = self.peek(0) == Some(c);
        self.at += usize::from(found);
        found
    }

    /// Reads a part that may turn out to be something else. Then the position stays.
    pub fn attempt<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let start = self.at;
        let found = read(self);
        if found.is_none() {
            self.at = start;
        }
        found
    }

    /// Decimal digits; a number too large for a float is infinite.
    pub fn number(&mut self) -> Option<f64> {
        let digits: String = (0..).map_while(|n| self.peek(n).filter(char::is_ascii_digit)).collect();
        self.at += digits.len();
        digits.parse().ok()
    }

    /// The part behind a backslash, outside `[…]`.
    pub fn escape(&mut self) -> Option<Atom> {
        let letter = self.take()?;
        match as_char(letter) {
            // Back references.
            '1'..='9' | 'k' => None,
            c @ ('b' | 'B') => Some(Atom::Assert(Assert::Boundary { negated: c == 'B' })),
            c => Units::named(c).map(Atom::Class).or_else(|| self.escaped(letter).map(Atom::Unit)),
        }
    }

    /// The part behind `[`. The next `]` always closes it, so `[]` holds nothing.
    pub fn class(&mut self) -> Option<Units> {
        let negated = self.skip('^');
        let mut ranges = Vec::new();
        while !self.skip(']') {
            match self.attempt(Self::named_class) {
                Some(units) => ranges.extend_from_slice(units.ranges()),
                None => ranges.push(self.range()?),
            }
        }
        let units = Units::new(ranges);
        Some(if negated { units.negated() } else { units })
    }

    fn named_class(&mut self) -> Option<Units> {
        if self.skip('\\') { Units::named(as_char(self.take()?)) } else { None }
    }

    /// `a` or `a-z` in a class.
    fn range(&mut self) -> Option<(u16, u16)> {
        let from = self.member()?;
        if self.peek(1).is_none_or(|c| c == ']') || !self.skip('-') {
            return Some((from, from));
        }
        Some((from, self.member()?))
    }

    /// One unit of a class. At the end of a range `\d` is just the letter.
    fn member(&mut self) -> Option<u16> {
        let unit = self.take()?;
        if as_char(unit) != '\\' {
            return Some(unit);
        }
        let letter = self.take()?;
        if as_char(letter) == 'b' { Some(0x08) } else { self.escaped(letter) }
    }

    /// The unit that a backslash and `letter` stand for.
    fn escaped(&mut self, letter: u16) -> Option<u16> {
        Some(match as_char(letter) {
            't' => 0x09,
            'n' => 0x0a,
            'v' => 0x0b,
            'f' => 0x0c,
            'r' => 0x0d,
            '0' => 0,
            'c' => self.take().filter(|unit| as_char(*unit).is_ascii_alphabetic())? & 0x1f,
            // It looks like a code point, but without the `u` flag JavaScript reads it as text.
            'u' if self.peek(0) == Some('{') => return None,
            'u' => self.hex(4).unwrap_or(letter),
            'x' => self.hex(2).unwrap_or(letter),
            _ => letter,
        })
    }

    fn hex(&mut self, digits: usize) -> Option<u16> {
        self.attempt(|r| (0..digits).try_fold(0, |sum, _| Some(sum * 16 + as_char(r.take()?).to_digit(16)? as u16)))
    }
}

/// Half of a surrogate pair has no meaning in the syntax.
pub fn as_char(unit: u16) -> char {
    char::from_u32(u32::from(unit)).unwrap_or(char::REPLACEMENT_CHARACTER)
}
