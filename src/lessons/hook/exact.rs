//! The rules that were written for one file.
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::ranking::signals::narrowness;
use crate::lessons::types::Ranked;

/// Whether a trigger names this very file. The text is compared too, because a folder like `[id]` looks like a
/// wildcard.
pub fn names_file(graph: &Graph, file: Option<&str>, ranked: &Ranked) -> bool {
    let Some(file) = file else { return false };
    let mut triggers = ranked.reason.matched_triggers.iter().filter_map(|id| graph.triggers.get(id));
    triggers.any(|trigger| {
        let pattern = trigger.pattern.strip_prefix("./").unwrap_or(&trigger.pattern);
        trigger.kind == TriggerKind::FileGlob && (narrowness(trigger) == 1.0 || pattern == file)
    })
}

/// The best rule that names the file comes first, the others stay in the order of the ranker. The ranker adds up
/// positions, so many broad rules of one topic can come before the only rule that was written for the file.
pub fn own_rule_first(graph: &Graph, file: Option<&str>, ranked: &mut [Ranked]) {
    let mut own: Option<usize> = None;
    for (at, rule) in ranked.iter().enumerate().filter(|(_, rule)| names_file(graph, file, rule)) {
        if own.is_none_or(|best| rule.reason.specificity > ranked[best].reason.specificity) {
            own = Some(at);
        }
    }
    if let Some(at) = own {
        ranked[..=at].rotate_right(1);
    }
}
