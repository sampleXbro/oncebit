//! `init` never loses a byte that belongs to the user.
mod common;

use common::TempDir;
use oncebit::lessons::init::agents::{Agent, agent};
use oncebit::lessons::init::{FileChange, InitReport, init_lessons};

const BLOCK: &str = "<!-- oncebit:start -->";

fn init(dir: &TempDir, names: &[&str]) -> InitReport {
    let chosen: Vec<&Agent> = names.iter().map(|name| agent(name).unwrap()).collect();
    init_lessons(&dir.path(), Some(&chosen)).unwrap()
}

/// Read as UTF-8, each of these letters would become a question mark for good.
#[test]
fn a_text_that_is_not_utf_8_stays_as_it_is() {
    let utf_16: Vec<u8> = "\u{feff}{}\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let without_bom = utf_16[2..].to_vec();
    for (name, bytes) in [("CLAUDE.md", b"# Caf\xe9\n".to_vec()), ("CLAUDE.md", utf_16.clone()), (".claude/settings.json", utf_16), (".claude/settings.json", without_bom)] {
        let dir = TempDir::new();
        dir.write(name, "");
        std::fs::write(dir.join(name), &bytes).unwrap();
        let report = init(&dir, &["claude"]);
        assert_eq!(std::fs::read(dir.join(name)).unwrap(), bytes, "{name}");
        assert!(report.warnings.len() == 1 && report.warnings[0].contains(name) && report.warnings[0].contains("UTF-8"), "{:?}", report.warnings);
        assert_eq!(report.files(FileChange::Created).count(), 6);
    }
}

#[test]
fn a_gitignore_that_is_not_utf_8_only_gets_longer() {
    let dir = TempDir::of_agentsmesh();
    std::fs::write(dir.join(".gitignore"), b"caf\xe9/").unwrap();
    init_lessons(&dir.path(), None).unwrap();
    let bytes = std::fs::read(dir.join(".gitignore")).unwrap();
    assert!(bytes.starts_with(b"caf\xe9/\n.agentsmesh/lessons/recall-log.jsonl\n"), "{}", String::from_utf8_lossy(&bytes));
    init_lessons(&dir.path(), None).unwrap();
    assert_eq!(std::fs::read(dir.join(".gitignore")).unwrap(), bytes);
}

/// With a personal file Claude Code reads no `AGENTS.md`. A `CLAUDE.md` with the rules alone would take it away from the
/// whole team.
#[test]
fn a_personal_file_does_not_hide_the_shared_one() {
    for (agents, shared) in [(&["claude"][..], Some("# Mine\n")), (&["claude", "codex"], None)] {
        let dir = TempDir::new();
        dir.write("CLAUDE.local.md", "Mine\n");
        shared.iter().for_each(|text| drop(dir.write("AGENTS.md", text)));
        for change in [FileChange::Created, FileChange::Kept] {
            let report = init(&dir, agents);
            let of_claude: Vec<_> = report.files.iter().filter(|(path, _)| path.ends_with("/CLAUDE.md")).map(|(_, change)| *change).collect();
            assert_eq!((dir.read("CLAUDE.md").as_str(), of_claude), ("@AGENTS.md\n", vec![change]));
            assert!(dir.read("AGENTS.md").contains(BLOCK) && dir.read("CLAUDE.local.md") == "Mine\n");
        }
    }
}

/// Whoever starts it one folder too deep must not wonder where the rules are.
#[test]
fn a_folder_below_a_project_with_rules_is_named() {
    let dir = TempDir::new();
    let below = |name: &str| init_lessons(&dir.join(name), Some(&[])).unwrap().warnings;
    for name in [".git/HEAD", "one/a", "two/a"] {
        dir.write(name, "");
    }
    assert_eq!(below("one"), Vec::<String>::new());
    init(&dir, &[]);
    let said = below("two");
    assert!(said.len() == 1 && said[0].contains(".oncebit/lessons.json") && said[0].contains("oncebit init"), "{said:?}");
    // Now it is known, and a project of its own.
    assert_eq!((below("two"), below("one")), (vec![], vec![]));
    dir.write("two/three/.git", "gitdir: elsewhere");
    assert_eq!(below("two/three"), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn a_link_and_the_rights_of_a_file_stay() {
    use common::{is_root, mode, set_mode, symlink};
    let dir = TempDir::new();
    let real = dir.write("docs/agents.md", "# Mine\n");
    set_mode(&real, 0o640);
    symlink("docs/agents.md", dir.join("AGENTS.md"));
    init(&dir, &["codex"]);
    assert!(oncebit::sys::fs::is_link(&dir.join("AGENTS.md")));
    assert!(dir.read("docs/agents.md").starts_with("# Mine\n\n<!-- oncebit:start -->\n"));
    assert_eq!(mode(&real), 0o640);
    assert_eq!(oncebit::sys::fs::list_dir(&dir.join("docs")).unwrap(), ["agents.md"]);
    // Whoever locked a file wants no change.
    if !is_root() {
        dir.write("docs/agents.md", "# Mine\n");
        set_mode(&real, 0o440);
        assert!(init(&dir, &["codex"]).warnings.concat().contains("AGENTS.md"));
        assert_eq!(dir.read("docs/agents.md"), "# Mine\n");
    }
}

#[test]
fn hooks_and_rules_of_agentsmesh_that_are_not_utf_8_stop_the_setup() {
    for name in [".agentsmesh/hooks.yaml", ".agentsmesh/rules/_root.md"] {
        let dir = TempDir::of_agentsmesh();
        dir.write(name, "");
        std::fs::write(dir.join(name), b"# Caf\xe9\n").unwrap();
        let said = init_lessons(&dir.path(), None).unwrap_err().message;
        assert!(said.contains(name) && said.contains("UTF-8"), "{said}");
        assert_eq!(std::fs::read(dir.join(name)).unwrap(), b"# Caf\xe9\n");
    }
}
