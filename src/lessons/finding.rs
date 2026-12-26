//! One result of checking a graph.
use crate::js::Json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub level: Level,
    pub code: &'static str,
    pub message: String,
    pub lesson_id: Option<String>,
    /// Every lesson that one summary finding covers.
    pub lesson_ids: Option<Vec<String>>,
    pub topic_id: Option<String>,
    pub trigger_id: Option<String>,
}

impl Finding {
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(Level::Error, code, message.into())
    }

    pub fn warning(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(Level::Warning, code, message.into())
    }

    fn new(level: Level, code: &'static str, message: String) -> Self {
        Self { level, code, message, lesson_id: None, lesson_ids: None, topic_id: None, trigger_id: None }
    }

    pub fn lesson(mut self, id: &str) -> Self {
        self.lesson_id = Some(id.to_string());
        self
    }

    pub fn lessons(mut self, ids: Vec<String>) -> Self {
        self.lesson_ids = Some(ids);
        self
    }

    pub fn topic(mut self, id: &str) -> Self {
        self.topic_id = Some(id.to_string());
        self
    }

    pub fn trigger(mut self, id: &str) -> Self {
        self.trigger_id = Some(id.to_string());
        self
    }

    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }

    pub fn to_json(&self) -> Json {
        let id = |id: &Option<String>| id.as_deref().map(Json::from);
        // The host names the lessons first in the two findings that come from the logs.
        let from_logs = matches!(self.code, "INEFFECTIVE_LESSON" | "NEVER_RECALLED");
        let message = |here: bool| here.then(|| Json::from(self.message.as_str()));
        Json::object([
            ("level", Some(Json::from(self.level.name()))),
            ("code", Some(Json::from(self.code))),
            ("message", message(!from_logs)),
            ("lessonId", id(&self.lesson_id)),
            ("lessonIds", self.lesson_ids.as_ref().map(Json::strings)),
            ("message", message(from_logs)),
            ("topicId", id(&self.topic_id)),
            ("triggerId", id(&self.trigger_id)),
        ])
    }
}

/// The codes in the order in which they turn up, each one once.
pub fn distinct_codes<'f>(findings: impl IntoIterator<Item = &'f Finding>) -> Vec<&'static str> {
    let mut codes = Vec::new();
    for finding in findings {
        if !codes.contains(&finding.code) {
            codes.push(finding.code);
        }
    }
    codes
}
