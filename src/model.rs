//! Validated values shared by the engine and the portable format.
use std::collections::BTreeSet;
use std::fmt;

/// Invalid data is rejected before it can enter the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn field(value: &str, max: usize) -> Result<String, Error> {
    if value.trim().is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(Error(format!("expected nonempty single-line text up to {max} bytes")));
    }
    Ok(value.to_owned())
}

pub(crate) fn path(raw: &str) -> Result<String, Error> {
    let path = field(raw, 4096)?.replace('\\', "/");
    let path = path.trim_start_matches("./");
    if path.contains(':') || path.split('/').any(|p| matches!(p, "" | "." | "..")) {
        return Err(Error("expected a repository-relative path without traversal".into()));
    }
    Ok(path.to_owned())
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Key {
    File(String),
    // Keep an explicit link distinct from a copied literal on the same lesson.
    LinkedFile(String),
    Symbol(String, String),
    Check(String),
}

/// Scoped advice. Evidence and check names are data, never executable instructions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    id: String,
    rule: String,
    evidence: Option<String>,
    keys: BTreeSet<Key>,
}

impl Lesson {
    pub fn new(id: &str, rule: &str) -> Result<Self, Error> {
        if id.is_empty()
            || id.len() > 256
            || !id.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        {
            return Err(Error("invalid lesson ID".into()));
        }
        Ok(Self {
            id: id.into(),
            rule: field(rule, 8192)?,
            evidence: None,
            keys: BTreeSet::new(),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn rule(&self) -> &str {
        &self.rule
    }

    pub fn evidence(&self) -> Option<&str> {
        self.evidence.as_deref()
    }

    pub fn with_evidence(mut self, note: &str) -> Result<Self, Error> {
        self.evidence = Some(field(note, 4096)?);
        Ok(self)
    }

    pub fn file(mut self, file: &str) -> Result<Self, Error> {
        self.keys.insert(Key::File(path(file)?));
        Ok(self)
    }

    /// Attach an explicit file link that may also be promoted by a host.
    pub fn linked_file(mut self, file: &str) -> Result<Self, Error> {
        self.keys.insert(Key::LinkedFile(path(file)?));
        Ok(self)
    }

    pub fn symbol(mut self, file: &str, name: &str) -> Result<Self, Error> {
        self.keys.insert(Key::Symbol(path(file)?, field(name, 512)?));
        Ok(self)
    }

    pub fn check(mut self, id: &str) -> Result<Self, Error> {
        self.keys.insert(Key::Check(field(id, 1024)?));
        Ok(self)
    }

    pub(crate) fn has_targets(&self) -> bool {
        !self.keys.is_empty()
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &Key> {
        self.keys.iter()
    }

    pub fn checks(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().filter_map(|k| match k {
            Key::Check(id) => Some(id.as_str()),
            _ => None,
        })
    }
}

/// A query covers the whole patch. Stronger evidence wins regardless of input order.
#[derive(Default, Debug)]
pub struct Query(BTreeSet<Key>);

impl Query {
    pub(crate) fn keys(&self) -> impl Iterator<Item = &Key> {
        self.0.iter()
    }

    fn add_file(&mut self, file: String) {
        self.0.insert(Key::File(file.clone()));
        self.0.insert(Key::LinkedFile(file));
    }

    pub fn file(mut self, file: &str) -> Result<Self, Error> {
        self.add_file(path(file)?);
        Ok(self)
    }

    pub fn symbol(mut self, file: &str, name: &str) -> Result<Self, Error> {
        let file = path(file)?;
        self.0.insert(Key::Symbol(file.clone(), field(name, 512)?));
        self.add_file(file);
        Ok(self)
    }

    pub fn failed_check(mut self, id: &str) -> Result<Self, Error> {
        self.0.insert(Key::Check(field(id, 1024)?));
        Ok(self)
    }
}
