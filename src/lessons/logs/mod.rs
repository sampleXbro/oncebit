//! Local logs of recalls, captures and outcomes: files next to the graph, never part of it.
pub mod capture_log;
pub mod effectiveness;
pub mod jsonl;
pub mod outcome;
pub mod outcome_log;
pub mod recall_log;
pub mod records;

use crate::js::Json;
use crate::lessons::graph::dir_guard::lessons_dir_inside_project;
use crate::lessons::graph::paths::lessons_paths;
use crate::sys::fs;

const LIMITS: jsonl::Limits = jsonl::Limits { max_records: 5000, trim_trigger_bytes: 2_000_000 };

/// One of the log files.
struct LogFile(&'static str);

impl LogFile {
    fn path(&self, root: &str) -> String {
        format!("{}/{}", lessons_paths(root).base, self.0)
    }

    fn exists(&self, root: &str) -> bool {
        fs::exists(&self.path(root))
    }

    fn append(&self, root: &str, records: &[Json]) {
        let path = self.path(root);
        // Git stores links, so a cloned project could have its records added to any file of the user.
        if lessons_dir_inside_project(root) && !fs::is_link(&path) {
            jsonl::append(&path, records, LIMITS);
        }
    }

    fn read<T>(&self, root: &str, accept: impl Fn(&Json) -> Option<T>) -> Vec<T> {
        jsonl::read(&self.path(root), LIMITS.trim_trigger_bytes, accept)
    }

    fn read_text(&self, root: &str) -> String {
        jsonl::read_text(&self.path(root), LIMITS.trim_trigger_bytes)
    }
}
