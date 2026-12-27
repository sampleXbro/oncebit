//! `oncebit resolve`: combine both sides of a conflicted graph. Staging it stays with the user.
use super::{Call, counted};
use crate::cli::outcome::{Line, Outcome};
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::git::operation::GitOperation;
use crate::lessons::graph::place::graph_path;
use crate::lessons::union::resolve::{Resolution, Resolved, Source, resolve_conflict};

pub fn run(call: &Call) -> Result<Outcome> {
    let graph = graph_path(call.root);
    Ok(match resolve_conflict(call.root)? {
        Resolution::Done(resolved) => Outcome::ok(Json::object(fields(graph, &resolved)), lines(graph, &resolved)),
        Resolution::Refused(reason) => Outcome::failed(1, reason, nothing(graph)),
    })
}

type Fields = [(&'static str, Option<Json>); 9];

fn fields(graph: &str, resolved: &Resolved) -> Fields {
    [
        ("source", Some(Json::from(resolved.source.name()))),
        ("lessonCount", Some(Json::from(resolved.lesson_count))),
        ("onlyOurs", Some(Json::from(resolved.only_ours))),
        ("onlyTheirs", Some(Json::from(resolved.only_theirs))),
        ("introduced", Some(Json::strings(&resolved.introduced))),
        ("baseKnown", Some(Json::from(resolved.base_known))),
        ("nextStep", Some(resolved.next_step.map_or(Json::Null, |step| Json::from(step.name())))),
        ("alreadyResolved", resolved.already_resolved.then(|| Json::from(true))),
        ("path", Some(Json::from(graph))),
    ]
}

/// The data of a run that changed nothing. The path has another place here, as in AgentsMesh.
fn nothing(graph: &str) -> Json {
    Json::object([
        ("source", Json::from(Source::Index.name())),
        ("path", Json::from(graph)),
        ("lessonCount", Json::from(0)),
        ("onlyOurs", Json::from(0)),
        ("onlyTheirs", Json::from(0)),
        ("introduced", Json::Arr(Vec::new())),
        ("baseKnown", Json::from(true)),
        ("nextStep", Json::Null),
    ].map(|(key, value)| (key, Some(value))))
}

fn lines(graph: &str, resolved: &Resolved) -> Vec<Line> {
    let Resolved { source, lesson_count, only_ours, only_theirs, introduced, .. } = resolved;
    let lessons = counted(*lesson_count, "lesson");
    let mut lines = Vec::new();
    if resolved.already_resolved {
        lines.push(Line::Success(format!(
            "{graph} is already resolved: it holds all {lessons} from both branches, so it was left \
             unchanged."
        )));
    } else {
        let place = match source {
            Source::Index => "the git merge stages",
            Source::Markers => "the conflict markers in the file",
        };
        lines.push(Line::Success(format!(
            "Resolved {graph} from {place}: {lessons} ({only_ours} only on this branch, {only_theirs} \
             only on the incoming branch)."
        )));
        if !introduced.is_empty() {
            lines.push(Line::Warn(format!(
                "The combined graph has new validation errors: {}. Review them with `oncebit validate` before \
                 staging.",
                introduced.join("; ")
            )));
        }
        if !resolved.base_known {
            lines.push(Line::Warn(without_base(*source).into()));
        }
    }
    let step = |step| Line::Info(format!("  Next: git add {graph}{}", next(step)));
    lines.extend(resolved.next_step.map(step));
    lines
}

fn without_base(source: Source) -> &'static str {
    match source {
        Source::Index => {
            "The merge base in git could not be read, so a trigger or topic that one branch deleted may be back. Check \
             with `oncebit validate`."
        }
        Source::Markers => {
            "The conflict markers carry no merge base, so a trigger or topic that one branch deleted may be back. Check \
             with `oncebit validate`; set `git config merge.conflictStyle diff3` so later conflicts keep the base."
        }
    }
}

fn next(step: GitOperation) -> &'static str {
    match step {
        GitOperation::Merge => ", then finish the merge (git commit).",
        GitOperation::Rebase => ", then git rebase --continue.",
        GitOperation::CherryPick => ", then git cherry-pick --continue.",
        GitOperation::Revert => ", then git revert --continue.",
        GitOperation::Idle => " and commit the fix.",
    }
}
