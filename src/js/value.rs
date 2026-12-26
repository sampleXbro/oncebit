//! A JSON value with JavaScript key order and number type.
use super::map::Map;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Map<Json>),
}

impl Json {
    /// Build an object, leaving out fields without a value (JavaScript `undefined`).
    pub fn object<K: Into<String>>(fields: impl IntoIterator<Item = (K, Option<Json>)>) -> Self {
        Self::Obj(fields.into_iter().filter_map(|(k, v)| Some((k, v?))).collect())
    }

    pub fn strings<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> Self {
        Self::Arr(items.into_iter().map(|s| Self::Str(s.as_ref().to_string())).collect())
    }

    /// The field of an object; `None` for a missing field or another type.
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_obj()?.get(key)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Self::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Self::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_obj(&self) -> Option<&Map<Json>> {
        match self {
            Self::Obj(map) => Some(map),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// The type name used in schema errors: `received <name>`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "boolean",
            Self::Num(n) if n.is_nan() => "NaN",
            Self::Num(f64::INFINITY) => "Infinity",
            Self::Num(f64::NEG_INFINITY) => "-Infinity",
            Self::Num(_) => "number",
            Self::Str(_) => "string",
            Self::Arr(_) => "array",
            Self::Obj(_) => "object",
        }
    }
}

impl From<&str> for Json {
    fn from(value: &str) -> Self {
        Self::Str(value.to_string())
    }
}

impl From<String> for Json {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}

impl From<bool> for Json {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for Json {
    fn from(value: f64) -> Self {
        Self::Num(value)
    }
}

impl From<usize> for Json {
    fn from(value: usize) -> Self {
        Self::Num(value as f64)
    }
}

impl From<Vec<Json>> for Json {
    fn from(value: Vec<Json>) -> Self {
        Self::Arr(value)
    }
}

impl From<Map<Json>> for Json {
    fn from(value: Map<Json>) -> Self {
        Self::Obj(value)
    }
}
