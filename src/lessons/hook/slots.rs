//! How the files of one tool call share the few places for rules.
use crate::lessons::{ranking::est_tokens, types::Ranked};
use std::collections::HashSet;

/// A rule that got a place, and the number of the list it came from.
pub struct Slot<'a> {
    pub list: usize,
    pub lesson: &'a Ranked,
}

fn tokens(ranked: &Ranked) -> usize {
    est_tokens(&ranked.lesson.rule)
}

/// Fills the places in rounds. In each round every list, one for each touched file, offers its best rule that
/// has no place yet, so every file gets one before any gets a second one. In a round the more specific match
/// comes first. That compares across files, because it only depends on the trigger.
///
/// Each list may spend `max_tokens`. Its first payment always fits, and a rule that it cannot pay stops it.
/// When several lists offer one rule, it takes one place and the list that costs least pays, so a file with
/// many rules of its own keeps its budget for them.
pub fn share_slots<'a>(lists: &[&'a [Ranked]], limit: usize, max_tokens: usize) -> Vec<Slot<'a>> {
    let prices: Vec<usize> = lists.iter().map(|ranked| ranked.iter().map(tokens).sum()).collect();
    let mut used = vec![0; lists.len()];
    let mut slots: Vec<Slot> = Vec::new();
    let mut placed: HashSet<&str> = HashSet::new();
    loop {
        let before = slots.len();
        let mut offers: Vec<Slot> = Vec::new();
        for (list, ranked) in lists.iter().enumerate() {
            offers.extend(ranked.iter().find(|rule| !placed.contains(rule.id.as_str())).map(|lesson| Slot { list, lesson }));
        }
        // The sort is stable, so equal ones stay in the order of the lists.
        offers.sort_by(|a, b| b.lesson.reason.specificity.total_cmp(&a.lesson.reason.specificity));
        for Slot { list, lesson } in &offers {
            if slots.len() >= limit || placed.contains(lesson.id.as_str()) {
                continue;
            }
            let cost = tokens(lesson);
            let same = offers.iter().filter(|offer| offer.lesson.id == lesson.id).map(|offer| offer.list);
            let payer = same.filter(|&list| used[list] == 0 || used[list] + cost <= max_tokens).min_by_key(|&list| prices[list]);
            if let Some(payer) = payer {
                used[payer] += cost;
                placed.insert(&lesson.id);
                slots.push(Slot { list: *list, lesson });
            }
        }
        if slots.len() == before {
            return slots;
        }
    }
}
