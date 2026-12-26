//! Runs a compiled pattern. All states that can be active move on together, unit by unit, so the
//! work grows with input × states and there is no backtracking.
use super::ast::Assert;
use super::units::Units;
use crate::js::text;
use crate::lessons::types::WorkBudget;

pub enum State {
    /// Leads to every target without reading. The last state has none.
    Jump(Vec<usize>),
    /// Leads on where the condition holds.
    Assert(Assert, usize),
    /// Leads on by reading this unit.
    Unit(u16, usize),
    /// Leads on by reading a unit of the set.
    Class(Units, usize),
}

/// A compiled pattern.
pub struct LinearMatcher {
    pub(super) states: Vec<State>,
    pub(super) start: usize,
    pub(super) accept: usize,
}

impl LinearMatcher {
    /// Whether the pattern matches anywhere in `input`. Reaching a state and leaving it cost one
    /// unit of work each. Without any left the answer is "no": a match may be missed, never made up.
    pub fn test(&self, input: &str, budget: &mut WorkBudget) -> bool {
        let mut units = input.encode_utf16();
        let mut place = Place { before: None, after: units.next() };
        let mut run = Run { states: &self.states, budget, open: Vec::new() };
        let mut active = StateSet::new(self.states.len());
        let mut next = StateSet::new(self.states.len());
        loop {
            // A match can begin at every place.
            run.reach(&mut active, self.start, place);
            if active.contains(self.accept) {
                return true;
            }
            let Some(unit) = place.after else { return false };
            if run.budget.remaining <= 0 {
                return false;
            }
            place = Place { before: Some(unit), after: units.next() };
            for state in active.drain() {
                run.budget.remaining -= 1;
                if let Some(target) = self.states[state].read(unit) {
                    run.reach(&mut next, target, place);
                }
            }
            std::mem::swap(&mut active, &mut next);
        }
    }
}

impl State {
    fn read(&self, unit: u16) -> Option<usize> {
        match self {
            Self::Unit(wanted, target) if *wanted == unit => Some(*target),
            Self::Class(units, target) if units.contains(unit) => Some(*target),
            _ => None,
        }
    }
}

struct Run<'a> {
    states: &'a [State],
    budget: &'a mut WorkBudget,
    /// States still to visit, kept here to reuse the memory.
    open: Vec<usize>,
}

impl Run<'_> {
    /// Adds a state and all it leads to without reading. The last target goes first, as in
    /// AgentsMesh: the order decides what is still reached when the budget ends.
    fn reach(&mut self, set: &mut StateSet, state: usize, place: Place) {
        self.open.push(state);
        while let Some(state) = self.open.pop() {
            if self.budget.remaining <= 0 || !set.add(state) {
                continue;
            }
            self.budget.remaining -= 1;
            match &self.states[state] {
                State::Jump(targets) => self.open.extend(targets),
                State::Assert(assert, target) if place.holds(*assert) => self.open.push(*target),
                _ => {}
            }
        }
    }
}

/// A place in the input: the unit before it and the one after it, where there is one.
#[derive(Clone, Copy)]
struct Place {
    before: Option<u16>,
    after: Option<u16>,
}

impl Place {
    fn holds(self, assert: Assert) -> bool {
        match assert {
            Assert::Start => self.before.is_none(),
            Assert::End => self.after.is_none(),
            Assert::Boundary { negated } => (is_word(self.before) != is_word(self.after)) != negated,
        }
    }
}

fn is_word(unit: Option<u16>) -> bool {
    unit.and_then(|unit| char::from_u32(u32::from(unit))).is_some_and(text::is_word)
}

/// States in the order they were added, each once.
struct StateSet {
    order: Vec<usize>,
    known: Vec<bool>,
}

impl StateSet {
    fn new(states: usize) -> Self {
        Self { order: Vec::new(), known: vec![false; states] }
    }

    fn contains(&self, state: usize) -> bool {
        self.known[state]
    }

    /// `false` when the state is in the set already.
    fn add(&mut self, state: usize) -> bool {
        let new = !std::mem::replace(&mut self.known[state], true);
        if new {
            self.order.push(state);
        }
        new
    }

    /// Takes all states out.
    fn drain(&mut self) -> impl Iterator<Item = usize> + '_ {
        self.order.drain(..).inspect(|state| self.known[*state] = false)
    }
}
