//! Three-way merge of one lesson that both branches changed, field by field. No result depends on which
//! side is called "ours".
use crate::js::text::cmp;
use crate::js::{Json, quote, to_json};
use crate::lessons::graph::{Lesson, Status};
use std::collections::HashSet;

pub fn merge_lesson(base: Option<&Lesson>, ours: &Lesson, theirs: &Lesson) -> Lesson {
    if ours == theirs || base == Some(theirs) {
        return ours.clone();
    }
    if base == Some(ours) {
        return theirs.clone();
    }
    let list = |field: fn(&Lesson) -> &[String]| merge_list(base.map_or(&[], field), field(ours), field(theirs));
    let text = |field: fn(&Lesson) -> Option<&str>| merge_value(base.map(field), field(ours), field(theirs), prefer_present);
    let mut topics = list(|lesson| &lesson.topics);
    if topics.is_empty() {
        // Each side removed another topic, but a lesson needs one.
        topics = merge_list(&[], &ours.topics, &theirs.topics);
    }
    let rationale = text(|lesson| lesson.rationale.as_deref());
    let created = merge_value(base.map(|lesson| lesson.created_at.as_str()), &ours.created_at, &theirs.created_at, |a, b| {
        if cmp(a, b).is_le() { a } else { b }
    });
    let (status, superseded_by) = merge_lifecycle(base, ours, theirs);
    Lesson {
        rule: text(|lesson| Some(&lesson.rule)).unwrap_or_default().into(),
        // Nobody removes a rationale on purpose, so one that is there stays.
        rationale: rationale.or(prefer_present(ours.rationale.as_deref(), theirs.rationale.as_deref())).map(Into::into),
        topics,
        triggers: list(|lesson| &lesson.triggers),
        evidence: list(|lesson| &lesson.evidence),
        status,
        superseded_by: superseded_by.map(Into::into),
        created_at: created.into(),
        always: merge_value(base.map(|lesson| lesson.always), ours.always, theirs.always, |a, b| a || b),
    }
}

/// The value of the side that changed it. `tiebreak` decides only when both changed it differently.
pub fn merge_value<T: Copy + PartialEq>(base: Option<T>, ours: T, theirs: T, tiebreak: impl FnOnce(T, T) -> T) -> T {
    if ours == theirs || base == Some(theirs) {
        ours
    } else if base == Some(ours) {
        theirs
    } else {
        tiebreak(ours, theirs)
    }
}

/// A list as a set: what a side added stays, and what a side removed is gone.
fn merge_list(base: &[String], ours: &[String], theirs: &[String]) -> Vec<String> {
    let [in_base, in_ours, in_theirs] = [base, ours, theirs].map(|list| list.iter().collect::<HashSet<_>>());
    let text = |list: &[String]| to_json(&Json::strings(list));
    let (first, second) = if cmp(&text(ours), &text(theirs)).is_le() { (ours, theirs) } else { (theirs, ours) };
    let mut taken = HashSet::new();
    let kept = base.iter().chain(first).chain(second).filter(|&item| {
        let (mine, other) = (in_ours.contains(item), in_theirs.contains(item));
        ((mine && other) || (mine != other && !in_base.contains(item))) && taken.insert(item)
    });
    kept.cloned().collect()
}

/// A value that is there beats none. Between two the content decides.
fn prefer_present<'a>(a: Option<&'a str>, b: Option<&'a str>) -> Option<&'a str> {
    let (Some(x), Some(y)) = (a, b) else { return a.or(b) };
    if cmp(&quote(x), &quote(y)).is_ge() { a } else { b }
}

/// Status and successor belong together: the successor comes from the side whose status won. A retired
/// lesson beats an active one, and a replaced lesson beats a deprecated one.
fn merge_lifecycle<'a>(base: Option<&Lesson>, ours: &'a Lesson, theirs: &'a Lesson) -> (Status, Option<&'a str>) {
    let status = merge_value(base.map(|lesson| lesson.status), ours.status, theirs.status, Status::max);
    let successor = |lesson: &'a Lesson| lesson.superseded_by.as_deref();
    let superseded_by = if ours.status != theirs.status {
        successor(if ours.status == status { ours } else { theirs })
    } else if base.is_some_and(|lesson| lesson.superseded_by == ours.superseded_by) {
        successor(theirs)
    } else if base.is_some_and(|lesson| lesson.superseded_by == theirs.superseded_by) {
        successor(ours)
    } else {
        prefer_present(successor(ours), successor(theirs))
    };
    (status, superseded_by)
}
