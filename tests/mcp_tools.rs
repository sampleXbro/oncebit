//! The lessons tools of the MCP server in whole projects, against answers that `golden/export/mcp-tools.mts`
//! recorded from AgentsMesh.
mod common;
mod server;

use common::{Report, TempDir, golden, list, text};
use oncebit::js::{Json, parse_json, to_json};
use oncebit::sys::env::now_iso;
use server::Server;

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";

/// Long runs of one letter are written as `<x*900>`.
fn expand(short: &str) -> String {
    let mut parts = short.split("<x*");
    let start = parts.next().unwrap_or_default().to_string();
    parts.fold(start, |text, part| {
        let (count, rest) = part.split_once('>').unwrap();
        text + &"x".repeat(count.parse().unwrap()) + rest
    })
}

/// What the tool said; a failure starts with an exclamation mark.
fn said(answers: &[String]) -> String {
    let [answer] = answers else { panic!("{answers:?}") };
    let answer = parse_json(answer).unwrap();
    let result = answer.get("result").unwrap();
    let mark = if result.get("isError").is_some() { "! " } else { "" };
    format!("{mark}{}", text(result.get("content").and_then(|content| content.as_arr()?.first()?.get("text")).unwrap()))
}

/// The graph that the calls left: `SAME` when they did not change it, `null` when there is none.
fn graph_now(folder: &TempDir, before: Option<&Json>) -> Json {
    let Ok(graph) = std::fs::read_to_string(folder.join(&format!("project/{GRAPH}"))) else { return Json::Null };
    if before.is_some_and(|before| expand(text(before)) == graph) {
        return Json::from("SAME");
    }
    let today = format!(r#""createdAt":"{}""#, &now_iso()[..10]);
    Json::from(to_json(&parse_json(&graph).unwrap()).replace(&today, r#""createdAt":"TODAY""#))
}

/// Run every recorded row of calls in a project of its own.
fn check(section: &str) {
    let mut report = Report::default();
    for (number, project) in list(&golden("mcp-tools"), section).iter().enumerate() {
        let folder = TempDir::new();
        let files = project.get("files").unwrap();
        for (name, content) in files.as_obj().unwrap().iter() {
            folder.write(&format!("project/{name}"), &expand(text(content)));
        }
        let mut server = Server::start(&folder, "project");
        for call in list(project, "calls") {
            let [params, answer] = call.as_arr().unwrap() else { panic!("{call:?}") };
            let line = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}}"#, to_json(params));
            report.check((section, number, to_json(params)), said(&server.ask(&line)), expand(text(answer)));
        }
        assert_eq!(server.finish(), (vec![], Some(0)));
        let left = project.get("graph").unwrap();
        let left = left.as_str().map_or(Json::Null, |graph| Json::from(expand(graph)));
        report.check((section, number), graph_now(&folder, files.get(GRAPH)), left);
    }
}

#[test]
fn topics_and_lessons_are_shown_as_in_agentsmesh() {
    check("shows");
}

#[test]
fn recall_answers_as_in_agentsmesh() {
    check("recalls");
}

#[test]
fn a_graph_that_cannot_be_read_is_named_and_kept() {
    check("broken");
}

#[test]
fn lessons_are_saved_and_retired_as_in_agentsmesh() {
    check("writes");
}
