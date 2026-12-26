//! The rows of the logs. People can edit or merge a log, so a reader keeps only rows whose fields
//! have the right types. An optional field is checked only when it is there: old rows still count.
use crate::js::Json;
use crate::lessons::types::{CaptureRecord, KindCounts, Outcome, OutcomeEvent, RecallRecord};

fn string(value: &Json) -> Option<String> {
    value.as_str().map(str::to_string)
}

/// JSON can spell a number that is too large for JavaScript.
fn number(value: &Json) -> Option<f64> {
    value.as_num().filter(|n| n.is_finite())
}

fn strings(value: &Json) -> Option<Vec<String>> {
    value.as_arr()?.iter().map(string).collect()
}

/// `Some(None)` when the field is missing, `None` when it has a wrong type.
fn optional<T>(row: &Json, key: &str, read: impl Fn(&Json) -> Option<T>) -> Option<Option<T>> {
    row.get(key).map_or(Some(None), |value| read(value).map(Some))
}

fn read_counts(value: &Json) -> Option<KindCounts> {
    let count = |key: &str| number(value.get(key)?);
    let text = value.get("text").and_then(number);
    Some(KindCounts { file: count("file")?, command: count("command")?, keyword: count("keyword")?, text })
}

impl KindCounts {
    fn to_json(self) -> Json {
        Json::object([
            ("file", Some(Json::Num(self.file))),
            ("command", Some(Json::Num(self.command))),
            ("keyword", Some(Json::Num(self.keyword))),
            ("text", self.text.map(Json::Num)),
        ])
    }
}

fn optional_text(value: &Option<String>) -> Option<Json> {
    value.as_deref().map(Json::from)
}

impl RecallRecord {
    pub fn read(row: &Json) -> Option<Self> {
        let flag = |key: &str| row.get(key)?.as_bool();
        let count = |key: &str| number(row.get(key)?);
        Some(Self {
            ts: string(row.get("ts")?)?,
            has_file: flag("hasFile")?,
            has_command: flag("hasCommand")?,
            has_keyword: flag("hasKeyword")?,
            total_matches: count("totalMatches")?,
            returned_count: count("returnedCount")?,
            returned_tokens: count("returnedTokens")?,
            truncated: flag("truncated")?,
            context_key: optional(row, "contextKey", string)?,
            matched_by_kind: read_counts(row.get("matchedByKind")?)?,
            session: optional(row, "session", string)?,
            lesson_ids: optional(row, "lessonIds", strings)?,
            bypassed: optional(row, "bypassed", Json::as_bool)?,
        })
    }

    pub fn to_json(&self) -> Json {
        Json::object([
            ("ts", Some(Json::from(self.ts.as_str()))),
            ("hasFile", Some(Json::Bool(self.has_file))),
            ("hasCommand", Some(Json::Bool(self.has_command))),
            ("hasKeyword", Some(Json::Bool(self.has_keyword))),
            ("totalMatches", Some(Json::Num(self.total_matches))),
            ("returnedCount", Some(Json::Num(self.returned_count))),
            ("returnedTokens", Some(Json::Num(self.returned_tokens))),
            ("truncated", Some(Json::Bool(self.truncated))),
            ("contextKey", optional_text(&self.context_key)),
            ("matchedByKind", Some(self.matched_by_kind.to_json())),
            ("lessonIds", self.lesson_ids.as_ref().map(Json::strings)),
            ("bypassed", self.bypassed.map(Json::Bool)),
            ("session", optional_text(&self.session)),
        ])
    }
}

impl CaptureRecord {
    pub fn read(row: &Json) -> Option<Self> {
        let flag = |key: &str| row.get(key)?.as_bool();
        Some(Self {
            ts: string(row.get("ts")?)?,
            is_new_lesson: flag("isNewLesson")?,
            is_new_topic: flag("isNewTopic")?,
            new_trigger_count: number(row.get("newTriggerCount")?)?,
            trigger_kinds: read_counts(row.get("triggerKinds")?)?,
            blocked: flag("blocked")?,
            warning_codes: strings(row.get("warningCodes")?)?,
            session: optional(row, "session", string)?,
            lesson_id: optional(row, "lessonId", string)?,
        })
    }

    pub fn to_json(&self) -> Json {
        Json::object([
            ("ts", Some(Json::from(self.ts.as_str()))),
            ("isNewLesson", Some(Json::Bool(self.is_new_lesson))),
            ("isNewTopic", Some(Json::Bool(self.is_new_topic))),
            ("newTriggerCount", Some(Json::Num(self.new_trigger_count))),
            ("triggerKinds", Some(self.trigger_kinds.to_json())),
            ("blocked", Some(Json::Bool(self.blocked))),
            ("warningCodes", Some(Json::strings(&self.warning_codes))),
            ("session", optional_text(&self.session)),
            ("lessonId", optional_text(&self.lesson_id)),
        ])
    }
}

impl OutcomeEvent {
    pub fn read(row: &Json) -> Option<Self> {
        let what = match row.get("kind")?.as_str()? {
            "delivered" => Outcome::Delivered {
                lesson_id: string(row.get("lessonId")?)?,
                rank: optional(row, "rank", number)?,
            },
            "failure" => Outcome::Failure { error_class: optional(row, "errorClass", string)? },
            _ => return None,
        };
        Some(Self {
            ts: string(row.get("ts")?)?,
            context_key: string(row.get("contextKey")?)?,
            session: optional(row, "session", string)?,
            what,
        })
    }

    pub fn to_json(&self) -> Json {
        let ts = ("ts", Some(Json::from(self.ts.as_str())));
        let key = ("contextKey", Some(Json::from(self.context_key.as_str())));
        let session = ("session", optional_text(&self.session));
        match &self.what {
            Outcome::Delivered { lesson_id, rank } => Json::object([
                ts,
                ("kind", Some(Json::from("delivered"))),
                ("lessonId", Some(Json::from(lesson_id.as_str()))),
                key,
                ("rank", rank.map(Json::Num)),
                session,
            ]),
            Outcome::Failure { error_class } => Json::object([
                ts,
                ("kind", Some(Json::from("failure"))),
                key,
                ("errorClass", optional_text(error_class)),
                session,
            ]),
        }
    }
}
