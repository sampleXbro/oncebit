//! `lessons validate` and the exact lookups read `.oncebit/links.json` without Node.
mod common;
mod repo;

use common::TempDir;
use repo::Repo;
use std::process::{Command, Stdio};

const LINKS: &str = ".oncebit/links.json";
const GRAPH: &str = r#"{
  "version": 2, "topics": { "t": { "summary": "T." } },
  "triggers": { "word": { "kind": "keyword", "pattern": "quotes" } },
  "lessons": {
    "keep": { "rule": "Keep quotes.", "topics": ["t"], "triggers": ["word"], "evidence": [], "status": "active", "createdAt": "2026-01-01" },
    "old": { "rule": "Old.", "topics": ["t"], "triggers": ["word"], "evidence": [], "status": "deprecated", "createdAt": "2026-01-01" },
    "all": { "rule": "Always.", "topics": ["t"], "triggers": [], "evidence": [], "status": "active", "scope": "always", "createdAt": "2026-01-01" }
  }
}"#;

/// The exit code, standard output and standard error.
fn run(dir: &TempDir, args: &[&str]) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oncebit"));
    let done = command.args(args).current_dir(dir.path()).stdin(Stdio::null()).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (done.status.code(), text(&done.stdout), text(&done.stderr))
}

fn project() -> TempDir {
    let dir = TempDir::new();
    dir.write(".git/keep", "");
    dir.write(".agentsmesh/lessons/lessons.json", GRAPH);
    dir.write("src/a.rs", "fn rewrite_path() {}\nstruct Token;\n");
    dir
}

/// The findings about links, each as `CODE: message`.
fn link_findings(dir: &TempDir) -> Vec<String> {
    let (code, _, err) = run(dir, &["validate"]);
    assert_eq!(code, Some(0), "links never make the graph wrong: {err}");
    let lines = err.lines().filter_map(|line| line.split_once("WARNING ").map(|(_, rest)| rest));
    lines.filter(|line| line.starts_with("LINK")).map(str::to_string).collect()
}

#[test]
fn a_project_without_links_or_with_good_ones_has_nothing_to_report() {
    let dir = project();
    let before = run(&dir, &["validate", "--json"]);
    dir.write(LINKS, r#"[
      { "id": "keep", "file": "src/a.rs" }, { "id": "keep", "file": "./src/a.rs", "symbol": "path::rewrite_path" },
      { "id": "keep", "file": "src/a.rs", "symbol": "Token", "check": "quotes" }, { "id": "keep", "check": "only a check" }
    ]"#);
    assert_eq!(run(&dir, &["validate", "--json"]), before);
}

#[test]
fn each_problem_of_a_link_is_named() {
    let dir = project();
    dir.write(LINKS, r#"[
      { "id": "gone", "check": "c" }, { "id": "old", "check": "c" }, { "id": "all", "file": "src/a.rs" },
      { "id": "keep", "file": "src/moved.rs", "symbol": "x" }, { "id": "keep", "file": "src/a.rs", "symbol": "rewrite" },
      { "id": "keep", "file": "../a.rs" }, { "id": "keep", "symbol": "x" }, { "id": "keep", "files": "src/a.rs" }, 7
    ]"#);
    let expected = [
        "LINK_INVALID: .oncebit/links.json: link 6 is left out: expected a repository-relative path without traversal",
        "LINK_INVALID: .oncebit/links.json: link 7 is left out: a link needs a file or check, and a symbol needs a file",
        "LINK_INVALID: .oncebit/links.json: link 8 is left out: invalid link fields",
        "LINK_INVALID: .oncebit/links.json: link 9 is left out: invalid link fields",
        "LINK_UNAVAILABLE: A link has no effect: there is no lesson \"gone\". Remove it from .oncebit/links.json.",
        "LINK_UNAVAILABLE: A link has no effect: lesson \"old\" is deprecated. Remove it from .oncebit/links.json.",
        "LINK_UNAVAILABLE: A link has no effect: lesson \"all\" is shown with every task. Remove it from .oncebit/links.json.",
        "LINK_FILE_MISSING: A link of lesson \"keep\" names src/moved.rs, which does not exist.",
        "LINK_SYMBOL_MISSING: A link of lesson \"keep\" names \"rewrite\", which is no longer in src/a.rs.",
    ];
    assert_eq!(link_findings(&dir), expected);
}

