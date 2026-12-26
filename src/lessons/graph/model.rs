//! Graph records. Maps keep the order of the file, because recall and reports follow it.
use crate::js::Map;

/// The version this build writes. A higher one comes from a newer AgentsMesh.
pub const CURRENT_GRAPH_VERSION: u32 = 2;

/// A rule is one sentence. Capture refuses a longer one and hooks cut it, but the schema
/// accepts it, so one bad rule cannot switch off recall.
pub const MAX_RULE_LENGTH: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub version: u32,
    pub lessons: Map<Lesson>,
    pub topics: Map<Topic>,
    pub triggers: Map<Trigger>,
}

impl Default for Graph {
    fn default() -> Self {
        Self { version: CURRENT_GRAPH_VERSION, lessons: Map::new(), topics: Map::new(), triggers: Map::new() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub rule: String,
    pub rationale: Option<String>,
    pub topics: Vec<String>,
    pub triggers: Vec<String>,
    pub evidence: Vec<String>,
    pub status: Status,
    pub superseded_by: Option<String>,
    pub created_at: String,
    /// `scope: "always"`: delivered with every task instead of matched by triggers.
    pub always: bool,
}

impl Lesson {
    pub fn is_active(&self) -> bool {
        self.status == Status::Active
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Topic {
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trigger {
    pub kind: TriggerKind,
    pub pattern: String,
}

impl Trigger {
    /// Two triggers with the same key are the same. Ids are made from it, too.
    pub fn key(&self) -> String {
        format!("{}|{}", self.kind.name(), self.pattern)
    }
}

/// A merge keeps the later one of two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    Active,
    Deprecated,
    Superseded,
}

impl Status {
    pub const ALL: [Self; 3] = [Self::Active, Self::Deprecated, Self::Superseded];

    pub fn name(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Deprecated => "deprecated",
            Self::Superseded => "superseded",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerKind {
    FileGlob,
    CommandPattern,
    Keyword,
}

impl TriggerKind {
    pub const ALL: [Self; 3] = [Self::FileGlob, Self::CommandPattern, Self::Keyword];

    pub fn name(self) -> &'static str {
        match self {
            Self::FileGlob => "file_glob",
            Self::CommandPattern => "command_pattern",
            Self::Keyword => "keyword",
        }
    }
}
