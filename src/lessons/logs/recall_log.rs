//! The switches of the logs, and the log of recalls. The recall and capture logs are off unless the
//! project or the environment turns them on; they hold no paths, commands or texts of their own.
use super::LogFile;
use crate::js::text;
use crate::lessons::recall::config::config_flag;
use crate::lessons::types::RecallRecord;
use crate::sys::env::var;

const LOG: LogFile = LogFile("recall-log.jsonl");

/// Each variable with its name in AgentsMesh, which counts while ours is not set.
type Variable = [&'static str; 2];
const TELEMETRY_ENV: Variable = ["ONCEBIT_TELEMETRY", "AGENTSMESH_LESSONS_TELEMETRY"];
const OUTCOME_LOG_ENV: Variable = ["ONCEBIT_OUTCOME_LOG", "AGENTSMESH_LESSONS_OUTCOME_LOG"];
const SESSION_ENV: Variable = ["ONCEBIT_SESSION_ID", "AGENTSMESH_SESSION_ID"];

/// The session id a host exported, if any.
pub fn session_id() -> Option<String> {
    first_set(SESSION_ENV).filter(|id| !text::trim(id).is_empty())
}

pub fn first_set(names: Variable) -> Option<String> {
    names.into_iter().find_map(var)
}

/// A variable that forces a switch on or off; anything else leaves it to the project.
fn forced(names: Variable) -> Option<bool> {
    match text::lower(text::trim(&first_set(names)?)).as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub fn is_telemetry_enabled(root: &str) -> bool {
    forced(TELEMETRY_ENV).unwrap_or_else(|| config_flag(root, "telemetry") == Some(true))
}

/// On unless switched off: the detection of repeated failures reads this log.
pub fn is_outcome_log_enabled(root: &str) -> bool {
    forced(OUTCOME_LOG_ENV).unwrap_or_else(|| config_flag(root, "outcomeLog") != Some(false))
}

/// Does nothing unless the project or the environment asked for this log.
pub fn append(root: &str, record: &RecallRecord) {
    if is_telemetry_enabled(root) {
        LOG.append(root, &[record.to_json()]);
    }
}

/// Whether anything was ever recorded; an empty answer of `read` does not tell.
pub fn exists(root: &str) -> bool {
    LOG.exists(root)
}

pub fn read(root: &str) -> Vec<RecallRecord> {
    LOG.read(root, RecallRecord::read)
}
