//! Sets of UTF-16 units: `\d`, `\w`, `\s`, `.` and `[…]`.
use std::sync::Arc;

const DIGIT: &[(char, char)] = &[('0', '9')];
const WORD: &[(char, char)] = &[('0', '9'), ('A', 'Z'), ('_', '_'), ('a', 'z')];
const LINE_END: &[(char, char)] = &[('\n', '\n'), ('\r', '\r'), ('\u{2028}', '\u{2029}')];
const SPACE: &[(char, char)] = &[
    ('\t', '\r'),
    (' ', ' '),
    ('\u{a0}', '\u{a0}'),
    ('\u{1680}', '\u{1680}'),
    ('\u{2000}', '\u{200a}'),
    ('\u{2028}', '\u{2029}'),
    ('\u{202f}', '\u{202f}'),
    ('\u{205f}', '\u{205f}'),
    ('\u{3000}', '\u{3000}'),
    ('\u{feff}', '\u{feff}'),
];

/// Sorted ranges with gaps between them. The budget counts a lookup as one step, so it has to
/// stay cheap for a very long `[…]` too.
#[derive(Clone, Debug)]
pub struct Units(Arc<[(u16, u16)]>);

impl Units {
    /// Takes ranges in any order. One that ends before it starts holds nothing.
    pub fn new(mut ranges: Vec<(u16, u16)>) -> Self {
        ranges.retain(|(from, to)| from <= to);
        ranges.sort_unstable();
        ranges.dedup_by(|next, last| {
            let touches = u32::from(next.0) <= u32::from(last.1) + 1;
            if touches {
                last.1 = last.1.max(next.1);
            }
            touches
        });
        Self(ranges.into())
    }

    /// `\d`, `\w`, `\s` or the opposite of one, by its letter.
    pub fn named(letter: char) -> Option<Self> {
        let units = match letter.to_ascii_lowercase() {
            'd' => Self::of(DIGIT),
            'w' => Self::of(WORD),
            's' => Self::of(SPACE),
            _ => return None,
        };
        Some(if letter.is_ascii_uppercase() { units.negated() } else { units })
    }

    /// `.`
    pub fn any() -> Self {
        Self::of(LINE_END).negated()
    }

    fn of(ranges: &[(char, char)]) -> Self {
        Self::new(ranges.iter().map(|(from, to)| (*from as u16, *to as u16)).collect())
    }

    /// Every unit that is not in this set.
    pub fn negated(&self) -> Self {
        let starts = std::iter::once(0).chain(self.0.iter().map(|(_, to)| u32::from(*to) + 1));
        let ends = self.0.iter().map(|(from, _)| u32::from(*from)).chain([0x1_0000]);
        let gaps = starts.zip(ends).filter(|(start, end)| start < end);
        Self(gaps.map(|(start, end)| (start as u16, (end - 1) as u16)).collect())
    }

    pub fn ranges(&self) -> &[(u16, u16)] {
        &self.0
    }

    pub fn contains(&self, unit: u16) -> bool {
        let next = self.0.partition_point(|(_, to)| *to < unit);
        self.0.get(next).is_some_and(|(from, _)| *from <= unit)
    }
}
