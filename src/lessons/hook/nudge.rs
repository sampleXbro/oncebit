//! The reminder to capture a lesson, at the moment when a tool call failed. The command to paste is filled in,
//! but whether and what to write stays with the agent.
use super::project::Project;
use crate::lessons::command::hint::trigger_hint;
use crate::lessons::logs::outcome::RecurringFailure;
use crate::lessons::session::cache::{commit_seen, open_session_dedup};

/// From the second time on a failure counts as coming back.
pub const RECURRENCE_THRESHOLD: usize = 2;

/// Marks in the list of seen lessons; no lesson can have such an id.
const NUDGE_SENTINEL: &str = "__capture-nudge__";
const RECURRENCE_SENTINEL: &str = "__capture-nudge-recurrence__";

/// The usual mistake is a trigger for the one file where a problem was found.
const SURFACE_HINT: &str = "  Trigger where it will RECUR: for general/library behavior use the file-CLASS (a \
    '**/.../*Name*.ts'-style glob), not just this one file — and not a broad 'src/**'.\n";

/// All three flags: agents read a list without `--topic` as its replacement, and `add` refuses that.
const NEW_TOPIC_HINT: &str = "  New topic: --topic <new-id> --new-topic --topic-summary \"<text>\"\n";

/// A failed tool call and its history.
#[derive(Default)]
pub struct FailedCall<'a> {
    pub file: Option<&'a str>,
    pub command: Option<&'a str>,
    /// How often it failed in the same way, this time included.
    pub history: RecurringFailure,
    /// A lesson for it exists, so a new one is not the answer.
    pub covered: bool,
}

/// Each of the two reminders comes once per session: tests fail on purpose all the time. The stronger one
/// is for a failure that comes back while no lesson covers it.
pub fn capture_nudge(project: &Project, failed: &FailedCall) -> Option<String> {
    let recurring = failed.history.same_class_count >= RECURRENCE_THRESHOLD && !failed.covered;
    let (sentinel, lead) = if recurring {
        (RECURRENCE_SENTINEL, recurrence_lead(&failed.history))
    } else {
        (NUDGE_SENTINEL, generic_lead())
    };
    if let Some(dedup) = open_session_dedup(&project.root, project.session()) {
        if dedup.seen.contains(sentinel) {
            return None;
        }
        commit_seen(&dedup, &[sentinel.to_string()]);
    }
    Some(format!("{lead}\n{}", add_command(project, failed)))
}

fn generic_lead() -> String {
    "A tool call just failed. If this surfaced a reusable rule (a wrong assumption, a non-obvious fix, a regression, or \
     repeated friction), capture it now — otherwise continue:"
        .into()
}

fn recurrence_lead(history: &RecurringFailure) -> String {
    let class = history.error_class.as_ref();
    format!(
        "This action has failed {}× in the last 24 hours and no lesson covers it — capture the rule now so recall can \
         prevent the next repeat:{}",
        history.same_class_count,
        class.map(|class| format!(" The recurring error: «{class}».")).unwrap_or_default()
    )
}

fn add_command(project: &Project, failed: &FailedCall) -> String {
    // The hint is about globs, and a failed command gets a command trigger.
    let surface = if failed.file.is_none() && failed.command.is_some() { "" } else { SURFACE_HINT };
    format!(
        "  oncebit lessons add \"<imperative rule>\" --topic <id> {}\n{NEW_TOPIC_HINT}{surface}  Rule shape: cite the symptom, and say why \
         the obvious fix is wrong.",
        trigger_hint(failed.file, failed.command, &project.root)
    )
}
