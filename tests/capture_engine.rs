//! What captures, pruning, untriggering and retiring do to a graph, against answers of AgentsMesh.
mod common;

use common::{Report, TempDir, field, golden, list, text};
use oncebit::js::{Json, sha1::sha1_hex, to_json};
use oncebit::lessons::capture::add::{AddInput, AddOptions, AddResult, AddTriggers, add_into};
use oncebit::lessons::capture::prune::{
    LessonTrim, PruneOptions, PrunePlan, apply_prune_to_graph, is_empty_prune_plan, plan_prune,
};
use oncebit::lessons::curate::{lineage::settle_lineage, untrigger::untrigger_lesson};
use oncebit::lessons::error::Result;
use oncebit::lessons::git::{history::PathHistory, project_files::ProjectFiles};
use oncebit::lessons::graph::{Graph, parse_graph, serialize_graph};
use oncebit::sys::env::now_iso;

fn texts<C: FromIterator<String>>(value: Option<&Json>) -> C {
    value.and_then(Json::as_arr).unwrap_or_default().iter().map(|item| text(item).to_string()).collect()
}

fn is_on(options: &Json, name: &str) -> bool {
    options.get(name).and_then(Json::as_bool) == Some(true)
}

fn number(value: Option<&Json>) -> Option<usize> {
    value.and_then(Json::as_num).map(|n| n as usize)
}

/// What the golden file refers to: the project folder `<T>` and lists of files by their number.
struct World {
    project: TempDir,
    disks: Vec<ProjectFiles>,
}

impl World {
    fn new(golden: &Json) -> Self {
        let project = TempDir::new();
        std::fs::create_dir_all(project.join("src/cli")).unwrap();
        let disk = |disk: &Json| {
            let history = disk.get("history").filter(|history| !history.is_null());
            let history = history.map(|sets| PathHistory {
                tracked: texts(sets.get("tracked")),
                deleted: texts(sets.get("deleted")),
                renamed_away: texts(sets.get("renamedAway")),
            });
            ProjectFiles::new(texts(disk.get("paths")), history)
        };
        Self { project, disks: list(golden, "disks").iter().map(disk).collect() }
    }

    fn files(&self, options: &Json) -> Option<&ProjectFiles> {
        number(options.get("files")).map(|at| &self.disks[at])
    }

    fn perform(&self, graph: &mut Graph, step: &Json) -> Result<Json> {
        let ids: Vec<Option<&str>> =
            ["untrigger", "settle"].iter().find_map(|name| step.get(name)?.as_arr()).unwrap_or_default().iter().map(Json::as_str).collect();
        if let Some(input) = step.get("add") {
            return self.add(graph, input, step.get("options").unwrap());
        }
        if let Some(options) = step.get("prune") {
            let trim_over_cap = options.get("trimOverCap").is_none();
            let options = PruneOptions { cap: number(options.get("cap")), files: self.files(options), trim_over_cap };
            let plan = plan_prune(graph, &options);
            apply_prune_to_graph(graph, &plan);
            return Ok(plan_to_json(&plan));
        }
        if step.get("settle").is_some() {
            settle_lineage(graph, ids[0].unwrap(), ids[1]);
            return Ok(Json::Null);
        }
        let done = untrigger_lesson(graph, ids[0].unwrap(), ids[1].unwrap())?;
        Ok(Json::object([
            ("lessonId", ids[0].map(Json::from)),
            ("triggerId", ids[1].map(Json::from)),
            ("removedTriggerNode", Some(Json::from(done.removed_trigger_node))),
            ("remainingTriggerCount", Some(Json::from(done.remaining_trigger_count))),
        ]))
    }

    fn add(&self, graph: &mut Graph, input: &Json, options: &Json) -> Result<Json> {
        let root = self.project.path();
        // Without a project folder a path is saved as it is.
        let project = if is_on(options, "bare") { "<T>" } else { &root };
        let triggers = input.get("triggers").unwrap();
        let files: Vec<String> = texts(triggers.get("files"));
        // A long rule is written as its first characters, one letter and how often that follows.
        let rule = match input.get("rule").unwrap() {
            Json::Arr(parts) => format!("{}{}", text(&parts[0]), text(&parts[1]).repeat(number(parts.get(2)).unwrap())),
            rule => text(rule).to_string(),
        };
        let input = AddInput {
            rule,
            topic: text(input.get("topic").unwrap()).to_string(),
            triggers: AddTriggers {
                files: files.iter().map(|file| file.replace("<T>", project)).collect(),
                commands: texts(triggers.get("commands")),
                keywords: texts(triggers.get("keywords")),
            },
            evidence: texts(input.get("evidence")),
            rationale: field(input, "rationale").map(str::to_string),
            created_at: Some("2026-02-02".to_string()),
            always: input.get("scope").is_some(),
        };
        let options = AddOptions {
            allow_new_topic: is_on(options, "allowNewTopic"),
            topic_summary: field(options, "topicSummary"),
            allow_no_trigger: is_on(options, "allowNoTrigger"),
            files: self.files(options),
            root: (!is_on(options, "bare")).then_some(root.as_str()),
            ..AddOptions::default()
        };
        add_into(graph, &input, &options).map(|added| result_to_json(&added))
    }
}

