//! File globs and project-relative paths against answers of AgentsMesh.
mod common;

use common::{Report, TempDir, golden, list, removed, text};
use oncebit::js::Json;
use oncebit::lessons::git::history::PathHistory;
use oncebit::lessons::glob::breadth::*;
use oncebit::lessons::glob::liveness::{MissingGlobState, missing_glob_state};
use oncebit::lessons::glob::parse::parse_glob;
use oncebit::lessons::glob::project::project_relative_glob;
use oncebit::lessons::glob::scan::is_glob;
use oncebit::lessons::glob::{cannot_match, get_glob_matcher, unsafe_glob_finding};
use oncebit::lessons::graph::{Trigger, TriggerKind};
use oncebit::lessons::matching::normalize::normalize_recall_file;
use oncebit::lessons::types::WorkBudget;

/// More than any glob costs.
const AMPLE: i64 = 1_000_000_000;

fn row(value: &Json) -> &[Json] {
    value.as_arr().unwrap()
}

fn num(value: &Json) -> i64 {
    value.as_num().unwrap() as i64
}

/// The answer and what is left of the budget.
fn spend(pattern: &str, path: &str, remaining: i64) -> (bool, i64) {
    let mut budget = WorkBudget { remaining };
    let hit = get_glob_matcher(pattern).unwrap().test(path, Some(&mut budget));
    (hit, budget.remaining)
}

#[test]
fn globs_are_read_and_matched_as_in_the_host() {
    let golden = golden("glob");
    assert_eq!(list(&golden, "probes").iter().map(text).collect::<Vec<_>>(), GLOB_PROBE_PATHS);
    let mut report = Report::default();
    for case in list(&golden, "globs").iter().map(row) {
        let pattern = text(&case[0]);
        report.check(pattern, parse_glob(pattern).err().as_deref(), case[1].as_str());
        report.check(("narrowness", pattern), glob_narrowness(pattern), case[2].as_num().unwrap());
        let flags = [is_negated_glob, is_broad_file_glob, is_catch_all_glob, is_glob];
        let flags = flags.map(|is| if is(pattern) { "1" } else { "0" }).concat();
        report.check(("negated, broad, catch-all, glob", pattern), &*flags, text(&case[3]));
        report.check(("has a matcher", pattern), get_glob_matcher(pattern).is_some(), case.len() > 4);
        for run in case.get(4).map_or(&[][..], row).iter().map(row) {
            let (path, hit, used, small) = (text(&run[0]), num(&run[1]) == 1, num(&run[2]), num(&run[3]));
            report.check((pattern, path), spend(pattern, path, AMPLE), (hit, AMPLE - used));
            report.check((pattern, path, "ruled out"), cannot_match(pattern, path) && (hit || used > 0), false);
            report.check((pattern, path, small), spend(pattern, path, small), (num(&run[4]) == 1, num(&run[5])));
            report.check((pattern, path, "no budget"), get_glob_matcher(pattern).unwrap().test(path, None), hit);
        }
    }
}

#[test]
fn long_paths_stop_at_the_same_limits() {
    let golden = golden("glob");
    let mut report = Report::default();
    for case in list(&golden, "long").iter().map(row) {
        let pattern = text(&case[0]);
        let part = |part: &Json| text(&row(part)[0]).repeat(num(&row(part)[1]) as usize);
        let path: String = row(&case[1]).iter().map(part).collect();
        report.check((pattern, path.len()), spend(pattern, &path, AMPLE), (num(&case[2]) == 1, num(&case[3])));
        report.check((pattern, "less"), spend(pattern, &path, 150_000), (num(&case[4]) == 1, num(&case[5])));
    }
}

#[test]
fn any_text_is_told_a_glob_as_picomatch_does() {
    let mut report = Report::default();
    for case in list(&golden("glob"), "scans").iter().map(row) {
        report.check(text(&case[0]), is_glob(text(&case[0])), num(&case[1]) == 1);
    }
}

