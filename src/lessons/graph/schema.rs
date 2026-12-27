//! Schema checks. The issue texts are the ones of zod, a validator that many people know.
use super::check::{Check, SHORT, Step, fields, has_no_length};
use super::issues::SchemaIssues;
use super::model::{Graph, Lesson, Status, Topic, Trigger, TriggerKind};
use super::shape::{MAX_ID_LENGTH, is_date, is_id};
use crate::js::{Json, Map, text::slice};

const GRAPH_KEYS: [&str; 4] = ["version", "lessons", "topics", "triggers"];
const LESSON_KEYS: [&str; 9] = ["rule", "rationale", "topics", "triggers", "evidence", "status", "supersededBy", "createdAt", "scope"];

/// Reads a graph value, or lists what does not fit the schema.
pub fn parse_graph(raw: &Json) -> Result<Graph, SchemaIssues> {
    take_graph(raw.clone())
}

/// The same for a value that nobody needs any more: its texts are moved and not copied.
pub fn take_graph(mut raw: Json) -> Result<Graph, SchemaIssues> {
    let mut check = Check::default();
    let graph = check.graph(&mut raw);
    if check.issues.is_empty() { graph.ok_or_else(SchemaIssues::default) } else { Err(check.issues) }
}

impl<'j> Check<'j> {
    fn graph(&mut self, raw: &'j mut Json) -> Option<Graph> {
        let ([version, lessons, topics, triggers], extra) = fields(self.object(Some(raw), "object")?, GRAPH_KEYS);
        let version = version.and_then(|v| v.as_num()).filter(|v| *v == 1.0 || *v == 2.0);
        if version.is_none() {
            self.at(Step::Key("version"), |c| c.issue("Invalid input"));
        }
        let lessons = self.record(lessons, "lessons", Self::lesson);
        let topics = self.record(topics, "topics", |c, value| {
            let ([summary], extra) = fields(c.object(Some(value), "object")?, ["summary"]);
            let summary = c.text(summary, "summary", "topic summary must not be empty");
            c.unknown_keys(&extra);
            Some(Topic { summary })
        });
        let triggers = self.record(triggers, "triggers", |c, value| {
            let ([kind, pattern], extra) = fields(c.object(Some(value), "object")?, ["kind", "pattern"]);
            let kind = c.option(kind, "kind", &TriggerKind::ALL.map(|k| (k.name(), k)));
            let pattern = c.text(pattern, "pattern", "trigger pattern must not be empty");
            c.unknown_keys(&extra);
            Some(Trigger { kind: kind?, pattern })
        });
        self.unknown_keys(&extra);
        Some(Graph { version: version? as u32, lessons, topics, triggers })
    }

    fn record<T>(&mut self, value: Option<&'j mut Json>, name: &'j str, mut read: impl FnMut(&mut Self, &'j mut Json) -> Option<T>) -> Map<T> {
        self.at(Step::Key(name), |c| {
            let mut found = Vec::new();
            for (id, value) in c.object(value, "record").into_iter().flat_map(Map::iter_mut) {
                if id == "__proto__" {
                    continue;
                }
                if id.len() > MAX_ID_LENGTH {
                    c.issue(format!("The id \"{}…\" has more than {MAX_ID_LENGTH} characters", slice(id, 0, 40)));
                    continue;
                }
                c.at(Step::Key(id), |c| {
                    if !is_id(id) {
                        c.issue("Invalid key in record");
                    } else if let Some(item) = read(c, value) {
                        found.push((id.to_string(), item));
                    }
                });
            }
            found.into()
        })
    }

    fn lesson(&mut self, value: &'j mut Json) -> Option<Lesson> {
        let (values, extra) = fields(self.object(Some(value), "object")?, LESSON_KEYS);
        let [rule, rationale, topics, triggers, evidence, status, superseded_by, created_at, scope] = values;
        let rule = self.text(rule, "rule", "lesson rule must not be empty");
        let rationale = rationale.map(|value| self.text(Some(value), "rationale", SHORT));
        let no_topics = topics.as_deref().is_some_and(has_no_length);
        let topics = self.list(topics, "topics", Self::id);
        if no_topics {
            self.at(Step::Key("topics"), |c| c.issue("lesson must reference at least one topic"));
        }
        let triggers = self.list(triggers, "triggers", Self::id);
        let evidence = self.list(evidence, "evidence", |c, item| c.filled(item, SHORT));
        let status = self.option(status, "status", &Status::ALL.map(|s| (s.name(), s)));
        let superseded_by = superseded_by.map(|id| self.at(Step::Key("supersededBy"), |c| c.id(id)));
        let created_at = self.at(Step::Key("createdAt"), |c| c.shaped(created_at, is_date, "createdAt must be ISO-8601 date or datetime"));
        let always = scope.is_some();
        if scope.is_some_and(|scope| scope.as_str() != Some("always")) {
            self.at(Step::Key("scope"), |c| c.issue("Invalid input: expected \"always\""));
        }
        self.unknown_keys(&extra);
        Some(Lesson { rule, rationale, topics, triggers, evidence, status: status?, superseded_by, created_at, always })
    }
}
