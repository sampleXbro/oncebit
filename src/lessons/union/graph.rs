//! Three-way union of two graphs, for the merge driver and `lessons resolve`. It works by id, so captures on
//! two branches never clash.
//!
//! No lesson of a side is ever dropped: an old lesson costs less than a lost one. A trigger or topic that
//! one branch deleted stays deleted, unless a lesson still uses it.
use super::lesson::{merge_lesson, merge_value};
use crate::js::{Map, quote, text::cmp};
use crate::lessons::graph::{Graph, Lesson, Status, lesson_to_json, stable_json};
use crate::lessons::text::rule_key::normalize_rule;
use std::collections::{HashMap, HashSet};

pub fn merge_graphs(base: &Graph, ours: &Graph, theirs: &Graph) -> Graph {
    let [mine, other] = rename_id_collisions(&base.lessons, &ours.lessons, &theirs.lessons);
    let mut lessons = merge_records(&base.lessons, &mine, &other, merge_lesson);
    carry_to_successor(&base.lessons, [&mine, &other], &mut lessons);
    let used = |field: fn(&Lesson) -> &[String]| lessons.values().flat_map(field).map(String::as_str).collect();
    Graph {
        version: ours.version.max(theirs.version),
        topics: merge_nodes([&base.topics, &ours.topics, &theirs.topics], &used(|lesson| &lesson.topics), |topic| {
            quote(&topic.summary)
        }),
        triggers: merge_nodes([&base.triggers, &ours.triggers, &theirs.triggers], &used(|lesson| &lesson.triggers), |trigger| {
            quote(trigger.kind.name()) + &quote(&trigger.pattern)
        }),
        lessons,
    }
}

/// Both sides by id. `merge` makes one record from two.
fn merge_records<T: Clone>(base: &Map<T>, ours: &Map<T>, theirs: &Map<T>, merge: impl Fn(Option<&T>, &T, &T) -> T) -> Map<T> {
    let mine = ours.iter().map(|(id, record)| match theirs.get(id) {
        Some(other) => (id, merge(base.get(id), record, other)),
        None => (id, record.clone()),
    });
    let added = theirs.iter().filter(|(id, _)| !ours.contains_key(id));
    mine.chain(added.map(|(id, record)| (id, record.clone()))).collect()
}

/// Topics or triggers. A node that one side deleted goes, unless the other side changed it or a lesson uses it.
fn merge_nodes<T: Clone + PartialEq>([base, ours, theirs]: [&Map<T>; 3], used: &HashSet<&str>, text: fn(&T) -> String) -> Map<T> {
    let mut merged = merge_records(base, ours, theirs, |base, ours, theirs| pick(base, ours, theirs, text).clone());
    merged.retain(|id, node| {
        let on_both = ours.contains_key(id) && theirs.contains_key(id);
        on_both || used.contains(id) || base.get(id) != Some(node)
    });
    merged
}

/// One of two whole records. When both sides changed it, the text decides, so the sides may be swapped.
fn pick<'a, T: PartialEq>(base: Option<&'a T>, ours: &'a T, theirs: &'a T, text: fn(&T) -> String) -> &'a T {
    merge_value(base, ours, theirs, |a, b| if cmp(&text(a), &text(b)).is_gt() { a } else { b })
}

/// One side replaced a lesson while the other still added triggers, topics or evidence to it. They move to
/// the successor, or nobody would see them again.
fn carry_to_successor(base: &Map<Lesson>, sides: [&Map<Lesson>; 2], merged: &mut Map<Lesson>) {
    let replaced = merged.iter().filter(|(_, lesson)| lesson.status == Status::Superseded);
    let replaced: Vec<_> = replaced.filter_map(|(id, lesson)| Some((id.to_string(), lesson.superseded_by.clone()?))).collect();
    for (id, successor) in &replaced {
        let before = base.get(id);
        for edited in sides.iter().filter_map(|side| side.get(id)).filter(|lesson| lesson.is_active()) {
            let Some(successor) = merged.get_mut(successor) else { continue };
            add_new(&mut successor.triggers, before.map(|lesson| &lesson.triggers), &edited.triggers);
            add_new(&mut successor.topics, before.map(|lesson| &lesson.topics), &edited.topics);
            add_new(&mut successor.evidence, before.map(|lesson| &lesson.evidence), &edited.evidence);
        }
    }
}

fn add_new(to: &mut Vec<String>, before: Option<&Vec<String>>, edited: &[String]) {
    for item in edited {
        if !before.is_some_and(|before| before.contains(item)) && !to.contains(item) {
            to.push(item.clone());
        }
    }
}

/// An id comes from the topic and the first words of the rule, and is unique only on its own branch. When the
/// branches gave one id to two rules, one of them gets the next free id, `<id>-2` and so on.
pub fn rename_id_collisions(base: &Map<Lesson>, ours: &Map<Lesson>, theirs: &Map<Lesson>) -> [Map<Lesson>; 2] {
    let taken = |id: &str| [base, ours, theirs].iter().any(|side| side.contains_key(id));
    let [mut mine, mut other] = [HashMap::new(), HashMap::new()];
    for (id, a) in ours.iter() {
        let Some(b) = theirs.get(id).filter(|b| are_two_lessons(base.get(id), a, b)) else { continue };
        let Some(free) = (2u64..).map(|number| format!("{id}-{number}")).find(|free| !taken(free)) else { continue };
        let kept = pick(base.get(id), a, b, |lesson| stable_json(&lesson_to_json(lesson)));
        if kept == a { &mut other } else { &mut mine }.insert(id, free);
    }
    [rename(ours, &mine), rename(theirs, &other)]
}

/// Two different rules, and neither is the one both branches started from.
fn are_two_lessons(base: Option<&Lesson>, ours: &Lesson, theirs: &Lesson) -> bool {
    let [a, b] = [ours, theirs].map(|lesson| normalize_rule(&lesson.rule));
    let start = base.map(|lesson| normalize_rule(&lesson.rule));
    a != b && start.is_none_or(|start| start != a && start != b)
}

/// The lessons of one side with new ids. Those they replaced follow them.
fn rename(side: &Map<Lesson>, ids: &HashMap<&str, String>) -> Map<Lesson> {
    let lessons = side.iter().map(|(id, lesson)| {
        let mut lesson = lesson.clone();
        if let Some(fresh) = lesson.superseded_by.as_deref().and_then(|successor| ids.get(successor)) {
            lesson.superseded_by = Some(fresh.clone());
        }
        (ids.get(id).map_or(id, String::as_str).to_string(), lesson)
    });
    lessons.collect()
}