#[test]
fn a_moved_file_is_named_with_its_new_path() {
    let repo = Repo::new();
    let dir = &repo.dir;
    dir.write(".agentsmesh/lessons/lessons.json", GRAPH);
    dir.write("src/a.rs", "a body that is long enough\nto be seen as the same file\nafter a rename\n");
    dir.write(LINKS, r#"[{ "id": "keep", "file": "src/a.rs" }]"#);
    repo.commit("start");
    assert_eq!(link_findings(dir), [""; 0]);
    std::fs::rename(dir.join("src/a.rs"), dir.join("src/b.rs")).unwrap();
    repo.commit("move");
    let expected = "LINK_FILE_MISSING: A link of lesson \"keep\" names src/a.rs, which does not exist. Git shows that the file is now \"src/b.rs\".";
    assert_eq!(link_findings(dir), [expected]);
}

#[test]
fn a_file_that_cannot_be_read_is_one_finding() {
    let dir = project();
    for (text, reason) in [
        ("{", "JSON"),
        (r#"{ "id": "keep" }"#, "expected an array of links"),
        (r#"{ "version": 2, "links": [] }"#, "links.json has version 2, newer than this oncebit can read"),
    ] {
        dir.write(LINKS, text);
        let found = link_findings(&dir);
        assert!(found.len() == 1 && found[0].starts_with("LINKS_UNREADABLE: ") && found[0].contains(reason), "{text}: {found:?}");
        let (code, _, err) = run(&dir, &["index", "query", "--project", "--file", "src/a.rs"]);
        assert!(code == Some(2) && err.contains(reason), "{text}: {err}");
    }
}

#[test]
fn a_broken_link_does_not_stop_the_others() {
    let dir = project();
    dir.write(LINKS, r#"[{ "id": "keep", "file": "../a.rs" }, { "id": "keep", "file": "src/a.rs" }]"#);
    let warning = "oncebit: .oncebit/links.json: link 1 is left out: expected a repository-relative path without traversal\n";
    let ids = run(&dir, &["index", "candidates", "--file", "src/a.rs"]);
    assert_eq!(ids, (Some(0), "[\"keep\"]\n".to_string(), warning.to_string()));
}

#[test]
fn an_id_that_no_lesson_can_have_is_a_broken_link() {
    let dir = project();
    dir.write(LINKS, r#"[{ "id": "x\n\u001b[2Jtext", "check": "c" }]"#);
    assert_eq!(link_findings(&dir), ["LINK_INVALID: .oncebit/links.json: link 1 is left out: invalid lesson ID"]);
}

/// The lookups refuse it too. Its message must not show the start of a private file.
#[cfg(unix)]
#[test]
fn a_links_file_that_is_a_link_is_not_read() {
    let dir = project();
    dir.write("private", "token=abc");
    std::fs::create_dir(dir.join(".oncebit")).unwrap();
    std::os::unix::fs::symlink(dir.join("private"), dir.join(LINKS)).unwrap();
    let reason = "expected a regular file, not a link or device";
    assert_eq!(link_findings(&dir), [format!("LINKS_UNREADABLE: .oncebit/links.json: {reason}")]);
    assert!(run(&dir, &["index", "query", "--project", "--file", "src/a.rs"]).2.contains(reason));
}

/// The reason quotes the file, which a stranger can have written.
#[test]
fn a_reason_stays_on_one_line() {
    let dir = project();
    dir.write(LINKS, "\n✓ Graph: ok.\n\u{1b}[2J");
    let found = link_findings(&dir);
    assert!(found.len() == 1 && found[0].contains("✓ Graph: ok."), "{found:?}");
    for args in [&["validate"][..], &["index", "query", "--project", "--file", "src/a.rs"]] {
        let (_, _, err) = run(&dir, args);
        assert!(!err.contains("\n✓") && !err.contains('\u{1b}'), "{err:?}");
    }
}

/// Old source files are not always UTF-8.
#[test]
fn a_symbol_is_searched_in_any_text() {
    let dir = project();
    std::fs::write(dir.join("src/a.rs"), b"// caf\xe9\nfn kept() {}\n").unwrap();
    dir.write(LINKS, r#"[{ "id": "keep", "file": "src/a.rs", "symbol": "kept" }, { "id": "keep", "file": "src/a.rs", "symbol": "gone" }]"#);
    let expected = "LINK_SYMBOL_MISSING: A link of lesson \"keep\" names \"gone\", which is no longer in src/a.rs.";
    assert_eq!(link_findings(&dir), [expected]);
    #[cfg(unix)]
    {
        std::fs::rename(dir.join("src/a.rs"), dir.join("src/shared.rs")).unwrap();
        std::os::unix::fs::symlink("shared.rs", dir.join("src/a.rs")).unwrap();
        assert_eq!(link_findings(&dir), [expected], "a link inside the project");
    }
}

/// Reading or searching the file again for each link takes minutes here.
#[test]
fn many_links_to_one_large_file_take_one_pass() {
    let dir = project();
    dir.write("src/large.rs", &"let some_name = other_name;\n".repeat(80_000));
    let link = |at: usize| format!(r#"{{ "id": "keep", "file": "src/large.rs", "symbol": "gone_{at}" }}"#);
    dir.write(LINKS, &format!("[{}]", (0..20_000).map(link).collect::<Vec<_>>().join(",")));
    let start = std::time::Instant::now();
    assert_eq!(link_findings(&dir).len(), 20_000);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}
