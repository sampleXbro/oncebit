//! The lessons graph: its model, schema and text form.
pub mod dir_guard;
mod issues;
pub mod leftovers;
pub mod lock;
mod model;
pub mod mutate;
pub mod paths;
pub mod problem;
pub mod root;
mod schema;
pub mod store;
mod text;

pub use issues::{SchemaIssue, SchemaIssues};
pub use model::{CURRENT_GRAPH_VERSION, Graph, Lesson, MAX_RULE_LENGTH, Status, Topic, Trigger, TriggerKind};
pub use schema::parse_graph;
pub use text::{graph_to_json, lesson_to_json, serialize_graph, stable_json};
