//! Keyword triggers that can hardly ever match. Capture warns about new ones; this finds the old ones.
use crate::host::ME;
use super::liveness::active_triggers;
use crate::lessons::finding::Finding;
use crate::lessons::graph::{Graph, TriggerKind};
use crate::lessons::matching::signal::{MAX_RECOMMENDED_KEYWORD_TOKENS, is_low_signal_keyword, keyword_needle_loses_tokens};
use crate::lessons::text::terms::tokenize;

pub fn low_signal(graph: &Graph, findings: &mut Vec<Finding>) {
    for (id, pattern) in active_triggers(graph, TriggerKind::Keyword).filter(|(_, pattern)| is_low_signal_keyword(pattern)) {
        let message = format!(
            "Keyword trigger \"{id}\" carries more than {MAX_RECOMMENDED_KEYWORD_TOKENS} tokens ({pattern}); recall matches a \
             keyword only as a contiguous token-run in --keyword or the file/command, so it rarely fires — use a short \
             distinctive phrase."
        );
        findings.push(Finding::warning("LOW_SIGNAL_KEYWORD", message).trigger(id));
    }
}

pub fn stopwords(graph: &Graph, findings: &mut Vec<Finding>) {
    let is_dead = |pattern: &str| tokenize(pattern).is_empty() || keyword_needle_loses_tokens(pattern);
    for (id, pattern) in active_triggers(graph, TriggerKind::Keyword).filter(|(_, pattern)| is_dead(pattern)) {
        let message = format!(
            "Keyword trigger \"{id}\" ({pattern}) loses tokens to stopword filtering, so its needle can never appear as a \
             contiguous run on the mandatory --file/--cmd recall path — drop the stopwords (e.g. \"state art\" instead of \
             \"state of the art\"), or detach it with `{ME} untrigger`."
        );
        findings.push(Finding::warning("STOPWORD_KEYWORD", message).trigger(id));
    }
}
