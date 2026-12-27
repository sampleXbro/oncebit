//! The log of captures, also refused ones. It holds counts and ids, never the text of a rule.
use super::LogFile;
use super::recall_log::{is_telemetry_enabled, session_id};
use crate::lessons::capture::add::AddResult;
use crate::lessons::types::{CaptureRecord, KindCounts};
use crate::sys::env::now_iso;

const LOG: LogFile = LogFile("capture-log.jsonl");

/// Records one capture; `None` stands for a refused one.
pub fn record_capture(root: &str, trigger_kinds: KindCounts, result: Option<&AddResult>) {
    if !is_telemetry_enabled(root) {
        return;
    }
    let record = CaptureRecord {
        ts: now_iso(),
        is_new_lesson: result.is_some_and(|added| added.is_new_lesson),
        is_new_topic: result.is_some_and(|added| added.is_new_topic),
        new_trigger_count: result.map_or(0.0, |added| added.new_trigger_ids.len() as f64),
        trigger_kinds,
        blocked: result.is_none(),
        warning_codes: result.iter().flat_map(|added| &added.warnings).map(|w| w.code.to_string()).collect(),
        session: session_id(),
        lesson_id: result.map(|added| added.id.clone()),
    };
    LOG.append(root, &[record.to_json()]);
}

pub fn exists(root: &str) -> bool {
    LOG.exists(root)
}

pub fn read(root: &str) -> Vec<CaptureRecord> {
    LOG.read(root, CaptureRecord::read)
}
