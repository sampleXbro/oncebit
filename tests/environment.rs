//! What the exported session id and the logs change in recall, seen from the command line.
mod common;

use common::{TempDir, clean_env, text};
use oncebit::js::{Json, date, parse_json};
use oncebit::lessons::graph::{Graph, Lesson, Status, Topic, Trigger, TriggerKind, serialize_graph};
use oncebit::sys::env::now_ms;
use std::io::Write;
use std::process::{Command, Stdio};

const GRAPH: &str = ".agentsmesh/lessons/lessons.json";
const LOGS: &str = ".agentsmesh/lessons";

/// A project with one trigger for `src/a.ts` and the temp folder of its programs.
struct Project(TempDir);

impl Project {
    /// Lessons by id, rule and whether they hold for every task. The later ones are newer.
    fn new(lessons: &[(&str, &str, bool)]) -> Self {
        let mut graph = Graph::default();
        graph.topics.insert("t", Topic { summary: "T.".into() });
        graph.triggers.insert("f", Trigger { kind: TriggerKind::FileGlob, pattern: "src/*.ts".into() });
        for (at, (id, rule, always)) in lessons.iter().enumerate() {
            graph.lessons.insert(*id, Lesson {
                rule: rule.to_string(),
                rationale: None,
                topics: vec!["t".into()],
                triggers: vec!["f".into()],
                evidence: vec![],
                status: Status::Active,
                superseded_by: None,
                created_at: format!("2026-01-{:02}", at + 1),
                always: *always,
            });
        }
        clean_env();
        let dir = TempDir::new();
        dir.write(GRAPH, &serialize_graph(&graph));
        dir.write("tmp/keep", "");
        Self(dir)
    }

    fn run(&self, args: &[&str], variables: &[(&str, &str)], input: &str) -> String {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
        command.env(if cfg!(windows) { "TEMP" } else { "TMPDIR" }, self.0.join("tmp")).envs(variables.iter().copied());
        command.arg("lessons").args(args).current_dir(self.0.path()).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The ids that a query returns.
    fn query(&self, args: &[&str], variables: &[(&str, &str)]) -> Vec<String> {
        let answer = parse_json(&self.run(&[&["query", "--json"], args].concat(), variables, "")).unwrap();
        let lessons = answer.get("data").and_then(|data| data.get("lessons")).and_then(Json::as_arr).unwrap();
        lessons.iter().map(|lesson| text(lesson.get("id").unwrap()).to_string()).collect()
    }
}

#[test]
fn a_lesson_that_never_helped_comes_last() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false), ("b", "Keep the quoted paths!", false)]);
    let edit = ["--file", "src/a.ts"];
    let before = project.query(&edit, &[]);
    assert_eq!(before.len(), 2);
    let row = |minutes: i64, rest: &str| {
        let ts = date::iso(now_ms() - minutes * 60_000);
        format!("{{\"ts\":\"{ts}\",\"contextKey\":\"file:src/a.ts\",\"session\":\"s\",{rest}}}\n")
    };
    let rounds = (1..=4).map(|round| {
        let shown = format!("\"kind\":\"delivered\",\"lessonId\":\"{}\",\"rank\":0", before[0]);
        row(round * 100, &shown) + &row(round * 100 - 1, "\"kind\":\"failure\"")
    });
    project.0.write(&format!("{LOGS}/outcome-log.jsonl"), &rounds.collect::<String>());
    assert_eq!(project.query(&edit, &[]), [before[1].clone(), before[0].clone()]);
}

#[test]
fn the_exported_session_is_logged_also_when_nothing_is_left_out() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false)]);
    let variables = [("ONCEBIT_SESSION_ID", "shell"), ("ONCEBIT_TELEMETRY", "1")];
    for _ in 0..2 {
        assert_eq!(project.query(&["--file", "src/a.ts", "--no-dedup"], &variables), ["a"]);
    }
    let log = project.0.read(&format!("{LOGS}/recall-log.jsonl"));
    assert_eq!(log.lines().filter(|row| row.contains("\"session\":\"shell\"")).count(), 2, "{log}");
}

