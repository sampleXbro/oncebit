//! Triggers that can never fire when recall gets a file or a command. A lesson that has no other
//! ones would be saved and never seen again.
use crate::js::regex::syntax_error;
use crate::lessons::graph::{Graph, Trigger, TriggerKind};
use crate::lessons::matching::{command::is_safe_regex_pattern, signal::keyword_needle_loses_tokens};
use crate::lessons::text::terms::tokenize;

#[derive(Clone, Debug, PartialEq)]
pub struct IneffectiveTrigger {
    pub id: String,
    pub kind: TriggerKind,
    pub pattern: String,
    pub reason: &'static str,
}

/// The dead triggers of one kind. An id without a record is left to the validator.
pub fn ineffective_triggers(graph: &Graph, trigger_ids: &[String], kind: TriggerKind) -> Vec<IneffectiveTrigger> {
    let dead = |id: &String| {
        let trigger = graph.triggers.get(id).filter(|trigger| trigger.kind == kind)?;
        let reason = ineffective_reason(trigger)?;
        Some(IneffectiveTrigger { id: id.clone(), kind, pattern: trigger.pattern.clone(), reason })
    };
    trigger_ids.iter().filter_map(dead).collect()
}

fn ineffective_reason(trigger: &Trigger) -> Option<&'static str> {
    let pattern = &trigger.pattern;
    match trigger.kind {
        TriggerKind::Keyword if tokenize(pattern).is_empty() => Some(
            "keyword has no matchable token after stopword filtering — it cannot fire on the mandatory --file/--cmd recall path",
        ),
        TriggerKind::Keyword if keyword_needle_loses_tokens(pattern) => Some(
            "keyword contains stopwords/short words, so its needle can never appear as a contiguous run on the mandatory \
             --file/--cmd recall path",
        ),
        TriggerKind::CommandPattern if syntax_error(pattern).is_some() => {
            Some("invalid regex — recall compiles it with new RegExp and swallows the throw as a non-match, so it never fires")
        }
        TriggerKind::CommandPattern if !is_safe_regex_pattern(pattern) => {
            Some("regex is outside the provably-linear engine — recall skips it (ReDoS guard), so it never fires")
        }
        // The file of a glob may come later.
        _ => None,
    }
}
