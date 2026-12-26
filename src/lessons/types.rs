//! Types shared by recall, ranking, hooks and the logs.
use super::graph::Lesson;

/// What an agent is about to do. A lesson is recalled when any of its triggers matches any field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// Project-relative path of the file about to change.
    pub file: Option<String>,
    /// Shell command about to run.
    pub command: Option<String>,
    /// Free text that describes the task.
    pub keyword: Option<String>,
}

/// Matching work that is left. All patterns of one query share it, so a hostile graph
/// costs a bounded time; without any left a pattern does not match.
#[derive(Clone, Copy, Debug)]
pub struct WorkBudget {
    pub remaining: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Matched<'g> {
    pub id: &'g str,
    pub lesson: &'g Lesson,
    /// Reached by its wording, not by a trigger.
    pub lexical: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ranked {
    pub id: String,
    pub lesson: Lesson,
    pub score: f64,
    pub reason: RankReason,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RankReason {
    pub matched_triggers: Vec<String>,
    pub bm25: f64,
    pub specificity: f64,
    pub topic_coherence: f64,
    pub lexical: bool,
}

/// A cap on the estimated tokens of the returned rules. The first rule is always kept.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TokenBudget {
    #[default]
    Default,
    Unlimited,
    Max(usize),
}

/// A last cut on the ranked lessons, so that only what is really shown counts as delivered.
pub type Trim<'a> = &'a dyn Fn(Vec<Ranked>) -> Vec<Ranked>;

/// Whose already shown lessons a recall leaves out.
#[derive(Clone, Copy, Debug, Default)]
pub struct SessionOptions<'a> {
    /// The id a caller names; it wins over the exported `AGENTSMESH_SESSION_ID`.
    pub id: Option<&'a str>,
    /// Leave nothing out and remember nothing.
    pub no_dedup: bool,
    /// Show a lesson again after this time, for callers that never learn of a context reset.
    pub ttl_ms: Option<i64>,
}

#[derive(Clone, Copy, Default)]
pub struct RecallOptions<'a> {
    pub limit: Option<usize>,
    pub max_tokens: TokenBudget,
    pub session: SessionOptions<'a>,
    /// No limit and no budget; logged as a bypass.
    pub all: bool,
    pub trim: Option<Trim<'a>>,
    /// Leave an old YAML store alone. Hooks set this, because the migration deletes files.
    pub skip_migration: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecallResult {
    pub lessons: Vec<Ranked>,
    /// Matching active lessons before any cap.
    pub total_matches: usize,
    pub corrupt: bool,
    /// The schema version of a graph this build is too old for.
    pub newer_version: Option<f64>,
    /// Matches left out because this session has seen them.
    pub suppressed: usize,
    pub migration_error: Option<String>,
}

/// Log rows can be edited by hand, so their numbers are kept as JavaScript numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KindCounts {
    pub file: f64,
    pub command: f64,
    pub keyword: f64,
    /// Matches by rule text; only recall records have it.
    pub text: Option<f64>,
}

/// One recall in `recall-log.jsonl`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecallRecord {
    pub ts: String,
    pub has_file: bool,
    pub has_command: bool,
    pub has_keyword: bool,
    pub total_matches: f64,
    pub returned_count: f64,
    pub returned_tokens: f64,
    pub truncated: bool,
    pub context_key: Option<String>,
    pub matched_by_kind: KindCounts,
    pub session: Option<String>,
    pub lesson_ids: Option<Vec<String>>,
    pub bypassed: Option<bool>,
}

/// One capture in `capture-log.jsonl`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CaptureRecord {
    pub ts: String,
    pub is_new_lesson: bool,
    pub is_new_topic: bool,
    pub new_trigger_count: f64,
    pub trigger_kinds: KindCounts,
    pub blocked: bool,
    pub warning_codes: Vec<String>,
    pub session: Option<String>,
    pub lesson_id: Option<String>,
}

/// One line of the outcome log.
#[derive(Clone, Debug, PartialEq)]
pub struct OutcomeEvent {
    pub ts: String,
    pub context_key: String,
    pub session: Option<String>,
    pub what: Outcome,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Delivered { lesson_id: String, rank: Option<f64> },
    Failure { error_class: Option<String> },
}
