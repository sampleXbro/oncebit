//! Escapes outside and inside character classes.
use super::group::Frame;
use super::node::{Class, Item, Node, Property};
use super::parse::{Parser, Result};

impl Parser {
    /// The position is on a backslash that does not start `\b` or `\B`.
    pub(super) fn atom_escape(&mut self, stack: &[Frame]) -> Result<Node> {
        let next = self.ahead(1).ok_or("\\ at end of pattern")?;
        if let Some(item) = self.class_escape(next)? {
            return Ok(Node::Class(Class { negated: false, items: vec![item] }));
        }
        match next {
            '1'..='9' => {
                if let Some(slot) = self.back_reference() {
                    let inside = stack.iter().any(|frame| frame.is_capture(slot));
                    return Ok(if inside { Node::Empty } else { Node::Unsupported("a back reference") });
                }
                if self.unicode {
                    return Err("Invalid escape".into());
                }
            }
            'k' if self.unicode || self.named => {
                self.at += 2;
                if !self.is('<') {
                    return Err("Invalid named reference".into());
                }
                self.at += 1;
                let name = self.group_name()?;
                if stack.iter().any(|frame| frame.is_named(&name)) {
                    return Ok(Node::Empty);
                }
                self.names.references.push(name);
                return Ok(Node::Unsupported("a named reference"));
            }
            _ => {}
        }
        let code = self.character_escape(false)?;
        Ok(char::from_u32(code).map_or(Node::Unsupported("half of a surrogate pair"), Node::Char))
    }

    /// `\3` refers to a group only when the pattern has that many.
    fn back_reference(&mut self) -> Option<usize> {
        let digits: String = (1..).map_while(|n| self.ahead(n).filter(char::is_ascii_digit)).take(6).collect();
        let slot = digits.parse::<usize>().ok().filter(|slot| *slot <= self.total)?;
        self.at += 1 + digits.len();
        Some(slot)
    }

    /// `\d`, `\s`, `\w`, their opposites and, with the `u` flag, `\p{…}`.
    pub(super) fn class_escape(&mut self, next: char) -> Result<Option<Item>> {
        let item = match next {
            'd' | 'D' => Item::Digit { negated: next == 'D' },
            's' | 'S' => Item::Space { negated: next == 'S' },
            'w' | 'W' => Item::Word { negated: next == 'W' },
            'p' | 'P' if self.unicode => {
                self.at += 2;
                return self.property(next == 'P').map(Some);
            }
            _ => return Ok(None),
        };
        self.at += 2;
        Ok(Some(item))
    }

    fn property(&mut self, negated: bool) -> Result<Item> {
        let rest: String = (0..).map_while(|n| self.ahead(n)).take_while(|c| *c != '}').take(40).collect();
        let name = match rest.as_str() {
            "{Cc" => Property::Control,
            "{Cf" => Property::Format,
            "{Zl" => Property::LineSeparator,
            "{Zp" => Property::ParagraphSeparator,
            "{M" => Property::Mark,
            _ => return Err("Invalid property name".into()),
        };
        self.at += rest.chars().count() + 1;
        Ok(Item::Property { name, negated })
    }

    pub(super) fn character_escape(&mut self, in_class: bool) -> Result<u32> {
        let c = self.input[self.at + 1];
        self.at += 2;
        let code = match char::from_u32(c).unwrap_or('\u{fffd}') {
            'f' => 0xc,
            'n' => 0xa,
            'r' => 0xd,
            't' => 0x9,
            'v' => 0xb,
            'c' => return self.control_escape(in_class),
            '0'..='7' if !self.unicode => {
                self.at -= 1;
                self.octal()
            }
            '0' if !self.current().is_some_and(|d| d.is_ascii_digit()) => 0,
            '0'..='9' if self.unicode => return Err(if in_class { "Invalid class escape" } else { "Invalid decimal escape" }.into()),
            'x' => match self.hex(2) {
                Some(code) => code,
                None if self.unicode => return Err("Invalid escape".into()),
                None => c,
            },
            'u' => match self.unicode_escape(self.unicode) {
                Some(code) => code,
                None if self.unicode => return Err("Invalid Unicode escape".into()),
                None => c,
            },
            'k' if self.named => return Err("Invalid escape".into()),
            other if self.unicode && !"^$\\.*+?()[]{}|/".contains(other) => return Err("Invalid escape".into()),
            _ => c,
        };
        Ok(code)
    }

    fn control_escape(&mut self, in_class: bool) -> Result<u32> {
        let letter = self.current();
        let loose = in_class && letter.is_some_and(|c| c.is_ascii_digit() || c == '_');
        match letter {
            Some(c) if c.is_ascii_alphabetic() || (loose && !self.unicode) => {
                self.at += 1;
                Ok(c as u32 & 0x1f)
            }
            _ if self.unicode => Err("Invalid Unicode escape".into()),
            _ => {
                // The backslash stands for itself and `c` is read again.
                self.at -= 1;
                Ok('\\' as u32)
            }
        }
    }

    /// Up to three octal digits with a value below 256.
    fn octal(&mut self) -> u32 {
        let mut value = 0;
        for _ in 0..3 {
            match self.current().and_then(|c| c.to_digit(8)) {
                Some(digit) if value < 32 => value = value * 8 + digit,
                _ => break,
            }
            self.at += 1;
        }
        value
    }

    fn hex(&mut self, count: usize) -> Option<u32> {
        let digits: Option<Vec<u32>> = (0..count).map(|n| self.ahead(n)?.to_digit(16)).collect();
        let value = digits?.into_iter().fold(0, |sum, digit| sum * 16 + digit);
        self.at += count;
        Some(value)
    }

    /// Behind `\u`: four hex digits or, when `braces` is set, `{…}`.
    pub(super) fn unicode_escape(&mut self, braces: bool) -> Option<u32> {
        if !braces || !self.is('{') {
            return self.hex(4);
        }
        let digits: String = (1..).map_while(|n| self.ahead(n).filter(char::is_ascii_hexdigit)).take(9).collect();
        let closed = self.ahead(digits.len() + 1) == Some('}');
        let code = u32::from_str_radix(&digits, 16).ok().filter(|code| closed && *code <= 0x10_ffff)?;
        self.at += digits.len() + 2;
        Some(code)
    }
}
