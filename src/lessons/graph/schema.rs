//! Schema checks with the issue texts AgentsMesh prints.
use super::issues::SchemaIssues;
use super::model::{Graph, Lesson, Status, Topic, Trigger, TriggerKind};
use crate::js::{Json, Map, Regex, quote, text::slice};
use std::sync::LazyLock;

static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[a-z0-9-]+$", ""));
static DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}(\.\d{1,3})?Z?)?$", ""));

/// Many messages and findings name an id, so a very long one could fill the memory. Capture makes ids of about 60.
const MAX_ID_LENGTH: usize = 300;

const SHORT: &str = "Too small: expected string to have >=1 characters";

/// Reads a graph value, or lists what does not fit the schema.
pub fn parse_graph(raw: &Json) -> Result<Graph, SchemaIssues> {
    let mut check = Check::default();
    let graph = check.graph(raw);
    if check.issues.is_empty() { graph.ok_or_else(SchemaIssues::default) } else { Err(check.issues) }
}

#[derive(Default)]
struct Check {
    path: Vec<String>,
    issues: SchemaIssues,
}

impl Check {
    fn issue(&mut self, message: impl Into<String>) {
        self.issues.add(&self.path, message.into());
    }

    fn at<T>(&mut self, key: &str, run: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(key.to_string());
        let result = run(self);
        self.path.pop();
        result
    }

    fn wrong_type(&mut self, expected: &str, got: Option<&Json>) {
        let received = got.map_or("undefined", Json::type_name);
        self.issue(format!("Invalid input: expected {expected}, received {received}"));
    }

