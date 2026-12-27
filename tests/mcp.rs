//! The MCP server against what the one of AgentsMesh answered, recorded by `golden/export/mcp.mts`.
mod common;
mod server;

use common::{Report, TempDir, golden, list, text};
use oncebit::js::{Json, parse_json, to_json};
use oncebit::mcp::calls::{Calls, work};
use oncebit::mcp::errors::{McpError, redact_absolute_paths};
use oncebit::mcp::suggest::nearest_key;
use server::Server;
use std::cell::RefCell;

const HELLO: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"a","version":"1"}}}"#;
const PING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
const PONG: &str = r#"{"result":{},"jsonrpc":"2.0","id":1}"#;

#[test]
fn every_line_gets_the_answers_of_agentsmesh() {
    let golden = golden("mcp");
    let tools = to_json(&parse_json(include_str!("../src/mcp/tools.json")).unwrap());
    let inactive = to_json(golden.get("inactive").unwrap());
    let folder = TempDir::new();
    let mut server = Server::start(&folder, ".");
    let mut report = Report::default();
    let lines = list(&golden, "lines").iter().map(|case| (case, false));
    // The answers to lines that arrive together may come in any order.
    let pieces = list(&golden, "pieces").iter().map(|case| (case, true));
    for (case, any_order) in lines.chain(pieces) {
        let [line, answers] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let mut want: Vec<String> = answers.as_arr().unwrap().iter().map(|answer| {
            let answer = text(answer).replace("\"tools\":TOOLS", &format!("\"tools\":{tools}"));
            answer.replace("INACTIVE", &inactive).replace("VERSION\"", &format!("{}\"", env!("CARGO_PKG_VERSION")))
        }).collect();
        let mut got = server.ask(text(line));
        if any_order {
            want.sort();
            got.sort();
        }
        report.check(text(line), got, want);
    }
    assert_eq!(server.finish(), (vec![], Some(0)));
}

#[test]
fn error_texts_do_not_tell_where_things_lie() {
    let mut report = Report::default();
    for case in list(&golden("mcp"), "paths") {
        let [message, redacted, refused] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let message = text(message);
        report.check(message, redact_absolute_paths(message).as_str(), text(redacted));
        let error = McpError::new("NOT_FOUND", message, Some(Json::Null)).to_json();
        let told = |key: &str| error.get(key).and_then(Json::as_str).unwrap_or_default();
        let want = if refused.as_bool().unwrap() {
            ("IO_ERROR", redact_absolute_paths(&format!("McpError refuses absolute fs path in message: {message}")))
        } else {
            ("NOT_FOUND", message.to_string())
        };
        report.check(message, (told("code"), told("message").to_string()), want);
    }
}

#[test]
fn an_unknown_name_gets_the_closest_known_one() {
    let mut report = Report::default();
    for case in list(&golden("mcp"), "names") {
        let [bad, known, closest] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let known: Vec<&str> = known.as_arr().unwrap().iter().map(text).collect();
        report.check((text(bad), &known), nearest_key(text(bad), &known), closest.as_str());
    }
}

#[test]
fn a_project_with_lessons_gets_their_rules_at_the_start() {
    let folder = TempDir::new();
    folder.write("a/.agentsmesh/lessons/config.json", "{}");
    let answer = parse_json(&Server::start(&folder, "a/b").ask(HELLO)[0]).unwrap();
    let told = answer.get("result").and_then(|result| result.get("instructions"));
    assert_eq!(told, golden("mcp").get("active"));
}

#[test]
fn a_line_counts_only_when_it_is_complete() {
    let folder = TempDir::new();
    let mut server = Server::start(&folder, ".");
    server.send(&format!("{PING}\n{}", &PING[..20])).unwrap();
    server.send(&format!("{}\n{PING}", &PING[20..])).unwrap();
    assert_eq!(server.finish(), (vec![PONG.to_string(); 2], Some(0)));
}

#[test]
fn a_line_without_end_ends_the_server() {
    let folder = TempDir::new();
    let mut server = Server::start(&folder, ".");
    assert_eq!(server.ask(PING), [PONG]);
    // It may stop reading before everything is written.
    let _ = server.send(&" ".repeat(11 << 20)).and_then(|()| server.send(&format!("\n{PING}\n")));
    assert_eq!(server.finish(), (vec![], Some(0)));
}

