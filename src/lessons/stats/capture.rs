//! Whether lessons are being captured, or refused.
use crate::js::Json;
use crate::lessons::types::CaptureRecord;

#[derive(Clone, Debug, PartialEq)]
pub struct CaptureStats {
    pub total: usize,
    pub blocked: usize,
    pub new_lessons: usize,
    pub upserts: usize,
    pub new_topics: usize,
    pub with_warnings: usize,
    /// Triggers passed to all captures, refused ones too: files, commands, keywords.
    pub triggers: [f64; 3],
}

pub fn summarize_capture(records: &[CaptureRecord]) -> CaptureStats {
    let saved = |test: &dyn Fn(&CaptureRecord) -> bool| records.iter().filter(|r| !r.blocked && test(r)).count();
    let sum = |pick: &dyn Fn(&CaptureRecord) -> f64| records.iter().fold(0.0, |sum, r| sum + pick(r));
    CaptureStats {
        total: records.len(),
        blocked: records.iter().filter(|r| r.blocked).count(),
        new_lessons: saved(&|r| r.is_new_lesson),
        upserts: saved(&|r| !r.is_new_lesson),
        new_topics: saved(&|r| r.is_new_topic),
        with_warnings: saved(&|r| !r.warning_codes.is_empty()),
        triggers: [sum(&|r| r.trigger_kinds.file), sum(&|r| r.trigger_kinds.command), sum(&|r| r.trigger_kinds.keyword)],
    }
}

impl CaptureStats {
    pub fn to_json(&self) -> Json {
        let [file, command, keyword] = self.triggers.map(|n| Some(Json::Num(n)));
        let count = |n: usize| Some(Json::from(n));
        Json::object([
            ("total", count(self.total)),
            ("blocked", count(self.blocked)),
            ("newLessons", count(self.new_lessons)),
            ("upserts", count(self.upserts)),
            ("newTopics", count(self.new_topics)),
            ("withWarnings", count(self.with_warnings)),
            ("byTriggerKind", Some(Json::object([("file", file), ("command", command), ("keyword", keyword)]))),
        ])
    }
}
