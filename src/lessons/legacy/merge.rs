//! Adds an old store to a graph that has lessons already. Each rule is captured the usual way, so equal
//! rules, triggers and topics meet and nothing in the graph is lost.
use super::Imported;
use super::read::LegacyTopic;
use crate::lessons::capture::add::{AddInput, AddOptions, add_into};
use crate::lessons::error::Result;
use crate::lessons::graph::Graph;
use std::collections::{HashMap, HashSet};

/// Counts what is new, and every topic with a rule.
pub fn merge_into(graph: &mut Graph, store: &[LegacyTopic], created_at: &str) -> Result<Imported> {
    // A topic may stand in the index twice; its last summary counts.
    let summaries: HashMap<&str, &str> = store.iter().map(|topic| (topic.id.as_str(), topic.summary.as_str())).collect();
    let (mut lessons, mut topics, mut triggers) = (0, HashSet::new(), HashSet::new());
    for topic in store {
        let options = AddOptions {
            allow_new_topic: true,
            topic_summary: summaries.get(topic.id.as_str()).copied(),
            allow_no_trigger: true,
            ..AddOptions::default()
        };
        for rule in &topic.rules {
            let added = add_into(graph, &AddInput {
                rule: rule.text.clone(),
                topic: topic.id.clone(),
                triggers: topic.triggers.clone(),
                evidence: rule.evidence.clone(),
                created_at: Some(created_at.to_string()),
                ..AddInput::default()
            }, &options)?;
            lessons += usize::from(added.is_new_lesson);
            topics.insert(topic.id.as_str());
            triggers.extend(added.new_trigger_ids);
        }
    }
    Ok(Imported { topics: topics.len(), lessons, triggers: triggers.len() })
}
