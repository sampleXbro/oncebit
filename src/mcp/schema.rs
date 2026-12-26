//! Checks a value against the JSON Schema of a tool or a message. The problems have the order and the words
//! of the validator that AgentsMesh uses (zod); fields that no client ever sees are left out.
use crate::js::{Json, Map, number::num};

/// The largest whole number that JavaScript keeps exactly.
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// Everything wrong with a value, as objects with `code`, `path` and `message`. `None` is a missing value.
pub fn problems(schema: &Json, value: Option<&Json>) -> Vec<Json> {
    let mut check = Check { path: Vec::new(), found: Vec::new() };
    check.value(schema, value);
    check.found
}

pub fn fits(schema: &Json, value: Option<&Json>) -> bool {
    problems(schema, value).is_empty()
}

struct Check {
    path: Vec<Json>,
    found: Vec<Json>,
}

impl Check {
    fn problem(&mut self, fields: impl IntoIterator<Item = (&'static str, Option<Json>)>, message: String) {
        let place = [("path", Some(Json::Arr(self.path.clone()))), ("message", Some(Json::Str(message)))];
        self.found.push(Json::object(fields.into_iter().chain(place)));
    }

    fn coded(&mut self, code: &str, message: String) {
        self.problem([("code", Some(Json::from(code)))], message);
    }

    fn wrong_type(&mut self, expected: &str, value: Option<&Json>) {
        let endless = value.and_then(Json::as_num).filter(|n| n.is_infinite()).map(num);
        let received = endless.as_deref().unwrap_or(value.map_or("undefined", Json::type_name));
        let message = format!("Invalid input: expected {expected}, received {received}");
        let fields = [
            ("expected", Some(Json::from(expected))),
            ("code", Some(Json::from("invalid_type"))),
            ("received", endless.filter(|_| expected == "number").map(Json::from)),
        ];
        self.problem(fields, message);
    }

    /// Check a part of the value: a field or an item.
    fn part(&mut self, place: impl Into<Json>, schema: &Json, value: Option<&Json>) {
        self.path.push(place.into());
        self.value(schema, value);
        self.path.pop();
    }

    fn value(&mut self, schema: &Json, value: Option<&Json>) {
        let list = |key: &str| schema.get(key).and_then(Json::as_arr);
        if let Some(options) = list("anyOf") {
            if !options.iter().any(|option| fits(option, value)) {
                self.coded("invalid_union", "Invalid input".into());
            }
        } else if let Some(parts) = list("allOf") {
            parts.iter().for_each(|part| self.value(part, value));
        } else if let Some(only) = schema.get("const") {
            self.one_of(std::slice::from_ref(only), value);
        } else if let Some(options) = list("enum") {
            self.one_of(options, value);
        } else if let Some(kind) = schema.get("type") {
            self.typed(schema, kind.as_str(), value);
        }
    }

    fn one_of(&mut self, options: &[Json], value: Option<&Json>) {
        if value.is_some_and(|value| options.contains(value)) {
            return;
        }
        let names: Vec<String> = options.iter().filter_map(Json::as_str).map(|name| format!("\"{name}\"")).collect();
        let expected = if options.len() == 1 { "Invalid input: expected" } else { "Invalid option: expected one of" };
        let fields = [("code", Some(Json::from("invalid_value"))), ("values", Some(Json::Arr(options.to_vec())))];
        self.problem(fields, format!("{expected} {}", names.join("|")));
    }

    fn typed(&mut self, schema: &Json, kind: Option<&str>, value: Option<&Json>) {
        match (kind, value) {
            (Some("string"), Some(Json::Str(_))) | (Some("boolean"), Some(Json::Bool(_))) => {}
            (Some("number"), Some(Json::Num(n))) if n.is_finite() => {}
            (Some("integer"), Some(Json::Num(n))) if n.is_finite() => self.integer(schema, *n),
            (Some("array"), Some(Json::Arr(items))) => self.items(schema, items),
            (Some("object"), Some(Json::Obj(fields))) => self.fields(schema, fields),
            // Only free-form maps limit the names of their fields.
            (Some("object"), _) if schema.get("propertyNames").is_some() => self.wrong_type("record", value),
            (Some("integer"), _) => self.wrong_type("number", value),
            (Some(kind), _) => self.wrong_type(kind, value),
            // A list of types: anything that can have fields.
            (None, Some(Json::Obj(_) | Json::Arr(_))) => {}
            (None, _) => self.coded("custom", "Invalid input".into()),
        }
        if schema.get("minLength").is_some() {
            self.not_empty(value);
        }
    }

    fn integer(&mut self, schema: &Json, n: f64) {
        if n.fract() != 0.0 {
            return self.coded("invalid_type", "Invalid input: expected int, received number".into());
        }
        if n > MAX_SAFE {
            self.coded("too_big", format!("Too big: expected int to be <={MAX_SAFE}"));
        }
        if n < -MAX_SAFE {
            self.coded("too_small", format!("Too small: expected int to be >=-{MAX_SAFE}"));
        }
        if let Some(limit) = schema.get("exclusiveMinimum").and_then(Json::as_num).filter(|limit| n <= *limit) {
            self.coded("too_small", format!("Too small: expected number to be >{limit}"));
        }
    }

    /// The host also measures what has the wrong type, if it has a length.
    fn not_empty(&mut self, value: Option<&Json>) {
        let expected = match value {
            Some(Json::Str(text)) if text.is_empty() => "string to have >=1 characters",
            Some(Json::Arr(items)) if items.is_empty() => "array to have >=1 items",
            Some(Json::Obj(fields)) if fields.get("length").is_some_and(|n| n.as_num().unwrap_or(0.0) < 1.0) => "unknown to be >=1",
            _ => return,
        };
        self.coded("too_small", format!("Too small: expected {expected}"));
    }

    fn items(&mut self, schema: &Json, items: &[Json]) {
        if let Some(part) = schema.get("items") {
            items.iter().enumerate().for_each(|(i, item)| self.part(i, part, Some(item)));
        }
    }

    fn fields(&mut self, schema: &Json, fields: &Map<Json>) {
        let known = schema.get("properties").and_then(Json::as_obj);
        let required = schema.get("required").and_then(Json::as_arr).unwrap_or_default();
        for (name, part) in known.iter().flat_map(|known| known.iter()) {
            let field = fields.get(name);
            if field.is_some() || required.iter().any(|needed| needed.as_str() == Some(name)) {
                self.part(name, part, field);
            }
        }
        let others = fields.iter().filter(|(name, _)| !known.is_some_and(|known| known.contains_key(name)));
        match schema.get("additionalProperties") {
            Some(Json::Bool(false)) => self.unknown(others.map(|(name, _)| name).collect()),
            Some(part) => others.for_each(|(name, field)| self.part(name, part, Some(field))),
            None => {}
        }
    }

    fn unknown(&mut self, names: Vec<&str>) {
        if names.is_empty() {
            return;
        }
        let shown: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
        let message = format!("Unrecognized key{}: {}", if names.len() > 1 { "s" } else { "" }, shown.join(", "));
        self.problem([("code", Some(Json::from("unrecognized_keys"))), ("keys", Some(Json::strings(names)))], message);
    }
}
