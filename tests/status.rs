//! Where the rules are, and whether they can be read.
mod common;
mod hosted;

use common::TempDir;
use hosted::{OWN, place, run};
use oncebit::js::{Json, parse_json};

fn status(dir: &TempDir, below: &str, args: &[&str]) -> (i32, Json) {
    let answer = run(dir, below, &[&["status", "--json"], args].concat(), "");
    (answer.exit, parse_json(&answer.out).unwrap())
}

#[test]
fn status_tells_where_the_rules_are_and_whether_they_can_be_read() {
    let dir = place();
    dir.write("empty/.git/HEAD", "");
    dir.write("broken/.oncebit/lessons.json", "{");
    dir.write("newer/.oncebit/lessons.json", r#"{"version":3}"#);
    let version = env!("CARGO_PKG_VERSION");
    let want = |state: &str, root: Option<&str>, folder: &str, lessons: u32, code: Option<&str>| {
        let root = root.map(|root| dir.join(root));
        let graph = root.as_ref().map_or("null".into(), |root| format!("\"{root}/{folder}/lessons.json\""));
        let root = root.map_or("null".into(), |root| format!("\"{root}\""));
        let code = code.map_or(String::new(), |code| format!(r#","problem":"{code}""#));
        parse_json(&format!(r#"{{"version":"{version}","state":"{state}","root":{root},"graph":{graph},"lessons":{lessons},"isSetUp":false{code}}}"#)).unwrap()
    };
    for (below, args, exit, data) in [
        ("one", &[][..], 0, want("ready", Some("one"), ".oncebit", 1, None)),
        ("one/src", &[], 0, want("ready", Some("one"), ".oncebit", 1, None)),
        ("plain", &["--root", "../one", "--folder", OWN], 0, want("ready", Some("one"), OWN, 1, None)),
        ("empty", &[], 0, want("none", Some("empty"), ".oncebit", 0, None)),
        ("plain", &[], 0, want("none", None, ".oncebit", 0, None)),
        ("broken", &[], 1, want("unreadable", Some("broken"), ".oncebit", 0, Some("CORRUPT_GRAPH"))),
        ("newer", &[], 1, want("unreadable", Some("newer"), ".oncebit", 0, Some("NEWER_GRAPH_VERSION"))),
    ] {
        let (code, answer) = status(&dir, below, args);
        assert_eq!((code, answer.get("data")), (exit, Some(&data)), "{below} {args:?}");
    }
}
