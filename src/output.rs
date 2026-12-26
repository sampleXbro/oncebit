//! Serialize the two command protocols. The host resolves candidate IDs to live text.
use oncebit::js::quote;
use oncebit::sys::console::write_out;
use oncebit::{Match, Reason};

fn json(hit: &Match<'_>) -> String {
    let l = hit.lesson;
    let reason = match hit.reason {
        Reason::File => "file",
        Reason::Symbol => "symbol",
        Reason::FailedCheck => "check",
    };
    let checks = l.checks().map(quote).collect::<Vec<_>>().join(",");
    let evidence = l.evidence().map(quote).unwrap_or_else(|| "null".into());
    format!("{{\"id\":{},\"reason\":\"{reason}\",\"rule\":{},\"checks\":[{checks}],\"evidence\":{evidence}}}",
            quote(l.id()), quote(l.rule()))
}

pub(super) fn candidates(hits: &[Match<'_>]) {
    list(hits, |hit| quote(hit.lesson.id()));
}

pub(super) fn recall(hits: &[Match<'_>]) {
    list(hits, json);
}

fn list(hits: &[Match<'_>], print: impl Fn(&Match<'_>) -> String) {
    write_out(&format!("[{}]\n", hits.iter().map(print).collect::<Vec<_>>().join(",")));
}
