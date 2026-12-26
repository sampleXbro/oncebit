//! The switches of the logs, and the log of recalls. The recall and capture logs are off unless the
//! project or the environment turns them on; they hold no paths, commands or texts of their own.
use super::LogFile;
use crate::js::text;
use crate::lessons::recall::config::config_flag;
use crate::lessons::types::RecallRecord;
use crate::sys::env::var;

const LOG: LogFile = LogFile("recall-log.jsonl");

const TELEMETRY_ENV: &str = "AGENTSMESH_LESSONS_TELEMETRY";
const OUTCOME_LOG_ENV: &str = "AGENTSMESH_LESSONS_OUTCOME_LOG";
const SESSION_ENV: &str = "AGENTSMESH_SESSION_ID";

/// The session id a host exported, if any.
pub fn session_id() -> Option<String> {
    var(SESSION_ENV).filter(|id| !text::trim(id).is_empty())
}

/// A variable that forces a switch on or off; anything else leaves it to the project.
fn forced(name: &str) -> Option<bool> {
    match text::lower(text::trim(&var(name)?)).as_str() {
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
        LOG.append(root, &record.to_json());
    }
}

/// Whether anything was ever recorded; an empty answer of `read` does not tell.
pub fn exists(root: &str) -> bool {
    LOG.exists(root)
}

pub fn read(root: &str) -> Vec<RecallRecord> {
    LOG.read(root, RecallRecord::read)
}