/// AgentsMesh offers resources of its projects as well; this server has the lessons tools only.
#[test]
fn there_are_no_resources() {
    let folder = TempDir::new();
    let mut server = Server::start(&folder, ".");
    let hello = server.ask(HELLO).concat();
    assert!(hello.contains(r#""capabilities":{"tools":{}},"#), "{hello}");
    for method in ["resources/list", "resources/read", "resources/templates/list"] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{{"uri":"x"}}}}"#);
        assert_eq!(server.ask(&line), [r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}"#]);
    }
}

/// Pieces this small arrive whole, so a call never starts before the server has seen its cancel.
#[test]
fn a_cancel_that_comes_with_its_call_is_in_time() {
    let folder = TempDir::new();
    let mut server = Server::start(&folder, ".");
    for id in 1..=100 {
        let call = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"x"}}}}"#);
        let cancel = format!(r#"{{"jsonrpc":"2.0","method":"notifications/cancelled","params":{{"requestId":{id}}}}}"#);
        server.send(&format!("{call}\n{cancel}\n")).unwrap();
    }
    assert_eq!(server.finish(), (vec![], Some(0)));
}

#[test]
fn calls_run_in_order_and_a_cancelled_one_gets_no_answer() {
    let (mut calls, waiting) = Calls::new();
    let ids = [Json::Num(1.0), Json::from("1"), Json::Num(0.0), Json::Num(2.0), Json::from("boom"), Json::Num(3.0)];
    for id in &ids {
        calls.add(id.clone(), id.clone());
    }
    for id in [Json::Num(2.0), Json::Num(0.0), Json::Num(9.0), Json::from("1")] {
        calls.cancel(id);
    }
    assert!(calls.start(|_| unreachable!()));
    drop(calls);
    let (ran, sent) = (RefCell::new(vec![]), RefCell::new(vec![]));
    let run = |params: &Json| {
        ran.borrow_mut().push(params.clone());
        assert_ne!(*params, Json::from("boom"), "a panic of this test");
        Json::Bool(true)
    };
    let send = |answer: &Json| { sent.borrow_mut().push(to_json(answer)); true };
    assert!(work(waiting, run, send));
    assert_eq!(ran.into_inner(), ids);
    let ok = |id: &str| format!(r#"{{"result":true,"jsonrpc":"2.0","id":{id}}}"#);
    let failed = r#"{"result":{"content":[{"type":"text","text":"{\"code\":\"IO_ERROR\",\"message\":\"unknown error\"}"}],"isError":true},"jsonrpc":"2.0","id":"boom"}"#;
    assert_eq!(sent.into_inner(), [ok("1"), ok("0"), failed.to_string(), ok("3")]);
}

#[test]
fn a_new_call_with_a_used_id_takes_the_cancel() {
    let (mut calls, waiting) = Calls::new();
    calls.add(Json::Num(1.0), Json::from("first"));
    calls.add(Json::Num(1.0), Json::from("second"));
    calls.cancel(Json::Num(1.0));
    calls.add(Json::Num(2.0), Json::from("third"));
    assert!(calls.start(|_| unreachable!()));
    calls.add(Json::Num(3.0), Json::from("fourth"));
    calls.cancel_all();
    assert!(calls.start(|_| unreachable!()));
    drop(calls);
    let sent = RefCell::new(vec![]);
    let send = |answer: &Json| { sent.borrow_mut().push(answer.get("result").cloned()); true };
    assert!(work(waiting, Json::clone, send));
    assert_eq!(sent.into_inner(), [Some(Json::from("first"))]);
}

#[test]
fn nothing_more_is_done_for_a_client_that_is_gone() {
    let (mut calls, waiting) = Calls::new();
    for id in ["one", "two"] {
        calls.answer(Json::from(id), Json::from(id));
    }
    let sent = RefCell::new(0);
    let nobody = |_: &Json| { *sent.borrow_mut() += 1; false };
    assert!(!calls.start(nobody));
    for id in ["three", "four"] {
        calls.add(Json::from(id), Json::from(id));
    }
    assert!(calls.start(nobody));
    drop(calls);
    let ran = RefCell::new(0);
    assert!(!work(waiting, |params| { *ran.borrow_mut() += 1; params.clone() }, nobody));
    assert_eq!((ran.into_inner(), sent.into_inner()), (1, 2));
}

#[test]
fn the_server_ends_when_nobody_reads_its_answers() {
    for line in [PING, r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"x"}}"#] {
        assert_eq!(Server::start(&TempDir::new(), ".").leave(line), Some(0), "{line}");
    }
}
