//! The complete lessons feature of AgentsMesh: recall, capture, curation, merge, hooks and
//! logs over the shared `.agentsmesh/lessons/lessons.json` graph.
//!
//! The names on this page are the stable API. The modules are public too, but they may change with
//! any release. `root` is always the project folder.
//!
//! ```no_run
//! use oncebit::lessons::{Query, RecallOptions, recall_lessons};
//! let query = Query { file: Some("src/link.ts".into()), ..Query::default() };
//! for found in recall_lessons(".", &query, &RecallOptions::default()).lessons {
//!     println!("{}: {}", found.id, found.lesson.rule);
//! }
//! ```
pub mod capture;
pub mod command;
pub mod curate;
pub mod error;
pub mod finding;
pub mod git;
pub mod glob;
pub mod graph;
pub mod hook;
pub mod init;
pub mod legacy;
pub mod linear;
pub mod logs;
pub mod matching;
pub mod ranking;
pub mod recall;
pub mod session;
pub mod stats;
pub mod text;
pub mod types;
pub mod union;
pub mod validate;
pub mod work;

// Recall and capture for ordinary use. Both import an old YAML store first.
pub use capture::add::{AddInput, AddOptions, AddResult, AddTriggers, Warning};
pub use capture::{CaptureResult, capture_lesson};
pub use ranking::{DEFAULT_RECALL_LIMIT, DEFAULT_RECALL_MAX_TOKENS};
pub use recall::recall_lessons;
pub use types::{Query, RankReason, Ranked, RecallOptions, RecallResult, SessionOptions, TokenBudget};

// The graph, and the one way to change it: lock, load, change, check, save.
pub use graph::mutate::mutate_graph;
pub use graph::store::{load_graph, try_load_graph};
pub use graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, parse_graph, serialize_graph};

// Curation, setup and the old YAML store.
pub use curate::strip_markers::strip_legacy_markers;
pub use curate::untrigger::Untriggered;
pub use curate::{deprecate, merge, strip_markers, untrigger};
pub use init::agents::{AGENTS, Agent, agent};
pub use init::{FileChange, HostSetup, InitReport, Tools, contract::PROCEDURAL_RULE, hook_scaffold::HookOutcome, init_lessons};
pub use legacy::auto_migrate::maybe_auto_migrate;
pub use legacy::{Existing, ImportOptions, ImportReport, Imported, import_legacy};
pub use union::graph::merge_graphs;

// Places in a project, and the lock that both programs take before they write.
pub use graph::lock::{acquire_lessons_lock, lessons_lock_path};
pub use graph::paths::{LessonsPaths, find_lessons_project_root, graph_file_path, lessons_paths, to_rel_path};

// The parts below, for programs that keep a graph in memory.
pub use capture::add::add_into;
pub use error::{ErrorKind, LessonsError, Result};
pub use finding::{Finding, Level};
pub use matching::command::is_safe_regex_pattern;
pub use matching::query_lessons;
pub use ranking::{RankOptions, rank_lessons};
pub use types::Matched;
pub use validate::{Report, validate_graph};
