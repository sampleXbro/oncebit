//! `lessons journal`: every lesson in the order of its date.
use super::{Call, setup_hint};
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, text};
use crate::lessons::error::Result;
use crate::lessons::graph::{Lesson, store::try_load_graph};

pub fn run(call: &Call) -> Result<Outcome> {
    let graph = try_load_graph(call.root)?.unwrap_or_default();
    let mut entries: Vec<(&str, &Lesson)> = graph.lessons.iter().collect();
    entries.sort_by(|a, b| text::cmp(&a.1.created_at, &b.1.created_at).then_with(|| text::cmp(a.0, b.0)));

    let hint = setup_hint(call.root);
    let mut lines: Vec<Line> = entries.iter().map(|(id, lesson)| Line::Info(entry_line(id, lesson))).collect();
    lines.extend(hint.map(|hint| Line::Warn(hint.into())));
    let rows = entries.iter().map(|(id, lesson)| entry_json(id, lesson)).collect();
    let data = [("entries", Some(Json::Arr(rows))), ("setupHint", hint.map(Json::from))];
    Ok(Outcome::ok(Json::object(data), lines))
}

fn entry_line(id: &str, lesson: &Lesson) -> String {
    let mark = match &lesson.superseded_by {
        Some(by) => format!("[superseded by {by}] "),
        None if lesson.is_active() => String::new(),
        None => format!("[{}] ", lesson.status.name()),
    };
    format!("{}  {id}  {mark}{}", lesson.created_at, lesson.rule)
}

fn entry_json(id: &str, lesson: &Lesson) -> Json {
    Json::object([
        ("id", Some(Json::from(id))),
        ("rule", Some(Json::from(lesson.rule.as_str()))),
        ("createdAt", Some(Json::from(lesson.created_at.as_str()))),
        ("topics", Some(Json::strings(&lesson.topics))),
        ("status", Some(Json::from(lesson.status.name()))),
        ("supersededBy", lesson.superseded_by.as_deref().map(Json::from)),
    ])
}