fn result_to_json(added: &AddResult) -> Json {
    let warnings = added.warnings.iter().map(|w| Json::object([("code", Some(Json::from(w.code))), ("message", Some(Json::from(w.message.as_str())))]));
    Json::object([
        ("id", Some(Json::from(added.id.as_str()))),
        ("isNewLesson", Some(Json::from(added.is_new_lesson))),
        ("isNewTopic", Some(Json::from(added.is_new_topic))),
        ("newTriggerIds", Some(Json::strings(&added.new_trigger_ids))),
        ("changes", Some(Json::strings(&added.changes))),
        ("warnings", Some(Json::Arr(warnings.collect()))),
    ])
}

fn plan_to_json(plan: &PrunePlan) -> Json {
    let trims = |trims: &[LessonTrim]| {
        let trim = |trim: &LessonTrim| {
            Json::object([
                ("id", Some(Json::from(trim.id.as_str()))),
                ("removedTriggers", Some(Json::strings(&trim.removed_triggers))),
                ("keptCount", Some(Json::from(trim.kept_count))),
            ])
        };
        Some(Json::Arr(trims.iter().map(trim).collect()))
    };
    Json::object([
        ("removedTriggerIds", Some(Json::strings(&plan.removed_trigger_ids))),
        ("removedTopicIds", Some(Json::strings(&plan.removed_topic_ids))),
        ("trimmedLessons", trims(&plan.trimmed_lessons)),
        ("removedDeadGlobs", trims(&plan.removed_dead_globs)),
        ("unreachableLessons", Some(Json::strings(&plan.unreachable_lessons))),
        ("cap", Some(Json::from(plan.cap))),
        ("empty", Some(Json::from(is_empty_prune_plan(plan)))),
    ])
}

/// A short hash of the file text and of the order of the ids in memory.
fn state(graph: &Graph) -> String {
    let ids = [Json::strings(graph.lessons.keys()), Json::strings(graph.topics.keys()), Json::strings(graph.triggers.keys())];
    let all = Json::Arr([Json::from(serialize_graph(graph))].into_iter().chain(ids).collect());
    sha1_hex(to_json(&all).as_bytes())[..12].to_string()
}

#[test]
fn every_step_changes_the_graph_as_in_the_host() {
    let golden = golden("capture-engine");
    let world = World::new(&golden);
    let mut report = Report::default();
    for scene in list(&golden, "scenes") {
        let about = field(scene, "about").unwrap();
        let start = parse_graph(scene.get("graph").unwrap()).unwrap();
        let mut now = start.clone();
        for step in list(scene, "steps") {
            let before = if is_on(scene, "apart") { &start } else { &now };
            let mut after = before.clone();
            let answer = world.perform(&mut after, step).unwrap_or_else(|e| {
                after = before.clone();
                let input = Some(Json::from(e.is_capture_rejection()));
                Json::object([("error", Some(Json::from(e.message.as_str()))), ("code", e.code().map(Json::from)), ("input", input)])
            });
            let got = (to_json(&answer).replace(&world.project.path(), "<T>"), state(&after));
            let want = (to_json(step.get("want").unwrap()), text(step.get("state").unwrap()).to_string());
            let is_right = got == want;
            report.check((about, to_json(step), serialize_graph(&after)), got, want);
            if !is_right {
                break; // The next steps would show the same difference again.
            }
            now = after;
        }
    }
}

#[test]
fn a_capture_without_a_date_is_from_today() {
    let input = AddInput { rule: "A rule.".into(), topic: "git".into(), always: true, ..Default::default() };
    let options = AddOptions { allow_new_topic: true, topic_summary: Some("Git."), ..Default::default() };
    let mut graph = Graph::default();
    let days = [now_iso()[..10].to_string(), add_into(&mut graph, &input, &options).unwrap().id, now_iso()[..10].to_string()];
    let created = &graph.lessons.get(&days[1]).unwrap().created_at;
    assert!(*created == days[0] || *created == days[2], "{created}");
}

/// Somebody may have changed the graph since the plan was made.
#[test]
fn a_plan_for_another_graph_skips_what_is_gone() {
    let trim = |id: &str| LessonTrim { id: id.into(), removed_triggers: vec!["t".into()], kept_count: 0 };
    let plan = PrunePlan {
        removed_trigger_ids: vec!["gone".into()],
        removed_topic_ids: vec!["gone".into()],
        trimmed_lessons: vec![trim("ghost")],
        removed_dead_globs: vec![trim("ghost")],
        ..Default::default()
    };
    let input = AddInput { rule: "A rule.".into(), topic: "git".into(), always: true, ..Default::default() };
    let options = AddOptions { allow_new_topic: true, topic_summary: Some("Git."), ..Default::default() };
    let mut graph = Graph::default();
    add_into(&mut graph, &input, &options).unwrap();
    let before = graph.clone();
    apply_prune_to_graph(&mut graph, &plan);
    assert_eq!(graph, before);
}
