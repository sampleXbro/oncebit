//! `init` in a project without AgentsMesh: it connects the agents itself and leaves alone what belongs to the user.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json};
use oncebit::lessons::init::agents::{AGENTS, Agent, agent};
use oncebit::lessons::init::{FileChange, InitReport, Tools, init_lessons};
use oncebit::sys::fs;

const OWN_FILES: [&str; 4] = [".oncebit/.gitattributes", ".oncebit/.gitignore", ".oncebit/config.json", ".oncebit/lessons.json"];

fn init(dir: &TempDir, names: &[&str]) -> InitReport {
    let chosen: Vec<&Agent> = names.iter().map(|name| agent(name).unwrap()).collect();
    init_lessons(&dir.path(), Some(&chosen)).unwrap()
}

/// All files of the project with their texts, sorted by name.
fn files(dir: &TempDir) -> Vec<(String, String)> {
    let (mut found, mut folders) = (Vec::new(), vec![String::new()]);
    while let Some(folder) = folders.pop() {
        for name in fs::list_dir(&dir.join(&folder)).unwrap() {
            let name = if folder.is_empty() { name } else { format!("{folder}/{name}") };
            if fs::is_dir(&dir.join(&name)) { folders.push(name) } else { found.push((name.clone(), dir.read(&name))) }
        }
    }
    found.sort();
    found
}

fn names(dir: &TempDir) -> Vec<String> {
    files(dir).into_iter().map(|(name, _)| name).filter(|name| !OWN_FILES.contains(&&**name)).collect()
}

fn connected(report: &InitReport) -> Vec<&'static str> {
    let Tools::Agents(agents) = &report.tools else { panic!("{report:?}") };
    agents.iter().map(|agent| agent.name).collect()
}

#[test]
fn each_agent_gets_its_hooks_its_manual_and_its_instructions() {
    for (name, want) in [
        ("claude", [".claude/settings.json", ".claude/skills/oncebit/SKILL.md", "CLAUDE.md"]),
        ("codex", [".agents/skills/oncebit/SKILL.md", ".codex/hooks.json", "AGENTS.md"]),
        ("cursor", [".cursor/hooks.json", ".cursor/skills/oncebit/SKILL.md", "AGENTS.md"]),
        ("gemini", [".gemini/settings.json", ".gemini/skills/oncebit/SKILL.md", "GEMINI.md"]),
        ("copilot", [".github/hooks/oncebit.json", ".github/skills/oncebit/SKILL.md", "AGENTS.md"]),
    ] {
        let dir = TempDir::new();
        let first = init(&dir, &[name]);
        assert_eq!(names(&dir), want, "{name}");
        assert_eq!((connected(&first), &first.warnings), (vec![name], &vec![]), "{name}");
        assert_eq!(first.files(FileChange::Created).count(), 7, "{name}");
        let (manual, rule) = (dir.read(want.iter().find(|file| file.ends_with("SKILL.md")).unwrap()), dir.read(want.iter().find(|file| file.ends_with("E.md") || file.ends_with("S.md") || file.ends_with("I.md")).unwrap()));
        assert!(manual.starts_with("---\nname: oncebit\n"), "{manual}");
        assert!(rule.starts_with("<!-- oncebit:start -->\n") && rule.ends_with("\n<!-- oncebit:end -->\n"), "{rule}");
        assert!(rule.contains("Manual: `oncebit` skill."), "{rule}");
        for text in [&manual, &rule] {
            assert!(text.contains(".oncebit/lessons.json") && !text.contains("agentsmesh") && !text.contains('{'), "{text}");
        }
        // The second time everything is there already.
        let before = files(&dir);
        let second = init(&dir, &[name]);
        assert_eq!(second.files(FileChange::Kept).count(), 7, "{name}: {:?}", second.files);
        assert_eq!(files(&dir), before);
    }
}

