//! The parts of the schema checks: they note each issue with the path to its value.
use super::issues::SchemaIssues;
use super::shape::{MAX_ID_LENGTH, is_id};
use crate::js::{Json, Map, quote};
use std::mem::take;

pub(super) const SHORT: &str = "Too small: expected string to have >=1 characters";

/// A part of the path to a value. It becomes a text only for an issue, and a good graph has none.
#[derive(Clone, Copy)]
pub(super) enum Step<'j> {
    Key(&'j str),
    Item(usize),
}

#[derive(Default)]
pub(super) struct Check<'j> {
    path: Vec<Step<'j>>,
    pub(super) issues: SchemaIssues,
}

impl<'j> Check<'j> {
    pub(super) fn issue(&mut self, message: impl Into<String>) {
        let text = |step: &Step| match step {
            Step::Key(key) => key.to_string(),
            Step::Item(at) => at.to_string(),
        };
        self.issues.add(|| self.path.iter().map(text).collect(), message.into());
    }

    pub(super) fn at<T>(&mut self, step: Step<'j>, run: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(step);
        let result = run(self);
        self.path.pop();
        result
    }

    fn wrong_type(&mut self, expected: &str, got: Option<&Json>) {
        let received = got.map_or("undefined", Json::type_name);
        self.issue(format!("Invalid input: expected {expected}, received {received}"));
    }

    pub(super) fn object(&mut self, value: Option<&'j mut Json>, expected: &str) -> Option<&'j mut Map<Json>> {
        match value {
            Some(Json::Obj(map)) => Some(map),
            other => {
                self.wrong_type(expected, other.as_deref());
                None
            }
        }
    }

    pub(super) fn unknown_keys(&mut self, extra: &[String]) {
        if !extra.is_empty() {
            let noun = if extra.len() == 1 { "key" } else { "keys" };
            self.issue(format!("Unrecognized {noun}: {}", extra.join(", ")));
        }
    }

    pub(super) fn text(&mut self, value: Option<&mut Json>, key: &'j str, empty: &str) -> String {
        self.at(Step::Key(key), |c| match value {
            Some(value) => c.filled(value, empty),
            None => {
                c.wrong_type("string", None);
                String::new()
            }
        })
    }

    pub(super) fn filled(&mut self, value: &mut Json, empty: &str) -> String {
        match value {
            Json::Str(text) if !text.is_empty() => return take(text),
            Json::Str(_) => {}
            _ => self.wrong_type("string", Some(value)),
        }
        // The length check also runs for an empty list in the place of a text.
        if has_no_length(value) {
            let list = value.as_arr().is_some() && empty == SHORT;
            self.issue(if list { "Too small: expected array to have >=1 items" } else { empty });
        }
        String::new()
    }

    pub(super) fn id(&mut self, value: &mut Json) -> String {
        if value.as_str().is_some_and(|id| id.len() > MAX_ID_LENGTH) {
            self.issue(format!("id has more than {MAX_ID_LENGTH} characters"));
            return String::new();
        }
        self.shaped(Some(value), is_id, "id must be kebab-case")
    }

    pub(super) fn shaped(&mut self, value: Option<&mut Json>, fits: fn(&str) -> bool, message: &str) -> String {
        match value {
            Some(Json::Str(text)) if fits(text) => return take(text),
            Some(Json::Str(_)) => self.issue(message),
            other => self.wrong_type("string", other.as_deref()),
        }
        String::new()
    }

    pub(super) fn list(&mut self, value: Option<&mut Json>, key: &'j str, mut read: impl FnMut(&mut Self, &mut Json) -> String) -> Vec<String> {
        self.at(Step::Key(key), |c| match value {
            Some(Json::Arr(items)) => items.iter_mut().enumerate().map(|(i, item)| c.at(Step::Item(i), |c| read(c, item))).collect(),
            other => {
                c.wrong_type("array", other.as_deref());
                Vec::new()
            }
        })
    }

    pub(super) fn option<T: Copy>(&mut self, value: Option<&mut Json>, key: &'j str, options: &[(&str, T)]) -> Option<T> {
        let given = value.as_deref().and_then(Json::as_str);
        let found = options.iter().find(|(name, _)| given == Some(name)).map(|(_, value)| *value);
        if found.is_none() {
            let names: Vec<String> = options.iter().map(|(name, _)| quote(name)).collect();
            self.at(Step::Key(key), |c| c.issue(format!("Invalid option: expected one of {}", names.join("|"))));
        }
        found
    }
}

/// The values of these keys, and the other keys as they are shown in an issue.
pub(super) fn fields<'j, const N: usize>(map: &'j mut Map<Json>, names: [&str; N]) -> ([Option<&'j mut Json>; N], Vec<String>) {
    let mut found = [const { None }; N];
    let mut extra = Vec::new();
    for (key, value) in map.iter_mut() {
        match names.iter().position(|name| *name == key) {
            Some(at) => found[at] = Some(value),
            None => extra.push(quote(key)),
        }
    }
    (found, extra)
}

pub(super) fn has_no_length(value: &Json) -> bool {
    matches!(value, Json::Str(text) if text.is_empty()) || matches!(value, Json::Arr(items) if items.is_empty())
}
