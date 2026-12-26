//! The graph as JSON text. Sorted keys keep diffs small and equal to AgentsMesh output.
use super::model::{Graph, Lesson};
use crate::js::{Json, Map, text, to_json, to_json_pretty};

/// The file text: sorted keys, two spaces, one newline at the end.
pub fn serialize_graph(graph: &Graph) -> String {
    format!("{}\n", to_json_pretty(&sorted(&graph_to_json(graph))))
}

/// Equal content gives equal text, whatever the key order.
pub fn stable_json(value: &Json) -> String {
    to_json(&sorted(value))
}

fn sorted(value: &Json) -> Json {
    match value {
        Json::Arr(items) => Json::Arr(items.iter().map(sorted).collect()),
        Json::Obj(map) => {
            let mut entries: Vec<(&str, &Json)> = map.iter().collect();
            entries.sort_by(|a, b| text::cmp(a.0, b.0));
            Json::Obj(entries.into_iter().map(|(key, item)| (key, sorted(item))).collect())
        }
        other => other.clone(),
    }
}

/// Fields in schema order, as AgentsMesh prints them.
pub fn lesson_to_json(lesson: &Lesson) -> Json {
    Json::object([
        ("rule", Some(Json::from(lesson.rule.as_str()))),
        ("rationale", lesson.rationale.as_deref().map(Json::from)),
        ("topics", Some(Json::strings(&lesson.topics))),
        ("triggers", Some(Json::strings(&lesson.triggers))),
        ("evidence", Some(Json::strings(&lesson.evidence))),
        ("status", Some(Json::from(lesson.status.name()))),
        ("supersededBy", lesson.superseded_by.as_deref().map(Json::from)),
        ("createdAt", Some(Json::from(lesson.created_at.as_str()))),
        ("scope", lesson.always.then(|| Json::from("always"))),
    ])
}

pub fn graph_to_json(graph: &Graph) -> Json {
    let field = |name: &'static str, value: &str| (name, Some(Json::from(value)));
    let lessons: Map<Json> = graph.lessons.iter().map(|(id, lesson)| (id, lesson_to_json(lesson))).collect();
    let topics: Map<Json> = graph.topics.iter().map(|(id, t)| (id, Json::object([field("summary", &t.summary)]))).collect();
    let trigger = |t: &super::model::Trigger| Json::object([field("kind", t.kind.name()), field("pattern", &t.pattern)]);
    let triggers: Map<Json> = graph.triggers.iter().map(|(id, t)| (id, trigger(t))).collect();
    Json::object([
        ("version", Some(Json::Num(f64::from(graph.version)))),
        ("lessons", Some(Json::Obj(lessons))),
        ("topics", Some(Json::Obj(topics))),
        ("triggers", Some(Json::Obj(triggers))),
    ])
}
