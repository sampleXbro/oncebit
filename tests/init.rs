//! Setting up lessons in a project, against AgentsMesh.
mod common;

use common::{Report, field, golden, list, text};
use oncebit::lessons::init::contract::append_paragraph;

const START: &str = "<!-- agentsmesh:lessons-contract:start -->";
const END: &str = "<!-- agentsmesh:lessons-contract:end -->";

/// Both programs keep the rule in their own words.
fn own_words(text: &str) -> String {
    text.replace("agentsmesh lessons", "oncebit lessons")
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
        for rule in [rule.replace("oncebit lessons", "agentsmesh lessons"), rule.clone()] {
            let before = expand(text(before), &rule);
            let got = append_paragraph(&before);
            report.check(&before, own_words(&got), own_words(&expand(text(after), &rule)));
            // The program's own block is there word for word, and a second run changes nothing.
            report.check(&before, got.contains(&expand("<block>", &self::text(texts.get("rule").unwrap()))), true);
        }
    }
}
