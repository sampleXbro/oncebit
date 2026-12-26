//! The matcher: backtracking with its own stack, so long input cannot exhaust the real one.
use super::Groups;
use super::program::{Program, Step};
use crate::js::text::{is_line_end, is_word};

enum Undo {
    Resume(usize, usize),
    Slot(usize, Option<usize>),
}

pub(super) fn search(program: &Program, text: &str, from: usize) -> Option<Groups> {
    let starts = text.get(from..)?.char_indices().map(|(i, _)| from + i).chain([text.len()]);
    let mut run = Run { program, text, slots: vec![None; program.slots], undo: Vec::new() };
    for start in starts {
        if run.matches(start) {
            let pair = |i: usize| Some((run.slots[2 * i]?, run.slots[2 * i + 1]?));
            return Some((0..program.slots / 2).map(pair).collect());
        }
    }
    None
}

struct Run<'a> {
    program: &'a Program,
    text: &'a str,
    slots: Vec<Option<usize>>,
    undo: Vec<Undo>,
}

impl Run<'_> {
    fn matches(&mut self, start: usize) -> bool {
        self.slots.fill(None);
        self.undo.clear();
        let (mut step, mut at) = (0, start);
        loop {
            match self.advance(step, at) {
                Some((usize::MAX, _)) => return true,
                Some(next) => (step, at) = next,
                None => match self.backtrack() {
                    Some(resume) => (step, at) = resume,
                    None => return false,
                },
            }
        }
    }

    /// The next step and position, `usize::MAX` when done, `None` on a mismatch.
    fn advance(&mut self, step: usize, at: usize) -> Option<(usize, usize)> {
        let next = self.text[at..].chars().next();
        let folded = |c: char| self.program.fold.map_or(c, |fold| fold(c));
        let consume = |hit: bool| next.filter(|_| hit).map(|c| (step + 1, at + c.len_utf8()));
        let assert = |hit: bool| hit.then_some((step + 1, at));
        match &self.program.steps[step] {
            Step::Char(expected) => consume(next.is_some_and(|c| folded(c) == *expected)),
            Step::Any => consume(next.is_some_and(|c| !is_line_end(c))),
            Step::Class(class) => consume(next.is_some_and(|c| class.contains(folded(c), self.program.fold))),
            Step::Start => assert(at == 0 || (self.program.multiline && self.before(at).is_some_and(is_line_end))),
            Step::End => assert(next.is_none() || (self.program.multiline && next.is_some_and(is_line_end))),
            Step::Boundary { negated } => {
                let edge = self.before(at).is_some_and(is_word) != next.is_some_and(is_word);
                assert(edge != *negated)
            }
            Step::Save(slot) => {
                self.undo.push(Undo::Slot(*slot, self.slots[*slot]));
                self.slots[*slot] = Some(at);
                Some((step + 1, at))
            }
            Step::Split(first, second) => {
                self.undo.push(Undo::Resume(*second, at));
                Some((*first, at))
            }
            Step::Jump(target) => Some((*target, at)),
            Step::Done => Some((usize::MAX, at)),
        }
    }

    fn before(&self, at: usize) -> Option<char> {
        self.text[..at].chars().next_back()
    }

    fn backtrack(&mut self) -> Option<(usize, usize)> {
        loop {
            match self.undo.pop()? {
                Undo::Resume(step, at) => return Some((step, at)),
                Undo::Slot(slot, old) => self.slots[slot] = old,
            }
        }
    }
}
