//! `lessons_topics` and `lessons_show`: what the graph holds.
use super::errors::{McpError, Result};
use super::guards::readable_graph;
use super::tools::{Input, clamped};
use crate::js::{Json, text};
use crate::lessons::graph::{Graph, Lesson, MAX_RULE_LENGTH};
use crate::lessons::legacy::auto_migrate::maybe_auto_migrate;
use crate::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, cap_rule_payload, clamp_text};

/// The graph for a tool that only reads. Outside a project it is empty.
fn read_graph(input: &Input) -> Result<Graph> {
    let Some(root) = input.root else { return Ok(Graph::default()) };
    maybe_auto_migrate(root)?;
    Ok(readable_graph(root)?.unwrap_or_default())
}

pub fn topics(input: &Input) -> Result<Json> {
    let graph = read_graph(input)?;
    let mut topics: Vec<(&str, &str)> = graph.topics.iter().map(|(id, topic)| (id, topic.summary.as_str())).collect();
    topics.sort_by(|a, b| text::cmp(a.0, b.0));
    let row = |(id, summary): &(&str, &str)| Json::object([("id", Some(Json::from(*id))), ("summary", Some(Json::from(*summary)))]);
    Ok(Json::object([("topics", Some(Json::Arr(topics.iter().map(row).collect())))]))
}

/// A topic with its lessons of every status, or one lesson when no topic has that id.
pub fn show(input: &Input) -> Result<Json> {
    let subject = input.text("topic").unwrap_or_default();
    let graph = read_graph(input)?;
    if let Some(topic) = graph.topics.get(subject) {
        return Ok(topic_with_lessons(&graph, subject, &topic.summary));
    }
    match graph.lessons.get(subject) {
        Some(lesson) => Ok(Json::object([("lesson", Some(entry(subject, lesson)))])),
        None => Err(McpError::new("NOT_FOUND", format!("lessons_show: unknown topic or lesson id \"{subject}\"."), None)),
    }
}

fn topic_with_lessons(graph: &Graph, id: &str, summary: &str) -> Json {
    let in_topic = |lesson: &Lesson| lesson.topics.iter().any(|topic| topic == id);
    let mut lessons: Vec<(&str, &Lesson)> = graph.lessons.iter().filter(|(_, lesson)| in_topic(lesson)).collect();
    lessons.sort_by(|a, b| text::cmp(a.0, b.0));
    // The graph may come from a cloned repository, so one answer has a limit.
    let size = |(_, lesson): &(&str, &Lesson)| text::len(&clamp_text(&lesson.rule, MAX_RULE_LENGTH));
    let (shown, omitted) = cap_rule_payload(lessons, size, MAX_RECALL_PAYLOAD_CHARS);
    Json::object([
        ("topic", Some(Json::from(id))),
        ("summary", Some(clamped(summary))),
        ("lessons", Some(Json::Arr(shown.into_iter().map(|(id, lesson)| entry(id, lesson)).collect()))),
        ("omitted", (omitted > 0).then(|| Json::from(omitted))),
    ])
}

fn entry(id: &str, lesson: &Lesson) -> Json {
    Json::object([
        ("id", Some(Json::from(id))),
        ("rule", Some(clamped(&lesson.rule))),
        ("status", Some(Json::from(lesson.status.name()))),
        ("topics", Some(Json::strings(&lesson.topics))),
        ("triggers", Some(Json::strings(&lesson.triggers))),
        ("evidence", Some(Json::strings(&lesson.evidence))),
        ("supersededBy", lesson.superseded_by.as_deref().map(Json::from)),
    ])
}
