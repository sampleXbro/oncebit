//! The outcome log for one hook call. It holds thousands of rows, and a call asks for the few about its own action and
//! lessons. So the file is read once, and a row is parsed only when a look at the raw line does not rule it out.
//!
//! A JSON line without a backslash shows each text as it is. So a word that is not in such a line is not in the row, and a
//! field has one of the texts that stand behind its name. Every other line goes to the parser, which decides alone.
use super::{jsonl, outcome};
use crate::lessons::types::{Outcome, OutcomeEvent};
use std::collections::HashSet;
use std::ops::Range;

const FAILURE: &str = "\"failure\"";
const LESSON: &str = "\"lessonId\"";
const ACTION: &str = "\"contextKey\"";
const SESSION: &str = "\"session\"";

type Line = Range<usize>;

pub struct OutcomeLog {
    text: String,
    /// The lines with the word for a failure, oldest first.
    failures: Vec<Line>,
    /// The lines with a backslash, oldest first. Only the parser can tell what they hold.
    escaped: Vec<Line>,
}

impl OutcomeLog {
    pub fn read(root: &str) -> Self {
        let text = outcome::read_text(root);
        let failures = lines_at(&text, text.match_indices(FAILURE).map(|(at, _)| at));
        let escaped = lines_at(&text, text.match_indices('\\').map(|(at, _)| at));
        Self { text, failures, escaped }
    }

    /// The failures of these actions, oldest first.
    pub fn failures_of(&self, keys: &HashSet<&str>) -> Vec<OutcomeEvent> {
        let events = self.parse(self.failures_with(ACTION, keys));
        let wanted = |event: &OutcomeEvent| is_failure(event) && keys.contains(event.context_key.as_str());
        events.into_iter().map(|(_, event)| event).filter(wanted).collect()
    }

    /// The deliveries of these lessons, and the failures of the sessions that got one, oldest first. Nothing when nothing
    /// failed at all: then there is nothing to judge a lesson by.
    pub fn judging(&self, ids: &HashSet<&str>) -> Vec<OutcomeEvent> {
        if !self.failures.iter().chain(&self.escaped).filter_map(|line| self.event(line)).any(|event| is_failure(&event)) {
            return Vec::new();
        }
        let mut deliveries = self.parse(lines_with(&self.text, LESSON, ids));
        deliveries.retain(|(_, event)| matches!(&event.what, Outcome::Delivered { lesson_id, .. } if ids.contains(lesson_id.as_str())));
        let sessions = deliveries.iter().filter_map(|(_, event)| event.session.as_deref()).collect();
        let mut events = self.parse(self.failures_with(SESSION, &sessions));
        events.retain(|(_, event)| is_failure(event));
        events.extend(deliveries);
        events.sort_by_key(|(start, _)| *start);
        events.into_iter().map(|(_, event)| event).collect()
    }

    fn failures_with(&self, field: &str, wanted: &HashSet<&str>) -> Vec<Line> {
        let shows = |line: &&Line| !lines_with(&self.text[(*line).clone()], field, wanted).is_empty();
        self.failures.iter().filter(shows).cloned().collect()
    }

    /// The events in these lines and in those with a backslash, with their places, oldest first.
    fn parse(&self, mut lines: Vec<Line>) -> Vec<(usize, OutcomeEvent)> {
        lines.extend(self.escaped.iter().cloned());
        lines.sort_unstable_by_key(|line| line.start);
        lines.dedup();
        lines.iter().filter_map(|line| Some((line.start, self.event(line)?))).collect()
    }

    fn event(&self, line: &Line) -> Option<OutcomeEvent> {
        jsonl::read_line(&self.text[line.clone()], OutcomeEvent::read)
    }
}

fn is_failure(event: &OutcomeEvent) -> bool {
    matches!(event.what, Outcome::Failure { .. })
}

/// The lines around these places, which come in order.
fn lines_at(text: &str, places: impl Iterator<Item = usize>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for at in places {
        if lines.last().is_none_or(|line| line.end <= at) {
            let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
            lines.push(start..text[at..].find('\n').map_or(text.len(), |end| at + end));
        }
    }
    lines
}

/// The lines where this field may hold one of the `wanted` texts. A line is left out when each place of the field, if there is
/// any, shows another text. This is not the truth about a line with a backslash.
fn lines_with(text: &str, field: &str, wanted: &HashSet<&str>) -> Vec<Line> {
    let may_hold = |at: &usize| {
        let shown = text[at + field.len()..].strip_prefix(":\"").and_then(|value| value.split_once('"'));
        shown.is_none_or(|(value, _)| wanted.contains(value))
    };
    lines_at(text, text.match_indices(field).map(|(at, _)| at).filter(may_hold))
}