    fn object<'j>(&mut self, value: Option<&'j Json>, expected: &str) -> Option<&'j Map<Json>> {
        let map = value.and_then(Json::as_obj);
        if map.is_none() {
            self.wrong_type(expected, value);
        }
        map
    }

    fn unknown_keys(&mut self, map: &Map<Json>, known: &[&str]) {
        let extra: Vec<String> = map.keys().filter(|key| !known.contains(key)).map(quote).collect();
        if !extra.is_empty() {
            let noun = if extra.len() == 1 { "key" } else { "keys" };
            self.issue(format!("Unrecognized {noun}: {}", extra.join(", ")));
        }
    }

    fn graph(&mut self, raw: &Json) -> Option<Graph> {
        let map = self.object(Some(raw), "object")?;
        let version = map.get("version").and_then(Json::as_num).filter(|v| *v == 1.0 || *v == 2.0);
        if version.is_none() {
            self.at("version", |c| c.issue("Invalid input"));
        }
        let lessons = self.record(map, "lessons", Self::lesson);
        let topics = self.record(map, "topics", |c, value| {
            let map = c.object(Some(value), "object")?;
            let summary = c.text(map, "summary", "topic summary must not be empty");
            c.unknown_keys(map, &["summary"]);
            Some(Topic { summary })
        });
        let triggers = self.record(map, "triggers", |c, value| {
            let map = c.object(Some(value), "object")?;
            let kind = c.option(map, "kind", &TriggerKind::ALL.map(|k| (k.name(), k)));
            let pattern = c.text(map, "pattern", "trigger pattern must not be empty");
            c.unknown_keys(map, &["kind", "pattern"]);
            Some(Trigger { kind: kind?, pattern })
        });
        self.unknown_keys(map, &["version", "lessons", "topics", "triggers"]);
        Some(Graph { version: version? as u32, lessons, topics, triggers })
    }

    fn record<T>(&mut self, map: &Map<Json>, name: &str, mut read: impl FnMut(&mut Self, &Json) -> Option<T>) -> Map<T> {
        self.at(name, |c| {
            let mut out = Map::new();
            for (id, value) in c.object(map.get(name), "record").into_iter().flat_map(Map::iter) {
                if id == "__proto__" {
                    continue;
                }
                if id.len() > MAX_ID_LENGTH {
                    c.issue(format!("The id \"{}…\" has more than {MAX_ID_LENGTH} characters", slice(id, 0, 40)));
                    continue;
                }
                c.at(id, |c| {
                    if !ID.is_match(id) {
                        c.issue("Invalid key in record");
                    } else if let Some(item) = read(c, value) {
                        out.insert(id, item);
                    }
                });
            }
            out
        })
    }

    fn lesson(&mut self, value: &Json) -> Option<Lesson> {
        let map = self.object(Some(value), "object")?;
        let rule = self.text(map, "rule", "lesson rule must not be empty");
        let rationale = map.contains_key("rationale").then(|| self.text(map, "rationale", SHORT));
        let topics = self.list(map, "topics", Self::id);
        if map.get("topics").is_some_and(has_no_length) {
            self.at("topics", |c| c.issue("lesson must reference at least one topic"));
        }
        let triggers = self.list(map, "triggers", Self::id);
        let evidence = self.list(map, "evidence", |c, item| c.filled(item, SHORT));
        let status = self.option(map, "status", &Status::ALL.map(|s| (s.name(), s)));
        let superseded_by = map.get("supersededBy").map(|id| self.at("supersededBy", |c| c.id(id)));
        let created_at = self.at("createdAt", |c| c.shaped(map.get("createdAt"), &DATE, "createdAt must be ISO-8601 date or datetime"));
        let always = map.contains_key("scope");
        if always && map.get("scope").and_then(Json::as_str) != Some("always") {
            self.at("scope", |c| c.issue("Invalid input: expected \"always\""));
        }
        self.unknown_keys(map, &["rule", "rationale", "topics", "triggers", "evidence", "status", "supersededBy", "createdAt", "scope"]);
        Some(Lesson { rule, rationale, topics, triggers, evidence, status: status?, superseded_by, created_at, always })
    }

    fn text(&mut self, map: &Map<Json>, key: &str, empty: &str) -> String {
        self.at(key, |c| match map.get(key) {
            Some(value) => c.filled(value, empty),
            None => {
                c.wrong_type("string", None);
                String::new()
            }
        })
    }

    fn filled(&mut self, value: &Json, empty: &str) -> String {
        match value.as_str() {
            Some(text) if !text.is_empty() => return text.to_string(),
            Some(_) => {}
            None => self.wrong_type("string", Some(value)),
        }
        // The length check also runs for an empty list in the place of a text.
        if has_no_length(value) {
            let list = value.as_arr().is_some() && empty == SHORT;
            self.issue(if list { "Too small: expected array to have >=1 items" } else { empty });
        }
        String::new()
    }

    fn id(&mut self, value: &Json) -> String {
        if value.as_str().is_some_and(|id| id.len() > MAX_ID_LENGTH) {
            self.issue(format!("id has more than {MAX_ID_LENGTH} characters"));
            return String::new();
        }
        self.shaped(Some(value), &ID, "id must be kebab-case")
    }

    fn shaped(&mut self, value: Option<&Json>, shape: &Regex, message: &str) -> String {
        match value.and_then(Json::as_str) {
            Some(text) if shape.is_match(text) => return text.to_string(),
            Some(_) => self.issue(message),
            None => self.wrong_type("string", value),
        }
        String::new()
    }

    fn list(&mut self, map: &Map<Json>, key: &str, mut read: impl FnMut(&mut Self, &Json) -> String) -> Vec<String> {
        self.at(key, |c| match map.get(key).and_then(Json::as_arr) {
            Some(items) => items.iter().enumerate().map(|(i, item)| c.at(&i.to_string(), |c| read(c, item))).collect(),
            None => {
                c.wrong_type("array", map.get(key));
                Vec::new()
            }
        })
    }

    fn option<T: Copy>(&mut self, map: &Map<Json>, key: &str, options: &[(&str, T)]) -> Option<T> {
        let given = map.get(key).and_then(Json::as_str);
        let found = options.iter().find(|(name, _)| given == Some(name)).map(|(_, value)| *value);
        if found.is_none() {
            let names: Vec<String> = options.iter().map(|(name, _)| quote(name)).collect();
            self.at(key, |c| c.issue(format!("Invalid option: expected one of {}", names.join("|"))));
        }
        found
    }
}

fn has_no_length(value: &Json) -> bool {
    matches!(value, Json::Str(text) if text.is_empty()) || matches!(value, Json::Arr(items) if items.is_empty())
}
