//! The index of the old store: what it must hold, and its problems in the form AgentsMesh prints.
use crate::js::{Json, to_json_pretty};
use crate::lessons::capture::add::AddTriggers;
use crate::lessons::error::{LessonsError, Result};

/// A topic with its rule file and the triggers that all its rules share.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cluster {
    pub topic: String,
    pub file: String,
    pub summary: String,
    pub triggers: AddTriggers,
}

/// The other issues are only counted.
const MAX_ISSUES: usize = 100;

/// The topics of an index. The error text lists what is wrong, as JSON.
pub fn parse_index(index: &Json) -> Result<Vec<Cluster>> {
    let mut check = Check::default();
    let clusters = check.index(index);
    if check.issues.is_empty() {
        return Ok(clusters);
    }
    if check.more > 0 {
        check.issues.push(Json::object([("message", Some(Json::Str(format!("and {} more", check.more))))]));
    }
    Err(LessonsError::other(to_json_pretty(&Json::Arr(check.issues))))
}

#[derive(Default)]
struct Check {
    path: Vec<Json>,
    issues: Vec<Json>,
    more: usize,
}

impl Check {
    fn issue<const N: usize>(&mut self, fields: [(&str, Json); N], message: String) {
        if self.issues.len() == MAX_ISSUES {
            self.more += 1;
            return;
        }
        let place = [("path", Json::Arr(self.path.clone())), ("message", Json::Str(message))];
        self.issues.push(Json::object(fields.into_iter().chain(place).map(|(name, value)| (name, Some(value)))));
    }

    fn wrong_type(&mut self, expected: &str, value: Option<&Json>) {
        let received = value.map_or("undefined", Json::type_name);
        let fields = [("expected", Json::from(expected)), ("code", Json::from("invalid_type"))];
        self.issue(fields, format!("Invalid input: expected {expected}, received {received}"));
    }

    fn at<T>(&mut self, place: impl Into<Json>, read: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(place.into());
        let result = read(self);
        self.path.pop();
        result
    }

    fn index(&mut self, value: &Json) -> Vec<Cluster> {
        let Some(index) = self.object(Some(value)) else { return Vec::new() };
        if index.get("version").and_then(Json::as_num) != Some(1.0) {
            let fields = [("code", Json::from("invalid_value")), ("values", Json::Arr(vec![Json::Num(1.0)]))];
            self.at("version", |c| c.issue(fields, "Invalid input: expected 1".into()));
        }
        self.at("clusters", |c| c.list(index.get("clusters"), Self::cluster))
    }

    fn cluster(&mut self, value: &Json) -> Cluster {
        let Some(cluster) = self.object(Some(value)) else { return Cluster::default() };
        let is_id = |text: &str| !text.is_empty() && text.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'));
        Cluster {
            topic: self.at("topic", |c| c.shaped(cluster.get("topic"), "/^[a-z0-9-]+$/", is_id)),
            file: self.at("file", |c| c.shaped(cluster.get("file"), r"/\.md$/", |text| text.ends_with(".md"))),
            summary: self.at("summary", |c| c.filled(cluster.get("summary"))),
            triggers: self.at("triggers", |c| c.triggers(cluster.get("triggers"))),
        }
    }

    fn triggers(&mut self, value: Option<&Json>) -> AddTriggers {
        let Some(triggers) = self.object(value) else { return AddTriggers::default() };
        let known = self.issues.len();
        let mut patterns = |name| self.at(name, |c| c.list(triggers.get(name), |c, item| c.text(Some(item))));
        let (files, commands, keywords) = (patterns("file_globs"), patterns("command_patterns"), patterns("keywords"));
        if self.issues.len() == known && files.is_empty() && commands.is_empty() && keywords.is_empty() {
            self.issue([("code", Json::from("custom"))], "cluster must declare at least one trigger of any type".into());
        }
        AddTriggers { files, commands, keywords }
    }

    fn object<'j>(&mut self, value: Option<&'j Json>) -> Option<&'j Json> {
        let object = value.filter(|value| value.as_obj().is_some());
        if object.is_none() {
            self.wrong_type("object", value);
        }
        object
    }

    fn list<T>(&mut self, value: Option<&Json>, mut read: impl FnMut(&mut Self, &Json) -> T) -> Vec<T> {
        let Some(items) = value.and_then(Json::as_arr) else {
            self.wrong_type("array", value);
            return Vec::new();
        };
        items.iter().enumerate().map(|(i, item)| self.at(i, |c| read(c, item))).collect()
    }

    fn text(&mut self, value: Option<&Json>) -> String {
        let text = value.and_then(Json::as_str);
        if text.is_none() {
            self.wrong_type("string", value);
        }
        text.unwrap_or_default().to_string()
    }

    fn shaped(&mut self, value: Option<&Json>, shape: &str, fits: fn(&str) -> bool) -> String {
        if value.and_then(Json::as_str).is_some_and(|text| !fits(text)) {
            let fields = [("origin", "string"), ("code", "invalid_format"), ("format", "regex"), ("pattern", shape)];
            self.issue(fields.map(|(name, text)| (name, Json::from(text))), format!("Invalid string: must match pattern {shape}"));
        }
        self.text(value)
    }

    /// A text that is not empty. An empty list, or an object without `length`, in its place is measured too.
    fn filled(&mut self, value: Option<&Json>) -> String {
        let text = self.text(value);
        let (origin, wanted) = match value {
            Some(Json::Str(text)) if text.is_empty() => ("string", "to have >=1 characters"),
            Some(Json::Arr(items)) if items.is_empty() => ("array", "to have >=1 items"),
            Some(Json::Obj(fields)) if fields.get("length").and_then(Json::as_num).is_some_and(|n| n < 1.0) => ("unknown", "to be >=1"),
            _ => return text,
        };
        let fields = [("origin", Json::from(origin)), ("code", Json::from("too_small")), ("minimum", Json::Num(1.0)), ("inclusive", Json::Bool(true))];
        self.issue(fields, format!("Too small: expected {origin} {wanted}"));
        text
    }
}
