//! Recall for a whole task: the always-on lessons, and those that fit the words of the task. Only a prompt
//! has these words; a later tool call does not show what the user wants.
use crate::host::NAME;
use super::emit::{HOOK_INJECT_LIMIT, Injection, Recalled, Rule, hidden_by_caps, inject, recall_text};
use super::notices::{host_notice, unreadable_notice};
use super::project::Project;
use crate::lessons::graph::store::GraphLoad;
use crate::lessons::recall::always::{AlwaysOptions, select_always};
use crate::lessons::types::Query;

pub fn task_recall(project: &Project, task: Option<&str>) -> Option<Injection> {
    let mut recalled = Recalled::default();
    if let GraphLoad::Ok(graph) = project.graph() {
        let options = AlwaysOptions { session: project.session(), ..AlwaysOptions::default() };
        let always = select_always(&project.root, graph, &options);
        recalled.always_hidden = always.total.saturating_sub(always.suppressed + always.lessons.len());
        recalled.always = always.lessons.into_iter().map(Rule::from).collect();
    }
    if let Some(task) = task {
        let query = Query { keyword: Some(task.to_string()), ..Query::default() };
        let found = project.recall(&query, HOOK_INJECT_LIMIT);
        recalled.hidden = hidden_by_caps(&found);
        recalled.triggered = found.lessons.into_iter().map(Rule::from).collect();
    }
    let mut parts: Vec<String> = unreadable_notice(project).into_iter().chain(host_notice(project)).collect();
    if !recalled.is_empty() {
        parts.push(recall_text(&format!("Recalled {NAME} lessons for this task"), &recalled));
    }
    inject("UserPromptSubmit", &parts)
}