#[test]
fn unsafe_globs_are_reported() {
    let mut report = Report::default();
    for case in list(&golden("glob"), "findings").iter().map(row) {
        let kind = TriggerKind::ALL.into_iter().find(|kind| kind.name() == text(&case[1])).unwrap();
        let finding = unsafe_glob_finding("t-1", &Trigger { kind, pattern: text(&case[0]).to_string() });
        if let Some(finding) = &finding {
            assert!(finding.is_error() && finding.code == "UNSAFE_GLOB_PATTERN");
            assert_eq!(finding.trigger_id.as_deref(), Some("t-1"));
        }
        report.check(&case[0], finding.map(|f| f.message).as_deref(), case[2].as_str());
    }
}

#[test]
fn history_decides_about_a_glob_without_a_file() {
    let mut report = Report::default();
    for case in list(&golden("glob"), "liveness").iter().map(row) {
        let history = case[1].as_arr().map(|sets| {
            let all = |at: usize| row(&sets[at]).iter().map(|path| text(path).to_string()).collect::<Vec<_>>();
            PathHistory { tracked: all(0).into_iter().collect(), removed: removed(all(1), all(2)) }
        });
        let state = match missing_glob_state(text(&case[0]), history.as_ref()) {
            MissingGlobState::Live => "live",
            MissingGlobState::Dead => "dead",
            MissingGlobState::Pending => "pending",
        };
        report.check(case, state, text(&case[2]));
    }
}

#[test]
fn many_different_globs_stay_correct() {
    for n in 0..5000 {
        let matcher = get_glob_matcher(&format!("src/{n}/*.ts")).unwrap();
        assert!(matcher.test(&format!("src/{n}/a.ts"), None) && !matcher.test("src/x/a.ts", None));
    }
}

/// Windows calls such names broken, not missing.
#[test]
fn names_that_no_windows_file_can_have_are_judged_as_globs() {
    let dir = TempDir::new();
    let stored = |pattern| project_relative_glob(pattern, &dir.path()).map_err(|e| e.code());
    assert_eq!(stored("a<b>.ts"), Ok("a<b>.ts".to_string()));
    assert_eq!(stored("a|b"), Err(Some("UNSAFE_GLOB_PATTERN")));
}

#[cfg(windows)]
#[test]
fn another_drive_is_outside_the_project() {
    let root = "C:/w/École";
    assert_eq!(normalize_recall_file(r"D:\far\x.ts", root, None), "D:/far/x.ts");
    assert_eq!(normalize_recall_file("x.ts", root, Some("D:/far")), "x.ts");
    assert_eq!(normalize_recall_file("x.ts", root, Some("c:/W/école/src")), "src/x.ts");
    assert_eq!(project_relative_glob(r"c:\W\école\*.ts", root), Ok("*.ts".to_string()));
    let refusal = project_relative_glob(r"D:\far\*.ts", root).unwrap_err();
    assert_eq!(refusal.code(), Some("TRIGGER_FILE_OUTSIDE_PROJECT"));
}

/// The host ran on one tree of files and links, and so does this.
mod files {
    use super::common::{Report, TempDir, golden, list, symlink, text};
    use super::{normalize_recall_file, project_relative_glob, row};
    use oncebit::js::Json;
    use oncebit::lessons::matching::normalize::real_path;
    use oncebit::sys::fs::exists;

    struct Tree {
        golden: Json,
        dir: TempDir,
    }

    impl Tree {
        /// `None` on Windows, where most users may not make the links.
        fn new() -> Option<Self> {
            if cfg!(windows) {
                return None;
            }
            let (golden, dir) = (golden("glob"), TempDir::new());
            let layout = golden.get("layout").unwrap();
            for file in list(layout, "files") {
                dir.write(text(file), "");
            }
            for case in list(layout, "links") {
                symlink(text(&row(case)[1]), dir.join(text(&row(case)[0])));
            }
            Some(Self { golden, dir })
        }