#[test]
fn rules_for_every_task_fit_600_tokens() {
    // A token is four letters.
    let rules = |second: usize| [("old", "x".repeat(second)), ("new", "y".repeat(400))];
    for (second, want) in [(2000, &["new", "old"][..]), (2001, &["new"][..])] {
        let [old, new] = rules(second);
        let project = Project::new(&[(old.0, &old.1, true), (new.0, &new.1, true)]);
        assert_eq!(project.query(&["--always"], &[]), want, "{second} letters");
    }
}

#[test]
fn a_new_context_forgets_the_exported_session_and_the_one_of_the_day() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false)]);
    let exported = [("ONCEBIT_SESSION_ID", "shell")];
    let auto = ["--file", "src/a.ts", "--session", "auto"];
    let start = |source: &str| {
        let event = format!("{{\"hook_event_name\":\"SessionStart\",\"source\":\"{source}\",\"session_id\":\"host\"}}");
        project.run(&["hook"], &exported, &event);
    };
    for variables in [&exported[..], &[]] {
        assert_eq!(project.query(&auto, variables), ["a"]);
        assert_eq!(project.query(&auto, variables), [""; 0]);
    }
    start("resume");
    for variables in [&exported[..], &[]] {
        assert_eq!(project.query(&auto, variables), [""; 0]);
    }
    start("compact");
    for variables in [&exported[..], &[]] {
        assert_eq!(project.query(&auto, variables), ["a"]);
    }
}

#[test]
fn each_agent_session_has_a_list_of_its_own() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false)]);
    let auto = ["--file", "src/a.ts", "--session", "auto"];
    let (one, two) = (("CLAUDE_CODE_SESSION_ID", "c1"), ("CLAUDE_CODE_SESSION_ID", "c2"));
    let codex = ("CODEX_THREAD_ID", "x1");
    // The last one is Codex, started inside the first session. A blank id counts as none.
    let agents = [&[one][..], &[two], &[codex], &[one, codex], &[("CLAUDE_CODE_SESSION_ID", " ")]];
    for variables in agents {
        assert_eq!(project.query(&auto, variables), ["a"], "{variables:?}");
        assert_eq!(project.query(&auto, variables), [""; 0], "{variables:?}");
    }
    // The program that reports the start may lack the variable; the id in its event is enough.
    project.run(&["hook"], &[], r#"{"hook_event_name":"SessionStart","source":"compact","session_id":"c1"}"#);
    assert_eq!(project.query(&auto, &[one]), ["a"]);
    for variables in [&[two][..], &[codex], &[one, codex]] {
        assert_eq!(project.query(&auto, variables), [""; 0], "{variables:?}");
    }
    let mine = [("ONCEBIT_SESSION_ID", "mine"), one, ("ONCEBIT_TELEMETRY", "1")];
    assert_eq!(project.query(&auto, &mine), ["a"]);
    project.query(&auto, &[one, codex, ("ONCEBIT_TELEMETRY", "1")]);
    let log = project.0.read(&format!("{LOGS}/recall-log.jsonl"));
    assert!(log.contains(r#""session":"mine""#) && log.contains(r#""session":"auto-c1+x1""#), "{log}");
}

/// Claude Code reads the file before each shell command. In its sandbox a command has another temp folder than the
/// hook, so the hook cannot find the list to clear it.
#[test]
fn a_new_context_gives_the_shell_a_new_list() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false)]);
    project.0.write("env.sh", "export OTHER=1");
    project.0.write("sandbox/keep", "");
    let (file, sandbox) = (project.0.join("env.sh"), project.0.join("sandbox"));
    let temp = if cfg!(windows) { "TEMP" } else { "TMPDIR" };
    let hook = |source: &str, variables: &[(&str, &str)]| {
        let event = format!("{{\"hook_event_name\":\"SessionStart\",\"source\":\"{source}\",\"session_id\":\"c1\"}}");
        std::thread::sleep(std::time::Duration::from_millis(2));
        project.run(&["hook"], variables, &event);
        project.0.read("env.sh")
    };
    let start = |source: &str| hook(source, &[("CLAUDE_CODE_SESSION_ID", "c1"), ("CLAUDE_ENV_FILE", &file)]);
    let shell = |env: &str| {
        let mark = env.lines().filter_map(|line| line.strip_prefix("export ONCEBIT_CONTEXT=")).next_back().unwrap().to_string();
        assert!(!mark.is_empty() && mark.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()), "{mark}");
        let variables = [("CLAUDE_CODE_SESSION_ID", "c1"), ("ONCEBIT_CONTEXT", mark.as_str()), (temp, sandbox.as_str())];
        project.query(&["--file", "src/a.ts", "--session", "auto"], &variables)
    };
    let first = start("startup");
    assert!(first.starts_with("export OTHER=1\nexport ONCEBIT_CONTEXT=") && first.ends_with('\n'), "{first}");
    assert_eq!(shell(&first), ["a"]);
    assert_eq!(shell(&first), [""; 0]);
    assert_eq!(start("resume"), first);
    let second = start("compact");
    assert_eq!(shell(&second), ["a"]);
    // Another tool, and an agent that was started from a Claude Code shell, leave the file alone.
    assert_eq!(hook("startup", &[("CLAUDE_ENV_FILE", &file)]), second);
    assert_eq!(hook("compact", &[("CLAUDE_CODE_SESSION_ID", "outer"), ("CLAUDE_ENV_FILE", &file)]), second);
    // Without its mark a resumed context would get the list from before `compact`.
    project.0.write("env.sh", "export OTHER=1\n");
    assert_eq!(shell(&start("resume")), ["a"]);
    std::fs::remove_file(&file).unwrap();
    // A file that cannot be written changes nothing.
    for bad in [project.0.join("missing/env.sh"), String::new(), sandbox.clone()] {
        project.run(&["hook"], &[("CLAUDE_CODE_SESSION_ID", "c1"), ("CLAUDE_ENV_FILE", &bad)], r#"{"hook_event_name":"SessionStart","session_id":"c1"}"#);
    }
    // The first start of a session: there is no file yet.
    assert!(start("startup").starts_with("\nexport ONCEBIT_CONTEXT="));
}

