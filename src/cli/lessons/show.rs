//! `lessons show`: a topic with its rules, or one lesson with its triggers.
use super::Call;
use crate::cli::outcome::{Line, Outcome};
use crate::cli::usage;
use crate::js::{Json, text};
use crate::lessons::error::Result;
use crate::lessons::graph::{Graph, Lesson, store::try_load_graph};

fn data(subject: &str, markdown: &str) -> Json {
    Json::object([("subject", Some(Json::from(subject))), ("markdown", Some(Json::from(markdown)))])
}

pub fn run(call: &Call) -> Result<Outcome> {
    let Some(id) = call.arg(0).filter(|id| !id.is_empty()) else {
        let usage = usage::find("show").map(|show| show.usage_line()).unwrap_or_default();
        return Ok(Outcome::failed(2, usage, data("", "")));
    };
    let graph = try_load_graph(call.root)?.unwrap_or_default();
    let markdown = topic_markdown(&graph, id).or_else(|| Some(lesson_markdown(&graph, id, graph.lessons.get(id)?)));
    Ok(match markdown {
        Some(markdown) => Outcome::ok(data(id, &markdown), vec![Line::Raw(markdown)]),
        None => Outcome::failed(
            1,
            format!(
                "Unknown topic or lesson id: {id}. Run `oncebit lessons topics` to list topics, \
                 or `oncebit lessons journal` to list lesson ids."
            ),
            data("", ""),
        ),
    })
}

fn topic_markdown(graph: &Graph, topic: &str) -> Option<String> {
    let summary = &graph.topics.get(topic)?.summary;
    let in_topic = |lesson: &Lesson| lesson.is_active() && lesson.topics.iter().any(|id| id == topic);
    let mut lessons: Vec<(&str, &Lesson)> = graph.lessons.iter().filter(|(_, lesson)| in_topic(lesson)).collect();
    lessons.sort_by(|a, b| text::cmp(a.0, b.0));
    let rules: String = lessons.iter().map(|(id, lesson)| format!("- **{id}** — {}\n", lesson.rule)).collect();
    Some(format!("# {topic}\n\n{summary}\n\n## Lessons\n\n{rules}"))
}

fn lesson_markdown(graph: &Graph, id: &str, lesson: &Lesson) -> String {
    let named = |items: &[String]| if items.is_empty() { "(none)".to_string() } else { items.join(", ") };
    let trigger = |id: &String| match graph.triggers.get(id) {
        Some(trigger) => format!("- {id} [{}] {}\n", trigger.kind.name(), trigger.pattern),
        None => format!("- {id} [missing trigger node]\n"),
    };
    let triggers: String = lesson.triggers.iter().map(trigger).collect();
    let rationale = lesson.rationale.as_ref().map_or_else(String::new, |why| format!("**rationale:** {why}\n\n"));
    let by = lesson.superseded_by.as_ref().map_or_else(String::new, |by| format!("\n**superseded by:** {by}\n"));
    format!(
        "# {id}\n\n**status:** {}    **created:** {}\n\n{}\n\n{rationale}**topics:** {}\n\n**triggers:**\n{}\n**evidence:** {}\n{by}",
        lesson.status.name(),
        lesson.created_at,
        lesson.rule,
        named(&lesson.topics),
        if triggers.is_empty() { "- (none)\n" } else { &triggers },
        named(&lesson.evidence),
    )
}
