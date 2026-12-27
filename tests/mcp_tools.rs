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
        folder.write("project/agentsmesh.yaml", "version: 1\n");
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

/// The names, in the order of the list, and whether a client may call the tool without a question.
#[test]
fn each_field_is_listed_once() {
    let folder = TempDir::new();
    let answer = parse_json(&Server::start(&folder, ".").ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)[0]).unwrap();
    let tools = answer.get("result").and_then(|result| result.get("tools")).and_then(Json::as_arr).unwrap();
    let fields = |tool: &Json| tool.get("inputSchema").unwrap().get("properties").unwrap().as_obj().unwrap().keys().collect::<Vec<_>>().join(" ");
    let hint = |tool: &Json, name: &str| tool.get("annotations").unwrap().get(name).and_then(Json::as_bool);
    let listed: Vec<_> = tools.iter().map(|tool| (text(tool.get("name").unwrap()), fields(tool), hint(tool, "readOnlyHint").unwrap())).collect();
    let want = [
        ("lessons_query", "file command keyword always limit max_tokens no_dedup session verbose", true),
        ("lessons_add", "rule topic topic_summary file command keyword always why evidence", false),
        ("lessons_topics", "", true),
        ("lessons_show", "topic", true),
        ("lessons_deprecate", "id superseded_by", false),
    ];
    assert_eq!(listed, want.map(|(name, fields, reads)| (name, fields.to_string(), reads)));
    for tool in tools {
        assert!(hint(tool, "readOnlyHint") == Some(true) || hint(tool, "destructiveHint") == Some(false), "{tool:?}");
        assert!(!tool.get("annotations").unwrap().get("title").and_then(Json::as_str).unwrap().is_empty());
    }
}

/// A client may keep the names of an older version in its settings or its prompts.
#[test]
fn old_fields_mean_the_same() {
    let calls = [
        ("lessons_add", r#"{"rule":"A.","topic":"t","new_topic":true,"topic_summary":"T.","trigger_files":["src/a.ts"],"trigger_cmd":"npm test","trigger_kw":["zone"],"rationale":"Y."}"#,
            r#"{"rule":"A.","topic":"t","topic_summary":"T.","file":["src/a.ts"],"command":"npm test","keyword":["zone"],"why":"Y."}"#),
        ("lessons_add", r#"{"rule":"B.","topic":"t","scope":"always"}"#, r#"{"rule":"B.","topic":"t","always":true}"#),
        ("lessons_add", r#"{"rule":"C.","topic":"t","trigger_file":"b.ts","trigger_commands":["make x"],"trigger_keywords":"y"}"#,
            r#"{"rule":"C.","topic":"t","file":"b.ts","command":["make x"],"keyword":"y"}"#),
        ("lessons_add", r#"{"rule":"D.","topic":"u","topic_summary":"U.","file":"c.ts","new_topic":false}"#, r#"{"rule":"D.","topic":"u","file":"c.ts"}"#),
        ("lessons_query", r#"{"cmd":"npm test","no-dedup":true,"max-tokens":50}"#, r#"{"command":"npm test","no_dedup":true,"max_tokens":50}"#),
        // The old answer to two names for one thing: the first one counts.
        ("lessons_query", r#"{"command":"npm test","cmd":"other","no_dedup":true}"#, r#"{"command":"npm test","no_dedup":true}"#),
        ("lessons_add", r#"{"rule":"E.","topic":"t","scope":"never"}"#, r#"{"rule":"E.","topic":"t","scope":"other"}"#),
    ];
    let (old, new) = (TempDir::of_agentsmesh(), TempDir::of_agentsmesh());
    let mut servers = [Server::start(&old, "."), Server::start(&new, ".")];
    for (tool, before, now) in calls {
        let line = |args: &str| format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{tool}","arguments":{args}}}}}"#);
        let [was, is] = [said(&servers[0].ask(&line(before))), said(&servers[1].ask(&line(now)))];
        assert_eq!(was, is, "{before}");
        assert_eq!(is.starts_with('!'), now.contains("D.") || now.contains("E."), "{is}");
    }
    assert_eq!(old.read(GRAPH), new.read(GRAPH));
}
