//! `oncebit merge-driver`: Git calls it during a merge with three files: the common ancestor, our side,
//! which is also the result, and the other side. The fourth argument is the name of the merged file.
//!
//! When it fails, Git keeps our file as it is and the next `git add` drops the other branch. So this
//! writes the union whenever it can, else a line merge with conflict markers, and a failure only means
//! that a person must look at the file.
use super::Call;
use crate::cli::outcome::{Line, Outcome};
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::graph::{place::graph_path, serialize_graph};
use crate::lessons::union::sides::{describe_unreadable_base, describe_unreadable_side, union_graph_texts};
use crate::lessons::union::textual::write_textual_merge;
use crate::sys::fs;

pub fn run(call: &Call) -> Result<Outcome> {
    let [base, ours, theirs, named @ ..] = call.args else {
        return Ok(outcome(false, None, Some("oncebit merge-driver: expected base, ours and theirs paths.".into())));
    };
    // Settings of older versions leave the name out.
    let graph = named.first().map_or_else(|| graph_path(call.root), String::as_str);
    let read = |path: &str| fs::read_any(path).unwrap_or_default();
    let union = match union_graph_texts(Some(&read(base)), Some(&read(ours)), Some(&read(theirs))) {
        Ok(union) => union,
        Err(side) => {
            write_textual_merge(base, ours, theirs)?;
            let next = match side.newer_version {
                None => " Resolve the conflict markers by hand, keeping the lessons from both branches.",
                Some(_) => "",
            };
            return Ok(outcome(false, None, Some(format!(
                "oncebit merge-driver: {} Both sides were written into {graph} as a line merge, with \
                 conflict markers where they clash, so no lesson is lost.{next}",
                describe_unreadable_side(graph, &side)
            ))));
        }
    };
    fs::write_text(ours, &serialize_graph(&union.merged))?;
    // Git finishes the merge after a success, so nobody would look without this.
    let warn = |detail: String| format!("oncebit merge-driver: {}", describe_unreadable_base(graph, &detail));
    let error = (!union.introduced.is_empty()).then(|| format!(
        "oncebit merge-driver: combined both branches into {graph}, but the result introduces {}. Nothing \
         was discarded — review with `oncebit validate` and repair with `oncebit untrigger` / `oncebit prune` \
         before staging.",
        union.introduced.join("; ")
    ));
    Ok(outcome(true, union.base_unreadable.map(warn), error))
}

fn outcome(merged: bool, warning: Option<String>, error: Option<String>) -> Outcome {
    Outcome {
        exit: i32::from(error.is_some()),
        data: Some(Json::object([("merged", Some(Json::from(merged)))])),
        lines: warning.map(Line::Warn).into_iter().chain(error.clone().map(Line::Error)).collect(),
        error,
        ..Outcome::default()
    }
}
