//! Setting up lessons in a project, against AgentsMesh.
mod common;

use common::{Report, TempDir, field, golden, list, text};
use oncebit::lessons::graph::place::Place;
use oncebit::lessons::init::contract::append_paragraph;
use oncebit::lessons::init::{FileChange, Tools, init_lessons};

const START: &str = "<!-- agentsmesh:lessons-contract:start -->";
const END: &str = "<!-- agentsmesh:lessons-contract:end -->";

/// Both programs keep the rule in their own words.
fn own_words(text: &str) -> String {
    ["agentsmesh lessons ", "oncebit lessons "].iter().fold(text.to_string(), |text, name| text.replace(name, "oncebit "))
}

#[test]
fn the_rule_comes_to_the_top_of_a_root_rule_and_copies_go() {
    let golden = golden("init");
    let texts = golden.get("texts").unwrap();
    let rule = field(texts, "rule").unwrap().to_string();
    let expand = |short: &str, rule: &str| {
        let old = list(texts, "oldRules").iter().enumerate();
        let long = short.replace("<block>", "<start>\n<rule>\n<end>").replace("<rule>", rule).replace("<start>", START).replace("<end>", END);
        old.fold(long, |long, (i, old)| long.replace(&format!("<old {}>", i + 1), text(old)))
    };
    let mut report = Report::default();
    for case in list(&golden, "rules") {
        let [before, after] = case.as_arr().unwrap() else { panic!("{case:?}") };
        for rule in [rule.replace("oncebit ", "agentsmesh lessons "), rule.clone()] {
            let before = expand(text(before), &rule);
            let got = append_paragraph(&before, Place::AgentsMesh);
            report.check(&before, own_words(&got), own_words(&expand(text(after), &rule)));
            // The program's own block is there word for word, and a second run changes nothing.
            report.check(&before, got.contains(&expand("<block>", &self::text(texts.get("rule").unwrap()))), true);
        }
    }
}

/// Git for Windows writes files like this with `core.autocrlf`.
#[test]
fn a_checkout_with_the_line_ends_of_windows_stays_as_it_is() {
    let dir = TempDir::of_agentsmesh();
    dir.write(".agentsmesh/rules/_root.md", "---\nroot: true\n---\n\n# Rules\n\nText.\n");
    init_lessons(&dir.path(), None).unwrap();
    let files = [".agentsmesh/rules/_root.md", ".agentsmesh/skills/lessons/SKILL.md", ".agentsmesh/hooks.yaml", ".gitignore", ".gitattributes"];
    let checked_out = files.map(|name| dir.read(name).replace('\n', "\r\n"));
    for (name, text) in files.iter().zip(&checked_out) {
        dir.write(name, text);
    }
    let again = init_lessons(&dir.path(), None).unwrap();
    assert_eq!(files.map(|name| dir.read(name)), checked_out);
    assert_eq!(again.files(FileChange::Kept).count(), again.files.len());
    let Tools::AgentsMesh(host) = &again.tools else { panic!("{again:?}") };
    assert!(!host.root_rule_updated && !again.gitignore_updated && !again.gitattributes_updated);
}

/// The message must not blame a link.
#[test]
fn a_file_where_a_folder_belongs_is_named_as_such() {
    let dir = TempDir::of_agentsmesh();
    dir.write(".agentsmesh/skills", "a file");
    let said = init_lessons(&dir.path(), None).unwrap_err().message;
    assert!(said.contains(".agentsmesh/skills") && !said.contains("through a link"), "{said}");
}

#[test]
fn the_manual_for_agents_is_the_one_of_agentsmesh_in_our_words() {
    let ours = std::fs::read_to_string("src/lessons/init/SKILL.md").unwrap().replace("\r\n", "\n");
    assert_eq!(field(golden("init").get("texts").unwrap(), "skill"), Some(ours.as_str()));
}
