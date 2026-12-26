//! Repairing and retiring lessons. Each function here is one change: locked, checked and saved, or nothing.
pub mod deprecate;
pub mod lineage;
pub mod merge;
pub mod strip_markers;
pub mod untrigger;

pub use deprecate::deprecate;
pub use merge::merge;
pub use strip_markers::strip_markers;
pub use untrigger::untrigger;