/// The guide shows by hand what `init` writes.
#[test]
fn the_hooks_are_the_ones_of_the_guide() {
    let dir = TempDir::new();
    init(&dir, &AGENTS.map(|agent| agent.name));
    let guide = std::fs::read_to_string("docs/lessons.md").unwrap();
    let shown: Vec<Json> = guide.split("```json\n").skip(1).filter_map(|block| parse_json(block.split("```").next()?).ok()).collect();
    for agent in AGENTS {
        let written = parse_json(&dir.read(agent.hooks_file)).unwrap();
        assert!(cfg!(windows) && agent.name == "claude" || shown.contains(&written), "{}: {written:?}", agent.name);
    }
}

#[test]
fn the_agents_that_a_project_uses_are_found() {
    for (file, want) in [
        ("CLAUDE.md", &["claude"][..]),
        (".claude/settings.local.json", &["claude"]),
        (".codex/config.toml", &["codex"]),
        (".cursor/rules/a.mdc", &["cursor"]),
        (".cursorrules", &["cursor"]),
        ("GEMINI.md", &["gemini"]),
        (".gemini/settings.json", &["gemini"]),
        (".github/copilot-instructions.md", &["copilot"]),
        (".github/instructions/a.instructions.md", &["copilot"]),
        // Many agents read it, and most projects are on GitHub.
        ("AGENTS.md", &[]),
        (".github/workflows/ci.yml", &[]),
    ] {
        let dir = TempDir::new();
        dir.write(file, "{}");
        let report = init_lessons(&dir.path(), None).unwrap();
        assert_eq!(connected(&report), want, "{file}");
        if want.is_empty() {
            assert_eq!(names(&dir), [file]);
        }
    }
}