        /// The text at `index`, where `<T>` stands for the place of the tree.
        fn get(&self, case: &[Json], index: usize) -> Option<String> {
            case.get(index)?.as_str().map(|text| text.replace("<T>", &self.dir.path()))
        }
    }

    #[test]
    fn touched_files_become_project_relative() {
        let Some(tree) = Tree::new() else { return };
        let mut report = Report::default();
        for case in list(&tree.golden, "normalize").iter().map(row) {
            let (file, root) = (tree.get(case, 0).unwrap(), tree.get(case, 1).unwrap());
            let got = normalize_recall_file(&file, &root, tree.get(case, 2).as_deref());
            report.check(case, Some(got), tree.get(case, 3));
        }
    }

    #[test]
    fn trigger_globs_are_stored_project_relative_or_refused() {
        let Some(tree) = Tree::new() else { return };
        let mut report = Report::default();
        for case in list(&tree.golden, "project").iter().map(row) {
            let got = project_relative_glob(&tree.get(case, 0).unwrap(), &tree.get(case, 1).unwrap());
            // A failure of the file system has a code in the host only.
            let code = tree.get(case, 3).filter(|code| code.contains('_'));
            let refusal = got.as_ref().err();
            report.check(case, refusal.filter(|e| e.is_capture_rejection()).and_then(|e| e.code()), code.as_deref());
            report.check(case, refusal.map(|e| e.message.clone()), tree.get(case, 4));
            report.check(case, got.ok(), tree.get(case, 2));
        }
    }

    #[test]
    fn real_paths_follow_links_as_node_does() {
        let Some(tree) = Tree::new() else { return };
        let mut report = Report::default();
        for case in list(&tree.golden, "reals").iter().map(row) {
            report.check(case, real_path(&tree.get(case, 0).unwrap()), tree.get(case, 1));
        }
    }

    #[test]
    fn letters_stay_as_given_where_the_file_system_ignores_case() {
        // There a path with other letters is the same path.
        if cfg!(windows) {
            return;
        }
        let dir = TempDir::new();
        dir.write("Project/src/a.ts", "");
        let (root, other) = (dir.join("Project"), dir.join("PROJECT/src/a.ts"));
        assert_eq!(real_path(&other), exists(&other).then_some(other.clone()));
        assert_eq!(normalize_recall_file(&other, &root, None), "../PROJECT/src/a.ts");
    }

    #[test]
    fn a_link_that_leads_back_to_itself_ends() {
        if cfg!(windows) {
            return;
        }
        let dir = TempDir::new();
        for file in ["far/self/x.ts", "far/sub/y.ts", "proj/z.ts"] {
            dir.write(file, "");
        }
        symlink("far/sub", dir.join("sub"));
        symlink("sub/../self", dir.join("self"));
        let file = dir.join("self/x.ts");
        assert!(exists(&file), "the system finds far/self");
        assert_eq!(real_path(&file), None);
        assert_eq!(normalize_recall_file(&file, &dir.join("proj"), None), "../self/x.ts");
    }

    #[test]
    fn a_very_deep_path_is_read_without_a_crash() {
        let dir = TempDir::new();
        let deep = "a/".repeat(200_000) + "x.ts";
        assert_eq!(normalize_recall_file(&dir.join(&deep), &dir.join("proj"), None), format!("../{deep}"));
        assert_eq!(normalize_recall_file(&deep, &dir.path(), Some(&dir.join("proj"))), format!("proj/{deep}"));
    }

    #[test]
    fn a_zero_byte_is_refused_as_unsafe() {
        let error = project_relative_glob("src/a\0.ts", &TempDir::new().path()).unwrap_err();
        assert_eq!(error.code(), Some("UNSAFE_GLOB_PATTERN"));
        assert!(error.message.starts_with("--file \"src/a\\u0000.ts\" is outside the safe glob subset: quotes and"));
    }
}
