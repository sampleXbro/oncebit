//! Turns a parsed pattern into states (Thompson's construction).
use super::ast::{Atom, Group, Item, Times};
use super::nfa::{LinearMatcher, State};

/// Counted repeats make a large automaton out of a short pattern, so its size has a limit.
/// Real patterns need fewer than 200 states.
const MAX_NFA_STATES: usize = 2000;

/// `None` when the pattern needs too many states.
pub fn compile_nfa(pattern: &Group) -> Option<LinearMatcher> {
    let mut builder = Builder { states: Vec::new() };
    let Part { start, end } = builder.group(pattern)?;
    Some(LinearMatcher { states: builder.states, start, accept: end })
}

/// A finished part of the automaton. Its end leads nowhere until the part is linked.
#[derive(Clone, Copy)]
struct Part {
    start: usize,
    end: usize,
}

struct Builder {
    states: Vec<State>,
}

impl Builder {
    fn group(&mut self, group: &Group) -> Option<Part> {
        let mut ways = Vec::with_capacity(group.len());
        for items in group {
            let mut parts = Vec::with_capacity(items.len());
            for item in items {
                parts.push(self.item(item)?);
            }
            ways.push(self.sequence(&parts)?);
        }
        self.either(&ways)
    }

    fn item(&mut self, Item { atom, times }: &Item) -> Option<Part> {
        match *times {
            Times::Once => self.atom(atom),
            Times::Plus => {
                let body = self.atom(atom)?;
                let end = self.end()?;
                self.states[body.end] = State::Jump(vec![body.start, end]);
                Some(Part { start: body.start, end })
            }
            Times::Range(min, max) => {
                let mut parts = Vec::new();
                for _ in 0..min {
                    parts.push(self.atom(atom)?);
                }
                for _ in min..max.unwrap_or(min + 1) {
                    let body = self.atom(atom)?;
                    parts.push(self.optional(body, max.is_none())?);
                }
                self.sequence(&parts)
            }
        }
    }

    fn atom(&mut self, atom: &Atom) -> Option<Part> {
        match atom {
            Atom::Unit(unit) => self.step(|end| State::Unit(*unit, end)),
            Atom::Class(units) => self.step(|end| State::Class(units.clone(), end)),
            Atom::Assert(assert) => self.step(|end| State::Assert(*assert, end)),
            Atom::Group(group) => self.group(group),
        }
    }

    /// One part behind the other. No part at all matches the empty text.
    fn sequence(&mut self, parts: &[Part]) -> Option<Part> {
        let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
            return self.step(|end| State::Jump(vec![end]));
        };
        for pair in parts.windows(2) {
            self.states[pair[0].end] = State::Jump(vec![pair[1].start]);
        }
        Some(Part { start: first.start, end: last.end })
    }

    /// Any one of the parts.
    fn either(&mut self, parts: &[Part]) -> Option<Part> {
        if let [only] = parts {
            return Some(*only);
        }
        let end = self.end()?;
        for part in parts {
            self.states[part.end] = State::Jump(vec![end]);
        }
        let start = self.add(State::Jump(parts.iter().map(|part| part.start).collect()))?;
        Some(Part { start, end })
    }

    /// The part or nothing; with `again` any number of it.
    fn optional(&mut self, body: Part, again: bool) -> Option<Part> {
        let end = self.end()?;
        let start = self.add(State::Jump(vec![body.start, end]))?;
        self.states[body.end] = State::Jump(if again { vec![body.start, end] } else { vec![end] });
        Some(Part { start, end })
    }

    /// One state that leads to an end.
    fn step(&mut self, start: impl FnOnce(usize) -> State) -> Option<Part> {
        let end = self.end()?;
        Some(Part { start: self.add(start(end))?, end })
    }

    fn end(&mut self) -> Option<usize> {
        self.add(State::Jump(Vec::new()))
    }

    fn add(&mut self, state: State) -> Option<usize> {
        if self.states.len() == MAX_NFA_STATES {
            return None;
        }
        self.states.push(state);
        Some(self.states.len() - 1)
    }
}