/// One text for all agents that read it, never two.
#[test]
fn the_instructions_go_where_the_agent_reads_them() {
    let gemini_reads_agents = r#"{ "context": { "fileName": ["AGENTS.md"] } }"#;
    for (agents, before, want) in [
        (&["claude", "codex"][..], &[][..], &["AGENTS.md"][..]),
        (&["claude"], &[("AGENTS.md", "# Mine\n")], &["AGENTS.md"]),
        (&["claude"], &[("AGENTS.md", "# Mine\n"), ("CLAUDE.md", "Text\n@AGENTS.md\n")], &["AGENTS.md"]),
        (&["claude"], &[("CLAUDE.md", "@./AGENTS.md\n")], &["AGENTS.md"]),
        (&["claude"], &[("AGENTS.md", "# Mine\n"), ("CLAUDE.md", "See AGENTS.md\n")], &["CLAUDE.md"]),
        (&["claude"], &[("CLAUDE.md", "```\n@AGENTS.md\n```\nor ` @AGENTS.md `\n")], &["CLAUDE.md"]),
        (&["claude"], &[("CLAUDE.local.md", "Mine\n")], &["CLAUDE.md"]),
        (&["claude"], &[(".claude/CLAUDE.md", "# Mine\n")], &[".claude/CLAUDE.md"]),
        // The path of an import starts at the folder of its file.
        (&["claude"], &[(".claude/CLAUDE.md", "@../AGENTS.md\n")], &["AGENTS.md"]),
        (&["claude"], &[(".claude/CLAUDE.md", "@AGENTS.md\n")], &[".claude/CLAUDE.md"]),
        (&["claude", "codex"], &[("CLAUDE.md", "# Mine\n")], &["AGENTS.md", "CLAUDE.md"]),
        (&["gemini", "codex"], &[], &["AGENTS.md", "GEMINI.md"]),
        (&["gemini"], &[("GEMINI.md", "@./AGENTS.md\n")], &["AGENTS.md"]),
        (&["gemini"], &[(".gemini/settings.json", gemini_reads_agents)], &["AGENTS.md"]),
        (&["gemini"], &[(".gemini/settings.json", "\u{feff}{ \"contextFileName\": \"AGENTS.md\" }")], &["AGENTS.md"]),
        (&["gemini"], &[(".gemini/settings.json", r#"{ "context": { "fileName": "CONTEXT.md" } }"#)], &["CONTEXT.md"]),
        (&["gemini"], &[(".gemini/settings.json", r#"{ "context": { "fileName": ["CONTEXT.md", "GEMINI.md"] } }"#)], &["GEMINI.md"]),
        (&["gemini"], &[(".gemini/settings.json", r#"{ "context": { "fileName": "../CONTEXT.md" } }"#)], &["GEMINI.md"]),
        // The way of the first versions.
        (&["claude"], &[("CLAUDE.md", "@.agentsmesh/rules/_root.md\n"), (".agentsmesh/rules/_root.md", "# R\n")], &[".agentsmesh/rules/_root.md"]),
    ] {
        let dir = TempDir::new();
        before.iter().for_each(|(name, text)| drop(dir.write(name, text)));
        init(&dir, agents);
        let with_block: Vec<String> = files(&dir).into_iter().filter(|(_, text)| text.contains("<!-- oncebit:start -->")).map(|(name, _)| name).collect();
        assert_eq!(with_block, want, "{agents:?} {before:?}");
        for (name, text) in before.iter().filter(|(name, _)| name.ends_with(".md")) {
            assert!(dir.read(name).starts_with(text.trim_end()), "{name}: {}", dir.read(name));
        }
    }
}

#[test]
fn a_block_that_moved_to_another_file_leaves_the_first_one() {
    let dir = TempDir::new();
    dir.write("CLAUDE.md", "# Mine\n");
    init(&dir, &["claude"]);
    let own = dir.read("CLAUDE.md");
    dir.write("CLAUDE.md", &own.replace("# Mine\n", "# Mine\n\n@AGENTS.md\n"));
    init(&dir, &["claude", "codex"]);
    assert_eq!(dir.read("CLAUDE.md"), "# Mine\n\n@AGENTS.md\n");
    assert!(dir.read("AGENTS.md").contains("oncebit query"));
}

#[test]
fn the_text_of_the_user_stays_around_the_block() {
    const NEW: &str = "<!-- oncebit:start -->";
    for (before, after) in [
        ("# Mine\n\nText.", "# Mine\n\nText.\n\n<block>\n"),
        ("# Mine\n\n\n", "# Mine\n\n<block>\n"),
        ("a\n<!-- oncebit:start -->\nold\n<!-- oncebit:end -->\nb\n", "a\n<block>\nb\n"),
        ("a\n\n<!-- agentsmesh:lessons-contract:start -->\nold\n<!-- agentsmesh:lessons-contract:end -->\n\nb", "a\n\n<block>\n\nb"),
        ("a\r\nb\r\n", "a\r\nb\r\n\r\n<block>\r\n"),
        // A sentence about the marks is no block.
        ("Between <!-- oncebit:start --> and <!-- oncebit:end --> nothing is yours.\n", "Between <!-- oncebit:start --> and <!-- oncebit:end --> nothing is yours.\n\n<block>\n"),
    ] {
        let dir = TempDir::new();
        init(&dir, &["codex"]);
        let block = dir.read("AGENTS.md").trim_end().to_string();
        dir.write("AGENTS.md", before);
        init(&dir, &["codex"]);
        let block = if before.contains('\r') { block.replace('\n', "\r\n") } else { block };
        assert_eq!(dir.read("AGENTS.md"), after.replace("<block>", &block));
        assert_eq!(init(&dir, &["codex"]).files(FileChange::Updated).count(), 0);
    }
    // Nobody can tell which lines are ours here.
    for text in [format!("a\n{NEW}\nb\n"), format!("a\n<!-- oncebit:end -->\n{NEW}\n"), format!("{NEW}\n{NEW}\n<!-- oncebit:end -->")] {
        let dir = TempDir::new();
        dir.write("AGENTS.md", &text);
        let report = init(&dir, &["codex"]);
        assert_eq!(dir.read("AGENTS.md"), text);
        assert!(report.warnings.len() == 1 && report.warnings[0].contains("AGENTS.md"), "{:?}", report.warnings);
    }
}
