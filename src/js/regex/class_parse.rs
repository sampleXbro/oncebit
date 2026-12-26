//! Character classes: `[…]`.
use super::node::{Class, Item, Node};
use super::parse::{Parser, Result};

impl Parser {
    /// The position is on `[`.
    pub(super) fn class(&mut self) -> Result<Node> {
        self.at += 1;
        let negated = self.is('^');
        self.at += usize::from(negated);
        let mut items = Vec::new();
        while self.current().is_some() && !self.is(']') {
            let from = self.class_atom(&mut items)?;
            if !self.is('-') {
                single(from, &mut items);
                continue;
            }
            self.at += 1;
            if self.current().is_none() {
                break;
            }
            if self.is(']') {
                single(from, &mut items);
                single(Some('-' as u32), &mut items);
                break;
            }
            let to = self.class_atom(&mut items)?;
            match (from, to) {
                (Some(from), Some(to)) if from > to => return Err("Range out of order in character class".into()),
                (Some(from), Some(to)) => range(from, to, &mut items),
                _ if self.unicode => return Err("Invalid character class".into()),
                _ => [from, Some('-' as u32), to].into_iter().for_each(|unit| single(unit, &mut items)),
            }
        }
        if self.current().is_none() {
            return Err("Unterminated character class".into());
        }
        self.at += 1;
        Ok(Node::Class(Class { negated, items }))
    }

    /// One member; `None` when it was a whole class such as `\d`, already added.
    fn class_atom(&mut self, items: &mut Vec<Item>) -> Result<Option<u32>> {
        if !self.is('\\') {
            self.at += 1;
            return Ok(Some(self.input[self.at - 1]));
        }
        match self.ahead(1) {
            None => return Err("\\ at end of pattern".into()),
            Some('b') => {
                self.at += 2;
                return Ok(Some(8));
            }
            Some('-') if self.unicode => {
                self.at += 2;
                return Ok(Some('-' as u32));
            }
            Some(next) => {
                if let Some(item) = self.class_escape(next)? {
                    items.push(item);
                    return Ok(None);
                }
            }
        }
        self.character_escape(true).map(Some)
    }
}

fn single(unit: Option<u32>, items: &mut Vec<Item>) {
    if let Some(unit) = unit {
        range(unit, unit, items);
    }
}

fn range(from: u32, to: u32, items: &mut Vec<Item>) {
    let clamp = |unit: u32, inner: u32| char::from_u32(unit).or(char::from_u32(inner));
    if let (Some(from), Some(to)) = (clamp(from, 0xe000), clamp(to, 0xd7ff)) {
        items.push(Item::Range(from, to));
    }
}
