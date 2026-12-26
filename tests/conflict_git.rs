//! Real merges of the graph in Git repositories, with our merge driver and without it. The result must be the
//! union that AgentsMesh makes of the same three files.
mod common;
mod repo;

use common::{TempDir, field, golden, list, text};
use oncebit::cli::outcome::{Line, Outcome};
use oncebit::cli::{flags::Flags, lessons};
use oncebit::js::Json;
use oncebit::lessons::git::operation::{GitOperation, git_operation};
use oncebit::lessons::union::driver::GITATTRIBUTES_ENTRY;
use repo::{GRAPH, Repo};
use std::process::Command;
use std::sync::LazyLock;

const PROGRAM: &str = env!("CARGO_BIN_EXE_oncebit");
static GOLDEN: LazyLock<Json> = LazyLock::new(|| golden("conflict"));

/// Both branches changed the graph in these.
const CASES: [&str; 12] = [
    "both add", "both add the first one", "both edit other fields", "both edit one field", "one edits, one retires", "both retire",
    "one edits, one deletes", "one adds, one deletes", "both delete", "one id for two rules", "one rule with two ids",
    "each retires for the other",
];

/// The common ancestor, our side and the other side, and what the merge driver of AgentsMesh made of them.
struct Case {
    sides: [String; 3],
    clean: bool,
    file: String,
}

fn case(name: &str) -> Case {
    let texts = list(&GOLDEN, "texts");
    let case = list(&GOLDEN, "drives").iter().find(|case| field(case, "name") == Some(name)).unwrap_or_else(|| panic!("no {name}"));
    let content = |at: &Json| text(&texts[at.as_num().unwrap() as usize]).to_string();
    let sides: Vec<String> = list(case, "sides").iter().map(content).collect();
    Case {
        sides: sides.try_into().unwrap(),
        clean: case.get("exit") == Some(&Json::Num(0.0)),
        file: content(case.get("file").unwrap()),
    }
}

/// `main` has our side and is checked out, `feature` has the other one. Each commit changes one more file.
fn branches(sides: &[String; 3], folder: &str) -> Repo {
    let repo = Repo::new();
    let commit = |name: &str, graph: &str| {
        // Both branches made the first graph.
        if !graph.is_empty() {
            repo.dir.write(&format!("{folder}{GRAPH}"), graph);
        }
        repo.dir.write(&format!("{name}.txt"), name);
        repo.commit(name);
    };
    let [base, ours, theirs] = sides;
    repo.dir.write(&format!("{folder}.gitattributes"), &format!("{GITATTRIBUTES_ENTRY}\n"));
    commit("base", base);
    repo.git(&["checkout", "-q", "-b", "feature"]);
    commit("theirs", theirs);
    repo.git(&["checkout", "-q", "main"]);
    commit("ours", ours);
    repo
}

fn set_driver(repo: &Repo, program: &str) {
    repo.git(&["config", "merge.agentsmesh-lessons.driver", &format!("'{program}' lessons merge-driver %O %A %B")]);
}

fn resolve(root: &str) -> Outcome {
    lessons::run(&Flags::default(), &["resolve".to_string()], root).unwrap()
}

/// The last line of a good result: what to do now.
fn next_step(outcome: &Outcome) -> &str {
    match outcome.lines.last() {
        Some(Line::Info(line)) => line.trim_start().strip_prefix("Next: git add .agentsmesh/lessons/lessons.json").unwrap(),
        _ => panic!("{outcome:?}"),
    }
}

fn unmerged(repo: &Repo) -> bool {
    !repo.git(&["ls-files", "-u"]).is_empty()
}

