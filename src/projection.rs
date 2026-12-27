//! The exact targets of a lessons graph: its literal paths and the reviewed links. The rules are
//! those of projection.mjs. Globs, commands and keywords stay with `oncebit query`.
use super::Result;
use oncebit::js::{parse_json, text::strip_bom};
use oncebit::lessons::graph::{self, Graph, Trigger, TriggerKind};
use oncebit::links::Link;
use oncebit::{Index, Lesson, Query};

pub(super) fn parse_graph(text: &str) -> Result<Graph> {
    graph::take_graph(parse_json(strip_bom(text))?).map_err(|issues| issues.to_string().into())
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
