//! The merge driver and `lessons resolve` on many conflicts, compared with AgentsMesh.
mod common;
mod repo;

use common::{Report, TempDir, field, golden, list, text};
use oncebit::cli::flags::Flags;
use oncebit::cli::lessons;
use oncebit::cli::outcome::{Line, Outcome};
use oncebit::js::{Json, to_json};
use repo::{GRAPH, Repo};
use std::collections::HashMap;

const SIDES: [&str; 3] = ["base", "ours", "theirs"];

fn run(args: &[&str], root: &str) -> Outcome {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    lessons::run(&Flags::default(), &args, root).unwrap()
}

/// The lines as AgentsMesh names them, without the error at the end.
fn lines(outcome: &Outcome) -> Vec<String> {
    let line = |line: &Line| match line {
        Line::Info(text) => Some(format!("info {text}")),
        Line::Success(text) => Some(format!("success {text}")),
        Line::Warn(text) => Some(format!("warn {text}")),
        Line::Error(text) => (outcome.error.as_ref() != Some(text)).then(|| format!("error {text}")),
        Line::Raw(text) => Some(format!("raw {text}")),
    };
    outcome.lines.iter().filter_map(line).collect()
}

/// The cases name their texts by number.
struct Texts<'j>(&'j [Json]);

impl<'j> Texts<'j> {
    fn get(&self, at: &Json) -> Option<String> {
        at.as_num().map(|at| text(&self.0[at as usize]).to_string())
    }

    fn list(&self, value: &Json) -> Vec<Option<String>> {
        value.as_arr().unwrap().iter().map(|at| self.get(at)).collect()
    }
}

fn place(dir: &TempDir, name: &str, content: Option<&str>) {
    match content {
        Some(content) => drop(dir.write(name, content)),
        None => drop(std::fs::remove_file(dir.join(name))),
    }
}

fn found(dir: &TempDir, name: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(name)).ok()
}

#[test]
fn the_merge_driver_answers_and_writes_the_same() {
    let golden = golden("conflict");
    let texts = Texts(list(&golden, "texts"));
    let dir = TempDir::new();
    let mut report = Report::default();
    for case in list(&golden, "drives") {
        let name = field(case, "name").unwrap();
        for (side, content) in SIDES.iter().zip(texts.list(case.get("sides").unwrap())) {
            place(&dir, side, content.as_deref());
        }
        let outcome = run(&["merge-driver", &dir.join("base"), &dir.join("ours"), &dir.join("theirs")], &dir.path());
        let warnings: Vec<_> = lines(&outcome).into_iter().map(Some).collect();
        report.check((name, "exit"), f64::from(outcome.exit), case.get("exit").and_then(Json::as_num).unwrap());
        report.check((name, "data"), outcome.data.as_ref().map(to_json), texts.get(case.get("data").unwrap()));
        report.check((name, "warnings"), warnings, texts.list(case.get("warnings").unwrap()));
        report.check((name, "error"), outcome.error, texts.get(case.get("error").unwrap()));
        report.check((name, "file"), found(&dir, "ours"), texts.get(case.get("file").unwrap()));
    }
}

/// What `lessons resolve` says, and the file after it.
type Run = (f64, Option<String>, Option<String>, Vec<Option<String>>, Option<String>);

fn settle(dir: &TempDir) -> Run {
    let root = dir.path();
    let outcome = run(&["resolve"], &root);
    let told = lines(&outcome).into_iter().map(Some).collect();
    // What Git says about a lost object differs from version to version.
    let error = outcome.error.map(|error| match error.split_once("could not read merge stage ") {
        Some((start, rest)) => format!("{start}could not read merge stage {}", &rest[..3]),
        None => error,
    });
    (f64::from(outcome.exit), outcome.data.as_ref().map(to_json), error, told, found(dir, GRAPH))
}

fn wanted(texts: &Texts, run: &Json) -> Run {
    let [_, exit, data, error, told, file] = run.as_arr().unwrap() else { panic!("{run:?}") };
    (exit.as_num().unwrap(), texts.get(data), texts.get(error), texts.list(told), texts.get(file))
}

/// Puts the three versions of a case into the index, as a merge that stopped does.
fn unmerge(repo: &Repo, objects: &mut HashMap<String, String>, stages: &[Option<String>], lost: bool) {
    let mut entries = format!("0 {}\t{GRAPH}\n", "0".repeat(40));
    for (at, content) in stages.iter().enumerate().filter_map(|(at, content)| Some((at, content.as_ref()?))) {
        let object = objects.entry(content.clone()).or_insert_with(|| {
            repo.feed(&["hash-object", "-w", "--stdin"], content).trim().to_string()
        });
        let object = if lost { &"1".repeat(40) } else { object };
        entries += &format!("100644 {object} {}\t{GRAPH}\n", at + 1);
    }
    repo.feed(&["update-index", "--index-info"], &entries);
}

/// The runs of a case: got and wanted.
fn check_states<'j>(texts: &Texts, cases: impl Iterator<Item = &'j Json>) -> Vec<(String, Run, Run)> {
    let (repo, outside, mut objects) = (Repo::new(), TempDir::new(), HashMap::new());
    let mut results = Vec::new();
    for case in cases {
        let marks: Vec<&str> = case.get("marks").unwrap().as_arr().unwrap().iter().map(text).collect();
        let dir = if case.get("outside").is_some() { &outside } else { &repo.dir };
        let stages = case.get("stages").filter(|stages| stages.as_arr().is_some());
        if case.get("outside").is_none() {
            unmerge(&repo, &mut objects, &stages.map_or(Vec::new(), |stages| texts.list(stages)), case.get("lost").is_some());
        }
        marks.iter().for_each(|mark| drop(repo.dir.write(&format!(".git/{mark}"), "")));
        place(dir, GRAPH, texts.get(case.get("file").unwrap()).as_deref());
        for (at, want) in list(case, "runs").iter().enumerate() {
            results.push((format!("{}, run {at}", field(case, "name").unwrap()), settle(dir), wanted(texts, want)));
        }
        marks.iter().for_each(|mark| std::fs::remove_file(repo.dir.join(&format!(".git/{mark}"))).unwrap());
    }
    results
}

#[test]
fn an_unfinished_merge_is_resolved_the_same() {
    const THREADS: usize = 6;
    let golden = golden("conflict");
    let texts = Texts(list(&golden, "texts"));
    let states = list(&golden, "states");
    let results = std::thread::scope(|scope| {
        let part = |first: usize| (texts.0, states.iter().skip(first).step_by(THREADS));
        let threads: Vec<_> = (0..THREADS).map(part).map(|(texts, cases)| scope.spawn(|| check_states(&Texts(texts), cases))).collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect::<Vec<_>>()
    });
    let mut report = Report::default();
    for (name, got, want) in results {
        report.check(name, got, want);
    }
}