/// Runs the check for every case, on a few threads.
fn for_each_case(check: impl Fn(&'static str) + Sync) {
    std::thread::scope(|scope| {
        for names in CASES.chunks(3) {
            scope.spawn(|| names.iter().for_each(|name| check(name)));
        }
    });
}

#[test]
fn the_driver_combines_a_merge_and_a_rebase() {
    for_each_case(|name| {
        let merge = case(name);
        let repo = branches(&merge.sides, "");
        set_driver(&repo, PROGRAM);
        let merged = repo.try_git(&["merge", "--no-commit", "--no-ff", "feature"]);
        assert_eq!((merged.ok(), unmerged(&repo)), (merge.clean, !merge.clean), "{name}: {merged:?}");
        assert_eq!(merged.stderr.contains("✗ lessons merge-driver: "), !merge.clean, "{name}: {merged:?}");
        assert_eq!(repo.dir.read(GRAPH), merge.file, "{name}");
        repo.git(&["merge", "--abort"]);

        // A rebase puts our commit on top of the other branch, which so becomes "our" side.
        let turned = case(&format!("{name}, turned"));
        let rebased = repo.try_git(&["rebase", "feature"]);
        assert_eq!((rebased.ok(), unmerged(&repo)), (turned.clean, !turned.clean), "{name}: {rebased:?}");
        assert_eq!(repo.dir.read(GRAPH), turned.file, "{name}, turned");
    });
}

#[test]
fn without_a_driver_resolve_makes_the_same_union() {
    for_each_case(|name| {
        let merge = case(name);
        let repo = branches(&merge.sides, "");
        // The changes of these lie on lines far enough from each other for Git.
        let by_lines = ["one edits, one retires", "both delete", "each retires for the other"].contains(&name);
        assert_eq!(repo.try_git(&["merge", "--no-edit", "feature"]).ok(), by_lines, "{name}");
        if by_lines {
            assert_eq!(resolve(&repo.root()).exit, 1, "{name}: nothing to resolve");
            return;
        }
        let resolved = resolve(&repo.root());
        assert_eq!((resolved.exit, next_step(&resolved)), (0, ", then finish the merge (git commit)."), "{name}");
        assert_eq!(repo.dir.read(GRAPH), merge.file, "{name}");
        assert!(unmerged(&repo), "{name}: only the user stages the result");
        repo.git(&["add", GRAPH]);
        repo.git(&["commit", "-q", "--no-edit"]);
    });
}

#[test]
fn a_driver_that_git_cannot_start_drops_nothing_unseen() {
    for (folder, name) in [("", "both add"), ("packages/app/", "both edit other fields")] {
        let merge = case(name);
        let repo = branches(&merge.sides, folder);
        let (root, file) = (repo.dir.join(folder.trim_end_matches('/')), format!("{folder}{GRAPH}"));
        set_driver(&repo, "oncebit-not-installed-xyz");
        assert!(!repo.try_git(&["merge", "--no-edit", "feature"]).ok());
        // Git kept our file, without any marker.
        assert_eq!(repo.dir.read(&file), merge.sides[1]);
        assert_eq!(resolve(&root).exit, 0);
        assert_eq!(repo.dir.read(&file), merge.file);
    }
}

/// The file reads well, but nobody can compare it with a side that Git cannot read.
#[test]
fn a_damaged_repository_counts_as_unfinished() {
    let merge = case("both add");
    let repo = branches(&merge.sides, "");
    assert!(!repo.try_git(&["merge", "--no-edit", "feature"]).ok());
    repo.dir.write(GRAPH, &merge.file);
    let validate = || lessons::run(&Flags::default(), &["validate".to_string()], &repo.root()).unwrap();
    assert_eq!(validate().exit, 0, "the union is complete");
    let stage = repo.git(&["rev-parse", &format!(":3:{GRAPH}")]);
    let (folder, name) = stage.trim().split_at(2);
    std::fs::remove_file(repo.dir.join(&format!(".git/objects/{folder}/{name}"))).unwrap();
    assert!(format!("{:?}", validate()).contains("MERGE_CONFLICT"), "{:?}", validate());
}

#[test]
fn a_project_below_the_top_folder_is_merged_too() {
    let merge = case("both add");
    let repo = branches(&merge.sides, "packages/app/");
    set_driver(&repo, PROGRAM);
    repo.git(&["merge", "-q", "--no-edit", "feature"]);
    assert_eq!(repo.dir.read(&format!("packages/app/{GRAPH}")), merge.file);
}

#[test]
fn committed_markers_of_every_style_are_resolved() {
    let merge = case("both edit other fields");
    for style in ["merge", "diff3", "zdiff3"] {
        let repo = branches(&merge.sides, "");
        let merged = repo.try_git(&["-c", &format!("merge.conflictStyle={style}"), "merge", "--no-edit", "feature"]);
        if style == "zdiff3" && merged.stderr.contains("unknown style") {
            continue; // Git before 2.35
        }
        assert!(repo.dir.read(GRAPH).contains("\n<<<<<<< "), "{style}: {merged:?}");
        repo.commit("with markers");
        let resolved = resolve(&repo.root());
        assert_eq!((resolved.exit, next_step(&resolved)), (0, " and commit the fix."), "{style}");
        let data = resolved.data.unwrap();
        assert_eq!(field(&data, "source"), Some("markers"), "{style}");
        assert_eq!(data.get("baseKnown"), Some(&Json::Bool(style != "merge")), "{style}");
        if style == "merge" {
            // Without the ancestor nothing tells which side changed the rule, so both texts stay.
            let rules = |text: &str| ["\"Base.\"", "\"Reworded.\""].map(|rule| text.contains(rule));
            assert_eq!((rules(&repo.dir.read(GRAPH)), rules(&merge.file)), ([true, true], [false, true]));
        } else {
            assert_eq!(repo.dir.read(GRAPH), merge.file, "{style}");
        }
    }
}

#[test]
fn the_named_next_step_ends_the_operation() {
    let merge = case("both add");
    let run = |repo: &Repo, start: &[&str], idle: bool, next: &str, end: &[&str]| {
        assert!(!repo.try_git(start).ok(), "{start:?} stops");
        assert!(unmerged(repo), "{start:?}");
        assert_eq!(git_operation(&repo.root()) == Some(GitOperation::Idle), idle, "{start:?}");
        let resolved = resolve(&repo.root());
        assert_eq!((resolved.exit, next_step(&resolved)), (0, next), "{start:?}");
        repo.git(&["add", GRAPH]);
        repo.git(end);
        assert_eq!(git_operation(&repo.root()), Some(GitOperation::Idle), "{end:?}");
        assert!(!unmerged(repo), "{end:?}");
        repo.dir.read(GRAPH)
    };
    let repo = || branches(&merge.sides, "");
    assert_eq!(run(&repo(), &["merge", "feature"], false, ", then finish the merge (git commit).", &["commit", "-q", "--no-edit"]), merge.file);
    assert_eq!(run(&repo(), &["rebase", "feature"], false, ", then git rebase --continue.", &["rebase", "--continue"]), merge.file);
    assert_eq!(run(&repo(), &["cherry-pick", "feature"], false, ", then git cherry-pick --continue.", &["cherry-pick", "--continue"]), merge.file);

    // Work that was put aside comes back into a branch that moved on. No operation is open then.
    let stashed = branches(&merge.sides, "");
    stashed.dir.write(GRAPH, &merge.sides[2]);
    stashed.git(&["reset", "-q", "--soft", "HEAD~"]);
    stashed.git(&["reset", "-q"]);
    stashed.git(&["stash", "push", "-q", "--", GRAPH]);
    stashed.dir.write(GRAPH, &merge.sides[1]);
    stashed.commit("moved on");
    assert_eq!(run(&stashed, &["stash", "pop"], true, " and commit the fix.", &["commit", "-q", "-m", "fix"]), merge.file);

    // Taking a commit back cannot take its lesson back: what one side holds stays.
    let reverted = branches(&merge.sides, "");
    reverted.dir.write(GRAPH, &merge.file);
    reverted.commit("later");
    assert_eq!(run(&reverted, &["revert", "--no-edit", "HEAD~"], false, ", then git revert --continue.", &["revert", "--continue"]), merge.file);
}

#[test]
fn a_side_that_cannot_be_read_stays_in_the_file_until_it_is_corrected() {
    let Case { sides, clean, file } = case("theirs is not JSON");
    assert!(!clean);
    let repo = branches(&sides, "");
    set_driver(&repo, PROGRAM);
    let merged = repo.try_git(&["merge", "--no-edit", "feature"]);
    assert!(!merged.ok());
    assert!(merged.stderr.contains("✗ lessons merge-driver: .agentsmesh/lessons/lessons.json on the incoming branch"), "{merged:?}");
    assert_eq!(repo.dir.read(GRAPH), file);

    let refused = resolve(&repo.root());
    assert_eq!(refused.exit, 1);
    assert!(refused.error.unwrap().ends_with("then run `oncebit lessons resolve` again."));
    assert_eq!(repo.dir.read(GRAPH), file, "nothing was written");

    repo.dir.write(GRAPH, &file.replace("\"version\": 2,\n", "\"version\": 2\n"));
    let resolved = resolve(&repo.root());
    assert_eq!(field(resolved.data.as_ref().unwrap(), "source"), Some("markers"), "{resolved:?}");
    assert_eq!(repo.dir.read(GRAPH), case("both add").file);
}

/// The driver as Git starts it: in the folder of the files, with short names.
fn drive(sides: &[String; 3], more: &[&str]) -> (Option<i32>, String, String, String) {
    let dir = TempDir::new();
    for (name, content) in ["base", "ours", "theirs"].iter().zip(sides) {
        dir.write(name, content);
    }
    let args = ["lessons", "merge-driver", "base", "ours", "theirs"];
    let output = Command::new(PROGRAM).args(args).args(more).current_dir(dir.path()).env("NO_COLOR", "1").output().unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    (output.status.code(), text(output.stdout), text(output.stderr), dir.read("ours"))
}

#[test]
fn the_driver_talks_on_stderr_only() {
    let quiet = case("both add");
    assert_eq!(drive(&quiet.sides, &[]), (Some(0), String::new(), String::new(), quiet.file.clone()));
    // Git can be told to pass more, such as the path.
    assert_eq!(drive(&quiet.sides, &["7", GRAPH]), (Some(0), String::new(), String::new(), quiet.file.clone()));

    for (name, code, sign) in [("a base that is not JSON", 0, "⚠"), ("one rule with two ids", 1, "✗"), ("theirs is newer", 1, "✗")] {
        let case = case(name);
        let (exit, stdout, stderr, file) = drive(&case.sides, &[]);
        assert_eq!((exit, stdout.as_str(), &file), (Some(code), "", &case.file), "{name}");
        assert!(stderr.starts_with(&format!("{sign} lessons merge-driver: ")) && stderr.ends_with(".\n"), "{name}: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "{name}: {stderr}");
    }

    let nothing = Command::new(PROGRAM).args(["lessons", "merge-driver", "base", "ours"]).env("NO_COLOR", "1").output().unwrap();
    assert_eq!(nothing.status.code(), Some(1));
    assert_eq!(String::from_utf8(nothing.stderr).unwrap(), "✗ lessons merge-driver: expected base, ours and theirs paths.\n");
}

/// AgentsMesh keeps half of a Unicode pair. Our texts cannot hold it, so no union may write the graph.
#[test]
fn half_of_a_unicode_pair_is_never_saved_as_something_else() {
    let merge = case("both add");
    let [base, ours, theirs] = merge.sides;
    let odd = theirs.replace("Theirs B.", "Theirs \\ud83d B.");
    for (sides, place) in [([base.clone(), ours.clone(), odd.clone()], "the incoming branch"), ([base.clone(), odd, ours], "this branch")] {
        let (exit, stdout, stderr, file) = drive(&sides, &[]);
        assert_eq!((exit, stdout.as_str()), (Some(1), ""));
        assert!(stderr.contains(&format!("{place} is not a valid lessons graph (half of a Unicode pair")), "{stderr}");
        assert!(file.contains("\"Theirs \\ud83d B.\"") && file.contains("\"Ours A.\""), "{file}");

        let repo = branches(&sides, "");
        assert!(!repo.try_git(&["merge", "--no-edit", "feature"]).ok());
        let conflicted = repo.dir.read(GRAPH);
        assert_eq!(resolve(&repo.root()).exit, 1);
        assert_eq!(repo.dir.read(GRAPH), conflicted);
        // Corrected in the file, as the refusal asks for.
        repo.dir.write(GRAPH, &conflicted.replace("\\ud83d ", ""));
        assert_eq!(resolve(&repo.root()).exit, 0);
        assert_eq!(repo.dir.read(GRAPH), merge.file);
    }
}

#[test]
fn half_of_a_unicode_pair_in_the_ancestor_does_no_harm() {
    let merge = case("both add");
    let [base, ours, theirs] = merge.sides;
    let sides = [base.replace("\"Base.\"", "\"Base \\ud83d.\""), ours, theirs];
    assert_ne!(sides[0], base);
    assert_eq!(drive(&sides, &[]), (Some(0), String::new(), String::new(), merge.file));
}

#[test]
fn a_lesson_of_another_program_with_half_of_a_unicode_pair_survives_a_second_resolve() {
    let repo = branches(&case("both add").sides, "");
    assert!(!repo.try_git(&["merge", "--no-edit", "feature"]).ok());
    assert_eq!(resolve(&repo.root()).exit, 0);
    let resolved = repo.dir.read(GRAPH).replace("\"rule\": \"Base.\"", "\"rule\": \"Base \\ud83d.\"");
    repo.dir.write(GRAPH, &resolved);
    assert_eq!(resolve(&repo.root()).exit, 0);
    assert!(resolved.contains("Base \\ud83d."), "{resolved}");
    assert_eq!(repo.dir.read(GRAPH), resolved);
}

#[test]
fn a_file_that_the_user_locked_is_left_alone() {
    let merge = case("both add");
    let repo = branches(&merge.sides, "");
    set_driver(&repo, "oncebit-not-installed-xyz");
    assert!(!repo.try_git(&["merge", "--no-edit", "feature"]).ok());
    let path = repo.dir.join(GRAPH);
    let mode = |readonly: bool| {
        let mut mode = std::fs::metadata(&path).unwrap().permissions();
        mode.set_readonly(readonly);
        std::fs::set_permissions(&path, mode).unwrap();
    };
    mode(true);
    let failed = lessons::run(&Flags::default(), &["resolve".to_string()], &repo.root()).unwrap_err();
    assert!(failed.message.contains("is read-only, so nothing was saved"), "{failed:?}");
    assert_eq!(repo.dir.read(GRAPH), merge.sides[1]);
    mode(false);
    assert_eq!(resolve(&repo.root()).exit, 0, "the failed run gave its lock back");
    assert_eq!(repo.dir.read(GRAPH), merge.file);
}
