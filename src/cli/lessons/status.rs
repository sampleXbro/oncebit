//! `oncebit status`: where the rules are and whether they can be read. It starts no other program, so a host can ask often.
use super::{Call, counted};
use crate::cli::outcome::{Line, Outcome};
use crate::host::ME;
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::graph::paths::{find_lessons_project_root, graph_file_path, lessons_activated, lessons_setup_hint};
use crate::lessons::graph::{problem::problem_from_load, store::{GraphLoad, load_resilient}};

pub fn run(call: &Call) -> Result<Outcome> {
    // No root at all is not the folder that `call.root` falls back to: nothing can be saved there.
    let Some(root) = find_lessons_project_root(call.cwd) else {
        let line = format!("This folder is in no project. `{ME} init` makes one of it.");
        return Ok(Outcome::ok(data("none", None, 0, None), vec![Line::Info(line)]));
    };
    let path = graph_file_path(&root);
    let load = load_resilient(&root);
    if let Some(problem) = problem_from_load(&root, &load) {
        let data = data("unreadable", Some(&root), 0, Some(problem.kind.code()));
        return Ok(Outcome::failed(1, problem.message, data));
    }
    let GraphLoad::Ok(graph) = load else {
        let line = format!("There are no rules yet. The first one goes to {path}");
        return Ok(Outcome::ok(data("none", Some(&root), 0, None), vec![Line::Info(line)]));
    };
    let active = graph.lessons.values().filter(|lesson| lesson.is_active()).count();
    let mut lines = vec![Line::Success(format!("{} in {path}", counted(active, "rule")))];
    if !lessons_activated(&root) {
        lines.push(Line::Info(lessons_setup_hint()));
    }
    Ok(Outcome::ok(data("ready", Some(&root), active, None), lines))
}

fn data(state: &str, root: Option<&str>, lessons: usize, problem: Option<&str>) -> Json {
    let text = |value: Option<String>| Some(value.map_or(Json::Null, Json::Str));
    Json::object([
        ("version", Some(Json::from(env!("CARGO_PKG_VERSION")))),
        ("state", Some(Json::from(state))),
        ("root", text(root.map(str::to_string))),
        ("graph", text(root.map(graph_file_path))),
        ("lessons", Some(Json::Num(lessons as f64))),
        ("isSetUp", Some(Json::Bool(root.is_some_and(lessons_activated)))),
        ("problem", problem.map(Json::from)),
    ])
}
