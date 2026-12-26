//! The exact targets of a lessons graph: its literal paths and the reviewed links. The rules are
//! those of projection.mjs. Globs, commands and keywords stay with `oncebit lessons`.
use super::Result;
use oncebit::js::{Json, parse_json, text::strip_bom};
use oncebit::lessons::graph::{self, Graph, Trigger, TriggerKind};
use oncebit::{Error, Index, Lesson, Query};

pub(super) struct Link {
    id: String,
    file: Option<String>,
    symbol: Option<String>,
    check: Option<String>,
}

pub(super) fn parse_graph(text: &str) -> Result<Graph> {
    graph::parse_graph(&parse_json(strip_bom(text))?).map_err(|issues| issues.to_string().into())
}

pub(super) fn parse_links(text: &str) -> Result<Vec<Link>> {
    let value = parse_json(strip_bom(text))?;
    value.as_arr().ok_or("expected an array of links")?.iter().map(parse_link).collect()
}

fn parse_link(value: &Json) -> Result<Link> {
    const INVALID: &str = "invalid link fields";
    let fields = value.as_obj().ok_or(INVALID)?;
    let known = |key: &str| ["id", "file", "symbol", "check"].contains(&key);
    if !fields.iter().all(|(key, value)| known(key) && value.as_str().is_some()) {
        return Err(INVALID.into());
    }
    let field = |key: &str| fields.get(key).and_then(Json::as_str).map(str::to_string);
    let link = Link { id: field("id").ok_or(INVALID)?, file: field("file"), symbol: field("symbol"), check: field("check") };
    if link.file.is_none() && (link.symbol.is_some() || link.check.is_none()) {
        return Err("a link needs a file or check, and a symbol needs a file".into());
    }
    // Its lesson may be gone, so `project` would not see a wrong path.
    link.attach(Lesson::new("probe", "probe")?)?;
    Ok(link)
}

impl Link {
    fn attach(&self, lesson: Lesson) -> std::result::Result<Lesson, Error> {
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

/// A link to a lesson that is gone or retired, and a lesson the index cannot hold, are left out.
pub(super) fn project(graph: &Graph, links: &[Link]) -> Result<Index> {
    let mut index = Index::default();
    for (id, item) in graph.lessons.iter().filter(|(_, item)| item.is_active() && !item.always) {
        let files: Vec<&str> = item.triggers.iter().filter_map(|key| literal(graph.triggers.get(key)?)).collect();
        let links: Vec<&Link> = links.iter().filter(|link| link.id == id).collect();
        if files.is_empty() && links.is_empty() {
            continue;
        }
        let Ok(mut lesson) = Lesson::new(id, &single_line(&item.rule)) else { continue };
        if let Some(noted) = item.evidence.first().and_then(|note| lesson.clone().with_evidence(&single_line(note)).ok()) {
            lesson = noted;
        }
        for file in files {
            lesson = lesson.file(file)?;
        }
        for link in links {
            lesson = link.attach(lesson)?;
        }
        index.teach(lesson)?;
    }
    Ok(index)
}

fn single_line(text: &str) -> String {
    text.replace(char::is_control, " ")
}

/// A path without wildcards. Never approximate glob or command semantics.
fn literal(trigger: &Trigger) -> Option<&str> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_. /-".contains(c);
    let path = trigger.pattern.as_str();
    (trigger.kind == TriggerKind::FileGlob && path.chars().all(plain) && Query::default().file(path).is_ok()).then_some(path)
}
