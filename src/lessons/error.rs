//! Failures of lessons operations. The codes and texts are the ones AgentsMesh uses.
use super::finding::Finding;
use crate::js::{Regex, quote, text};
use crate::sys::fs::IoFail;

pub type Result<T> = std::result::Result<T, LessonsError>;

#[derive(Clone, Debug, PartialEq)]
pub struct LessonsError {
    pub kind: ErrorKind,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ErrorKind {
    /// The capture input was refused; the text is the stable code.
    Capture(&'static str),
    /// Any other failure with a stable code.
    Coded(&'static str),
    /// The change would add these findings, so nothing was written.
    WriteRefused(Vec<Finding>),
    /// A file, lock or parse failure without a stable code.
    Other,
}

impl LessonsError {
    pub fn capture(code: &'static str, message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Capture(code), message: message.into() }
    }

    pub fn coded(code: &'static str, message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Coded(code), message: message.into() }
    }

    pub fn other(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Other, message: message.into() }
    }

    /// The stable code, where the failure has one.
    pub fn code(&self) -> Option<&'static str> {
        match self.kind {
            ErrorKind::Capture(code) | ErrorKind::Coded(code) => Some(code),
            ErrorKind::WriteRefused(_) | ErrorKind::Other => None,
        }
    }

    pub fn is_capture_rejection(&self) -> bool {
        matches!(self.kind, ErrorKind::Capture(_))
    }

    pub fn write_refused(findings: Vec<Finding>) -> Self {
        let tail = |c: char| c == '.' || text::is_space(c);
        let errors: Vec<String> = findings.iter().map(|f| format!("{}: {}", f.code, f.message.trim_end_matches(tail))).collect();
        let message = format!("Refused to save the lessons graph: this change would add {}. Nothing was written.", errors.join("; "));
        Self { kind: ErrorKind::WriteRefused(findings), message }
    }

    pub fn empty_rule() -> Self {
        Self::capture("EMPTY_RULE", "Lesson rule must not be empty — pass one imperative sentence.")
    }

    pub fn broad_command_pattern(pattern: &str) -> Self {
        Self::capture("BROAD_COMMAND_PATTERN", format!(
            "Command pattern {} matches nearly every command, so it would fire on every recall. \
             Key it on the action instead — a word-bounded program + subcommand (e.g. \"\\bgit commit\\b\", \"\\brm\\b\").",
            quote(pattern)
        ))
    }

    pub fn catch_all_glob(pattern: &str) -> Self {
        Self::capture("CATCH_ALL_GLOB", format!(
            "File glob {} matches every file, so the lesson would be recalled on every edit. \
             For a rule that applies to every task, use --scope always (scope: \"always\" over MCP). \
             Otherwise use a file-class glob like \"src/lib/use*Form*.ts\".",
            quote(pattern)
        ))
    }

    pub fn unknown_topic(topic: &str) -> Self {
        Self::coded("UNKNOWN_TOPIC", format!("Unknown topic: {topic}. Pass allowNewTopic + topicSummary to create it."))
    }

    pub fn invalid_topic_id(topic: &str) -> Self {
        let slug = Regex::new("[^a-z0-9]+", "").replace_all(&text::lower(topic), "-");
        let hint = match slug.trim_matches('-') {
            "" => ".".to_string(),
            slug => format!(", e.g. {}.", quote(slug)),
        };
        Self::capture("INVALID_TOPIC_ID", format!("Topic id {} must be kebab-case (lowercase letters, digits and -){hint}", quote(topic)))
    }

    pub fn topic_summary_required(topic: &str) -> Self {
        Self::capture("TOPIC_SUMMARY_REQUIRED", format!(
            "New topic {} needs a one-line summary (--topic-summary on the CLI, topic_summary over MCP).",
            quote(topic)
        ))
    }

    pub fn rule_too_long(length: usize, max: usize) -> Self {
        Self::capture("OVERSIZED_RULE", format!(
            "Lesson rule is {length} characters (max {max}). A rule should be one imperative sentence — \
             trim it to the essential instruction, or split it into separate lessons."
        ))
    }

    pub fn no_trigger() -> Self {
        Self::capture("NO_TRIGGER", "A lesson needs at least one trigger to be recallable. Pass --trigger-file <glob> (preferred), --trigger-cmd <regex>, or --trigger-kw <text>.")
    }

    pub fn unknown_lesson(id: &str) -> Self {
        Self::coded("UNKNOWN_LESSON", format!("Unknown lesson: {id}."))
    }

    /// The same failure with the id in quotes, as `merge` words it.
    pub fn unknown_lesson_quoted(id: &str) -> Self {
        Self::coded("UNKNOWN_LESSON", format!("Unknown lesson \"{id}\"."))
    }

    pub fn unknown_superseder(id: &str) -> Self {
        Self::coded("UNKNOWN_SUPERSEDER", format!("Unknown superseder: {id}."))
    }

    pub fn inactive_keeper(id: &str, status: &str) -> Self {
        Self::coded("INACTIVE_LESSON", format!("Keeper \"{id}\" is not active (status: {status})."))
    }

    pub fn inactive_loser(id: &str, status: &str) -> Self {
        Self::coded("INACTIVE_LESSON", format!("Loser \"{id}\" is already {status}; nothing to merge."))
    }

    pub fn self_merge(id: &str) -> Self {
        Self::coded("SELF_MERGE", format!("Cannot merge lesson \"{id}\" into itself."))
    }

    pub fn trigger_not_attached(lesson: &str, trigger: &str) -> Self {
        Self::coded("TRIGGER_NOT_ATTACHED", format!("Lesson \"{lesson}\" does not reference trigger \"{trigger}\"."))
    }

    pub fn last_trigger(id: &str) -> Self {
        Self::coded("LAST_TRIGGER", format!(
            "Refusing to remove the only trigger of active lesson \"{id}\" — it would become unreachable. \
             Add a replacement trigger first (lessons add \"<same rule>\" --topic ...), then untrigger."
        ))
    }
}

impl std::fmt::Display for LessonsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LessonsError {}

impl From<IoFail> for LessonsError {
    fn from(fail: IoFail) -> Self {
        Self::other(fail.message)
    }
}