/// Both programs may work in one project, and an older hook may have set the mark of the context.
#[test]
fn a_variable_of_agentsmesh_counts_while_ours_is_not_set() {
    let project = Project::new(&[("a", "Keep the quoted paths.", false)]);
    let auto = ["--file", "src/a.ts", "--session", "auto"];
    for (ours, theirs) in [("ONCEBIT_SESSION_ID", "AGENTSMESH_SESSION_ID"), ("ONCEBIT_CONTEXT", "AGENTSMESH_LESSONS_CONTEXT")] {
        assert_eq!(project.query(&auto, &[(theirs, ours)]), ["a"], "{theirs}");
        assert_eq!(project.query(&auto, &[(ours, ours)]), [""; 0], "{ours} names the same list");
        assert_eq!(project.query(&auto, &[(ours, theirs), (theirs, ours)]), ["a"], "{ours} wins");
    }
    let log = format!("{LOGS}/recall-log.jsonl");
    let rows = || std::fs::read_to_string(project.0.join(&log)).map_or(0, |log| log.lines().count());
    for (variables, want) in [
        (&[("AGENTSMESH_LESSONS_TELEMETRY", "1")][..], 1),
        (&[("ONCEBIT_TELEMETRY", "0"), ("AGENTSMESH_LESSONS_TELEMETRY", "1")], 1),
        (&[("ONCEBIT_TELEMETRY", "1"), ("AGENTSMESH_LESSONS_TELEMETRY", "0")], 2),
    ] {
        project.query(&["--file", "src/a.ts"], variables);
        assert_eq!(rows(), want, "{variables:?}");
    }
}
