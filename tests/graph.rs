//! The graph schema, its text form and path rules against answers of AgentsMesh.
mod common;

use oncebit::js::{Json, to_json};
use oncebit::lessons::graph::{graph_to_json, parse_graph, serialize_graph, stable_json};
use oncebit::sys::path;

fn golden() -> Json {
    common::golden("graph")
}

/// `[path, value]` sets a field, `[path]` removes it; missing parents become objects.
fn apply(value: &mut Json, path: &[&str], new: Option<&Json>) {
    if value.as_obj().is_none() {
        // A list keeps its items, but a text key on it is lost in JSON, as in the exporter.
        if value.as_arr().is_some() {
            return;
        }
        *value = Json::Obj(Default::default());
    }
    let Json::Obj(map) = value else { unreachable!() };
    match (path, new) {
        ([last], Some(new)) => drop(map.insert(*last, new.clone())),
        ([last], None) => drop(map.remove(last)),
        ([first, rest @ ..], new) => {
            if !map.contains_key(first) {
                map.insert(*first, Json::Null);
            }
            apply(map.get_mut(first).unwrap(), rest, new);
        }
        ([], _) => unreachable!(),
    }
}

fn check(value: &Json, want: &Json) {
    let field = |name: &str| want.get(name).and_then(Json::as_str);
    match (parse_graph(value), want.get("issues")) {
        (Err(got), Some(want)) => {
            let want: Vec<&str> = want.as_arr().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            assert_eq!(got.to_string(), want.join("; "), "{}", to_json(value));
        }
        (Ok(graph), None) => {
            assert_eq!(Some(to_json(&graph_to_json(&graph)).as_str()), field("read"));
            assert_eq!(Some(serialize_graph(&graph).as_str()), field("text"));
            assert_eq!(Some(stable_json(&graph_to_json(&graph)).as_str()), field("stable"));
        }
        (got, want) => panic!("{}\n got {got:?}\n want {want:?}", to_json(value)),
    }
}

#[test]
fn schema_accepts_and_refuses_the_same_graphs() {
    let golden = golden();
    for case in golden.get("values").unwrap().as_arr().unwrap() {
        check(case.get("value").unwrap(), case);
    }
    let cases = golden.get("schema").unwrap().as_arr().unwrap();
    assert!(cases.len() > 400);
    for case in cases {
        let mut value = golden.get("base").unwrap().clone();
        for edit in case.get("edits").unwrap().as_arr().unwrap() {
            let edit = edit.as_arr().unwrap();
            let path: Vec<&str> = edit[0].as_str().unwrap().split('.').collect();
            apply(&mut value, &path, edit.get(1));
        }
        check(&value, case);
    }
}

#[test]
fn paths_follow_node_rules() {
    let golden = golden();
    let paths = golden.get("paths").unwrap();
    let mut checked = 0;
    for (name, cases) in paths.as_obj().unwrap().iter() {
        for case in cases.as_arr().unwrap() {
            let words: Vec<&str> = case.as_arr().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let got = match name {
                "normalize" => path::normalize(words[0]),
                "dirname" => path::dirname(words[0]),
                "basename" => path::basename(words[0]).to_string(),
                "join" => path::join(words[0], words[1]),
                "resolve" => path::resolve(words[0], words[1]),
                "relative" => path::relative(words[0], words[1]),
                other => panic!("{other}"),
            };
            assert_eq!(got, words[words.len() - 1], "{name} {words:?}");
            checked += 1;
        }
    }
    assert!(checked > 1000);
}

/// Programs on Windows also hand over `C:\a`, and `\\?\C:\a` for a real path. `scripts/check-cfg.sh` runs this on every system.
#[test]
fn windows_paths_are_read_in_every_form() {
    if !cfg!(windows) {
        return;
    }
    for (base, more, want) in [
        ("C:/w", r"src\a.ts", "C:/w/src/a.ts"),
        (r"C:\w", "src/a.ts", "C:/w/src/a.ts"),
        (r"\\?\C:\w", "src/a.ts", "C:/w/src/a.ts"),
        (r"\\server\share\w", "a.ts", "//server/share/w/a.ts"),
        (r"C:\", "a.ts", "C:/a.ts"),
        ("/", "server/share/a.ts", "/server/share/a.ts"),
        (r"\", "server/share/a.ts", "/server/share/a.ts"),
    ] {
        assert_eq!((path::join(base, more).as_str(), path::resolve(base, more).as_str()), (want, want), "{base} {more}");
        assert_eq!(path::relative(base, want), more.replace('\\', "/"), "{base} {want}");
    }
    for (path, want) in [(r"\x\a.ts", "C:/x/a.ts"), (r"D:\a.ts", "D:/a.ts"), (r"\\server\share\a.ts", "//server/share/a.ts")] {
        assert_eq!(path::resolve(r"C:\w", path), want, "{path}");
    }
    assert_eq!(path::relative(".", "src/links/a.ts"), "src/links/a.ts");
    assert_eq!(path::relative(r"C:\W", r"\\?\c:\w\Src"), "Src");
}
