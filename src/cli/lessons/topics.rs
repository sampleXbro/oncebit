//! `lessons topics`: every topic with its summary.
use super::{Call, setup_hint};
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, text};
use crate::lessons::error::Result;
use crate::lessons::graph::store::try_load_graph;

pub fn run(call: &Call) -> Result<Outcome> {
    let graph = try_load_graph(call.root)?.unwrap_or_default();
    let mut topics: Vec<(&str, &str)> = graph.topics.iter().map(|(id, topic)| (id, topic.summary.as_str())).collect();
    topics.sort_by(|a, b| text::cmp(a.0, b.0));

    let mut lines: Vec<Line> = topics.iter().map(|(id, summary)| Line::Info(format!("{id}  {summary}"))).collect();
    if lines.is_empty() {
        lines.push(Line::Info("(no topics)".into()));
    }
    let hint = setup_hint(call.root);
    lines.extend(hint.map(|hint| Line::Warn(hint.into())));

    let row = |(id, summary): &(&str, &str)| Json::object([("id", Some(Json::from(*id))), ("summary", Some(Json::from(*summary)))]);
    let data = [("topics", Some(Json::Arr(topics.iter().map(row).collect()))), ("setupHint", hint.map(Json::from))];
    Ok(Outcome::ok(Json::object(data), lines))
}
