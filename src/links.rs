//! The reviewed links of a project: exact files, symbols and checks for lessons of the shared graph.
use crate::host::NAME;
use crate::js::{Json, parse_json, text::strip_bom};
use crate::lessons::graph::place;
use crate::lessons::text::rule_line::safe_rule_line;
use crate::model::{Error, Lesson, path};

pub struct Link {
    pub id: String,
    pub file: Option<String>,
    pub symbol: Option<String>,
    pub check: Option<String>,
}

#[derive(Default)]
pub struct Links {
    pub good: Vec<Link>,
    /// What is wrong with each of the others.
    pub broken: Vec<String>,
}

/// One bad link costs one link. A file that is no list of links is an error.
pub fn parse_links(text: &str) -> Result<Links, String> {
    // The message quotes the file.
    let value = parse_json(strip_bom(text)).map_err(|error| safe_rule_line(&error.to_string(), 200))?;
    if let Some(version) = value.get("version").and_then(Json::as_num) {
        return Err(format!("links.json has version {version}, newer than this {NAME} can read"));
    }
    let mut links = Links::default();
    for (at, item) in value.as_arr().ok_or("expected an array of links")?.iter().enumerate() {
        match parse_link(item) {
            Ok(link) => links.good.push(link),
            Err(error) => links.broken.push(format!("{}: link {} is left out: {error}", place::links(), at + 1)),
        }
    }
    Ok(links)
}

fn parse_link(value: &Json) -> Result<Link, Error> {
    let invalid = || Error("invalid link fields".into());
    let fields = value.as_obj().ok_or_else(invalid)?;
    let known = |key: &str| ["id", "file", "symbol", "check"].contains(&key);
    if !fields.iter().all(|(key, value)| known(key) && value.as_str().is_some()) {
        return Err(invalid());
    }
    let field = |key: &str| fields.get(key).and_then(Json::as_str).map(str::to_string);
    let mut link = Link { id: field("id").ok_or_else(invalid)?, file: field("file"), symbol: field("symbol"), check: field("check") };
    if link.file.is_none() && (link.symbol.is_some() || link.check.is_none()) {
        return Err(Error("a link needs a file or check, and a symbol needs a file".into()));
    }
    link.file = link.file.as_deref().map(path).transpose()?;
    // Its lesson may be gone, so the index would not see a wrong field.
    link.attach(Lesson::new(&link.id, "probe")?)?;
    Ok(link)
}

impl Link {
    pub fn attach(&self, lesson: Lesson) -> Result<Lesson, Error> {
        let lesson = match (&self.file, &self.symbol) {
            (Some(file), Some(symbol)) => lesson.symbol(file, symbol)?,
            (Some(file), None) => lesson.linked_file(file)?,
            _ => lesson,
        };
        match &self.check {
            Some(check) => lesson.check(check),
            None => Ok(lesson),
        }
    }
}
