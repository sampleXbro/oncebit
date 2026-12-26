//! `lessons deprecate`, `merge`, `untrigger` and `strip-markers`: changes to lessons that exist.
use super::{Call, counted};
use crate::cli::flags::{is_on, string};
use crate::cli::outcome::{Line, Outcome};
use crate::cli::usage;
use crate::js::Json;
use crate::lessons::curate::{self, untrigger::Untriggered};
use crate::lessons::error::{ErrorKind, LessonsError, Result};

/// A change that failed. The validator refuses bad input, which is not a failure of the program.
pub(super) fn failure(error: &LessonsError, message: impl Into<String>, data: Json) -> Outcome {
    let exit = if matches!(error.kind, ErrorKind::WriteRefused(_)) { 2 } else { 1 };
    Outcome::failed(exit, message, data).coded(error)
}

/// An argument is missing.
fn incomplete(name: &str, data: Json) -> Outcome {
    let usage = usage::find(name).map_or_else(String::new, usage::Subcommand::usage_line);
    Outcome::failed(2, usage, data)
}

fn done(data: Json, message: String) -> Outcome {
    Outcome::ok(data, vec![Line::Success(message)])
}

pub fn deprecate(call: &Call) -> Result<Outcome> {
    let data = |id: &str, by: Option<&str>| {
        Json::object([("id", Some(Json::from(id))), ("supersededBy", Some(by.map_or(Json::Null, Json::from)))])
    };
    let Some(id) = call.arg(0).filter(|id| !id.is_empty()) else {
        return Ok(incomplete("deprecate", data("", None)));
    };
    let by = string(call.flags, "superseded-by");
    Ok(match (curate::deprecate(call.root, id, by), by) {
        (Ok(_), None) => done(data(id, by), format!("Deprecated {id}.")),
        (Ok(_), Some(next)) => done(data(id, by), format!("Superseded {id} → {next}.")),
        (Err(error), _) => {
            let hint = if error.message.starts_with("Unknown lesson") {
                " Run `oncebit lessons journal` to list lesson ids (or `lessons query --ids` to see what recalled)."
            } else {
                ""
            };
            failure(&error, format!("{error}{hint}"), data("", None))
        }
    })
}

/// Both arguments of a command that needs two.
fn two_args<'a>(call: &Call<'a>) -> Option<(&'a str, &'a str)> {
    call.arg(0).zip(call.arg(1)).filter(|(first, second)| !first.is_empty() && !second.is_empty())
}

pub fn merge(call: &Call) -> Result<Outcome> {
    let data = |loser: &str, keeper: &str| {
        Json::object([("loserId", Some(Json::from(loser))), ("keeperId", Some(Json::from(keeper)))])
    };
    let Some((loser, keeper)) = two_args(call) else {
        return Ok(incomplete("merge", data("", "")));
    };
    Ok(match curate::merge(call.root, loser, keeper, None) {
        Ok(()) => done(data(loser, keeper), format!("Merged {loser} → {keeper}.")),
        Err(error) => failure(&error, &error.message, data("", "")),
    })
}

pub fn untrigger(call: &Call) -> Result<Outcome> {
    let data = |lesson: &str, trigger: &str, result: Untriggered| Json::object([
        ("lessonId", Some(Json::from(lesson))),
        ("triggerId", Some(Json::from(trigger))),
        ("removedTriggerNode", Some(Json::from(result.removed_trigger_node))),
        ("remainingTriggerCount", Some(Json::from(result.remaining_trigger_count))),
    ]);
    let Some((lesson, trigger)) = two_args(call) else {
        return Ok(incomplete("untrigger", data("", "", Untriggered::default())));
    };
    Ok(match curate::untrigger(call.root, lesson, trigger) {
        Ok(result) => {
            let left = counted(result.remaining_trigger_count, "trigger");
            let gone = if result.removed_trigger_node { "; trigger node garbage-collected (no other lesson used it)" } else { "" };
            done(data(lesson, trigger, result), format!("Removed trigger {trigger} from {lesson} ({left} left){gone}."))
        }
        Err(error) => failure(&error, &error.message, data("", "", Untriggered::default())),
    })
}

pub fn strip_markers(call: &Call) -> Result<Outcome> {
    let dry_run = is_on(call.flags, "dry-run");
    let data = |changed: &[String]| Json::object([
        ("changedIds", Some(Json::strings(changed))),
        ("changedCount", Some(Json::from(changed.len()))),
        ("dryRun", Some(Json::from(dry_run))),
    ]);
    Ok(match curate::strip_markers(call.root, dry_run) {
        Ok(changed) => {
            let verb = if dry_run { "Would strip" } else { "Stripped" };
            done(data(&changed), format!("{verb} legacy markers from {}.", counted(changed.len(), "lesson")))
        }
        Err(error) => failure(&error, &error.message, data(&[])),
    })
}
