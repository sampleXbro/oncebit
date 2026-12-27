//! The findings of the validator against answers of AgentsMesh.
mod common;

use common::{Report, golden, removed, text};
use oncebit::js::{Json, to_json};
use oncebit::lessons::finding::Finding;
use oncebit::lessons::git::{history::PathHistory, project_files::ProjectFiles};
use oncebit::lessons::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind};
use oncebit::lessons::validate::liveness::{file_glob_liveness, file_glob_match_count};
use oncebit::lessons::validate::validate_graph;
use std::collections::HashSet;

fn texts<C: FromIterator<String>>(value: &Json) -> C {
    value.as_arr().unwrap().iter().map(|item| text(item).to_string()).collect()
}

/// A graph as it is, also one that breaks the schema.
fn graph(value: &Json) -> Graph {
    let records = |name| value.get(name).unwrap().as_obj().unwrap().iter();
    let part = |record: &Json, name| text(record.get(name).unwrap()).to_string();
    let lesson = |l: &Json| Lesson {
        rule: part(l, "rule"),
        rationale: None,
        topics: texts(l.get("topics").unwrap()),
        triggers: texts(l.get("triggers").unwrap()),
        evidence: texts(l.get("evidence").unwrap()),
        status: Status::ALL.into_iter().find(|s| s.name() == part(l, "status")).unwrap(),
        superseded_by: l.get("supersededBy").map(|id| text(id).to_string()),
        created_at: part(l, "createdAt"),
        always: l.get("scope").is_some(),
    };
    let kind = |t: &Json| TriggerKind::ALL.into_iter().find(|k| k.name() == part(t, "kind")).unwrap();
    Graph {
        version: value.get("version").unwrap().as_num().unwrap() as u32,
        lessons: records("lessons").map(|(id, l)| (id, lesson(l))).collect(),
        topics: records("topics").map(|(id, t)| (id, Topic { summary: part(t, "summary") })).collect(),
        triggers: records("triggers").map(|(id, t)| (id, Trigger { kind: kind(t), pattern: part(t, "pattern") })).collect(),
    }
}

fn files(value: &Json) -> Option<ProjectFiles> {
    let set = |value: &Json, name| texts::<HashSet<String>>(value.get(name).unwrap());
    let all = |value: &Json, name| texts::<Vec<String>>(value.get(name).unwrap());
    let history = value.get("history")?;
    let history = history.as_obj().map(|_| PathHistory {
        tracked: set(history, "tracked"),
        removed: removed(all(history, "deleted"), all(history, "renamedAway")),
    });
    Some(ProjectFiles::new(set(value, "paths"), history))
}

fn sorted(ids: &HashSet<&str>) -> Json {
    let mut ids: Vec<&str> = ids.iter().copied().collect();
    ids.sort_unstable();
    Json::strings(ids)
}

#[test]
fn findings_are_the_ones_of_the_host() {
    let golden = golden("validate");
    let mut report = Report::default();
    for case in golden.as_arr().unwrap() {
        let want = |name: &str| case.get(name).unwrap().clone();
        let graph = graph(&want("graph"));
        let files = files(&want("files"));
        let got = validate_graph(&graph, files.as_ref());
        let findings = Json::Arr(got.findings.iter().map(Finding::to_json).collect());
        report.check(to_json(case), to_json(&findings), to_json(&want("findings")));
        report.check(to_json(case), Json::Bool(got.ok), want("ok"));
        let Some(files) = files else { continue };
        let only: Vec<String> = texts(&want("only"));
        let liveness = file_glob_liveness(&graph, &files, Some(&only));
        report.check(to_json(case), [sorted(&liveness.dead), sorted(&liveness.pending)], [want("dead"), want("pending")]);
        for count in want("counts").as_arr().unwrap() {
            let [glob, count] = count.as_arr().unwrap() else { panic!("{count:?}") };
            report.check(glob, Json::from(file_glob_match_count(text(glob), &files)), count.clone());
        }
    }
}
