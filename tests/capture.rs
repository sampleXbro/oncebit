//! The commands that change lessons (`add`, `deprecate`, `merge`, `untrigger`, `strip-markers`, `prune`): whole sessions
//! in one project, compared with the answers, the printed text and the saved files of AgentsMesh.
use oncebit::cli::outcome::{Line, Outcome};
use oncebit::cli::commands;
use oncebit::js::{Json, Regex, sha1::sha1_hex, to_json};
use oncebit::sys::{env::now_iso, fs, git, path::{dirname, join}};

mod common;
mod repo;
use common::{Report, TempDir, field, golden, is_root, list, run, set_mode, symlink, text};
use repo::GRAPH;

const FILES: [&str; 3] = [GRAPH, ".gitignore", ".agentsmesh/lessons/capture-log.jsonl"];

/// A text or JSON is the content of a file; `null` removes it, `link` makes a link and `dir` a folder.
fn write(dir: &TempDir, files: &Json) {
    for (name, content) in files.as_obj().unwrap().iter() {
        let path = dir.join(name);
        fs::remove_all(&path).unwrap();
        match content {
            Json::Null => {}
            Json::Str(content) => _ = dir.write(name, &content.replace("{root}", &dir.path())),
            _ if content.get("dir").is_some() => fs::make_dirs(&path).unwrap(),
            _ if content.get("link").is_some() => symlink(field(content, "link").unwrap(), path),
            _ => _ = dir.write(name, &to_json(content)),
        }
    }
}

/// A short mark for a file, without what differs from run to run; `-` when it is missing.
fn mark(dir: &TempDir, name: &str, days: &[String; 2]) -> String {
    let path = dir.join(name);
    if !fs::exists(&path) {
        return "-".into();
    }
    let Ok(content) = fs::read_text(&path) else { return "folder".into() };
    let mut plain = Regex::new(r#""ts":"[^"]*""#, "").replace_all(&content, r#""ts":"<now>""#);
    for day in days {
        plain = plain.replace(&format!("\"{day}\""), "\"<today>\"");
    }
    sha1_hex(plain.replace(&dir.path(), "{root}").as_bytes())[..10].to_string()
}

fn today() -> String {
    now_iso()[..10].to_string()
}

fn printed(done: &Outcome) -> String {
    let line = |line: &Line| match line {
        Line::Info(text) => format!("{text}\n"),
        Line::Success(text) => format!("✓ {text}\n"),
        Line::Warn(text) => format!("⚠ {text}\n"),
        other => panic!("{other:?} is not for these commands"),
    };
    done.lines.iter().map(line).collect()
}

/// The usage and the example that a refused `add` shows.
fn add_hint() -> String {
    let add = commands::find("add").unwrap();
    format!("\n{}\nExample: {}", add.signature(), add.example)
}

/// The answer in the form of the golden file.
fn answer(dir: &TempDir, step: &Json) -> Json {
    let root = dir.path();
    let words = list(step, "run").iter().map(|word| text(word).replace("{root}", &root));
    let cwd = join(&root, field(step, "in").unwrap_or("."));
    let done = run(&words.collect::<Vec<_>>(), &cwd).unwrap_or_else(|error| Outcome::crash(&error));
    let plain = |text: &str| Json::from(text.replace(&root, "{root}").replace(&dirname(&root), "{above}").replace(&add_hint(), "{hint}"));
    Json::object([
        ("exit", Some(Json::Num(done.exit.into()))),
        ("data", done.data.clone()),
        ("error", done.error.as_deref().map(plain)),
        ("code", done.code.map(Json::from)),
        ("said", done.error.is_none().then(|| plain(&printed(&done)))),
    ])
}

#[test]
fn sessions_answer_print_and_save_like_agentsmesh() {
    let golden = golden("capture");
    assert_eq!(field(&golden, "hint"), Some(add_hint().as_str()));
    let mut report = Report::default();
    let is_root = is_root();
    for session in list(&golden, "sessions") {
        if is_root && list(session, "steps").iter().any(|step| step.get("lock").is_some()) {
            continue;
        }
        if cfg!(windows) && to_json(session).contains(r#"{"link":"#) {
            continue;
        }
        let dir = TempDir::of_agentsmesh();
        write(&dir, session.get("files").unwrap());
        for (at, step) in list(session, "steps").iter().enumerate() {
            let place = format!("{} #{at}", field(session, "about").unwrap());
            if let Some(files) = step.get("write") {
                write(&dir, files);
            }
            if let Some(name) = field(step, "lock") {
                set_mode(dir.join(name), 0o444);
            }
            if step.get("git").is_some() {
                let words = ["-c", "user.name=t", "-c", "user.email=t@localhost"].into_iter().chain(list(step, "git").iter().map(text));
                assert!(git::run(&dir.path(), &words.collect::<Vec<_>>(), None).ok(), "{place}");
            }
            if step.get("run").is_none() {
                continue;
            }
            let before = today();
            let got = answer(&dir, step);
            let days = [before, today()];
            let files: Vec<String> = FILES.iter().map(|name| mark(&dir, name, &days)).collect();
            let place = format!("{place} {}", to_json(step.get("run").unwrap()));
            for key in ["exit", "error", "code", "data", "said"] {
                report.check(format!("{place} {key}"), got.get(key).map(to_json), step.get(key).map(to_json));
            }
            report.check(format!("{place} files"), to_json(&Json::strings(files)), to_json(step.get("files").unwrap()));
        }
    }
}
