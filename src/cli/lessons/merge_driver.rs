//! `lessons merge-driver`: Git calls it during a merge with three files: the common ancestor, our side,
//! which is also the result, and the other side.
//!
//! When it fails, Git keeps our file as it is and the next `git add` drops the other branch. So this
//! writes the union whenever it can, else a line merge with conflict markers, and a failure only means
//! that a person must look at the file.
use super::Call;
use crate::cli::outcome::{Line, Outcome};
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::graph::{paths::LESSONS_GRAPH_PATH, serialize_graph};
use crate::lessons::union::sides::{describe_unreadable_base, describe_unreadable_side, union_graph_texts};
use crate::lessons::union::textual::write_textual_merge;
use crate::sys::fs;

pub fn run(call: &Call) -> Result<Outcome> {
    let [base, ours, theirs, ..] = call.args else {
        return Ok(outcome(false, None, Some("lessons merge-driver: expected base, ours and theirs paths.".into())));
    };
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
                "lessons merge-driver: {} Both sides were written into {LESSONS_GRAPH_PATH} as a line merge, with \
                 conflict markers where they clash, so no lesson is lost.{next}",
                describe_unreadable_side(&side)
            ))));
        }
    };
    fs::write_text(ours, &serialize_graph(&union.merged))?;
    // Git finishes the merge after a success, so nobody would look without this.
    let warn = |detail: String| format!("lessons merge-driver: {}", describe_unreadable_base(&detail));
    let error = (!union.introduced.is_empty()).then(|| format!(
        "lessons merge-driver: combined both branches into {LESSONS_GRAPH_PATH}, but the result introduces {}. Nothing \
         was discarded — review with `oncebit lessons validate` and repair with `lessons untrigger` / `lessons prune` \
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
