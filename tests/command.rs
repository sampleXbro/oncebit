//! Command classes, action keys, trigger hints and the staging check against AgentsMesh.
mod common;

use common::{Report, golden, list, text};
use oncebit::js::Json;
use oncebit::lessons::command::context_key::{context_key, normalize_command};
use oncebit::lessons::command::hint::trigger_hint;
use oncebit::lessons::command::staging::may_stage_graph;
use oncebit::lessons::command::wrappers::{is_usable_program, unwrap_words};
use oncebit::lessons::command::{CommandClass, command_class};
use oncebit::sys::path::resolve;

/// The cells of a table row.
fn row(value: &Json) -> &[Json] {
    value.as_arr().unwrap()
}

fn words(value: &Json) -> Vec<&str> {
    row(value).iter().map(text).collect()
}

#[test]
fn commands_reduce_to_the_same_class_key_and_hint() {
    let golden = golden("command");
    let root = text(golden.get("root").unwrap());
    let mut report = Report::default();
    for case in list(&golden, "commands") {
        let [command, class, normal, hint, _] = row(case) else { panic!("{case:?}") };
        let command = text(command);
        let class = class.as_arr().map(|class| CommandClass {
            program: text(&class[0]).to_string(),
            subcommand: class[1].as_str().map(str::to_string),
            gapped: class[2].as_bool().unwrap(),
        });
        report.check((command, "class"), command_class(command), class);
        report.check((command, "normal"), normalize_command(command).as_str(), text(normal));
        report.check((command, "hint"), trigger_hint(None, Some(command), root).as_str(), text(hint));
    }
}

#[test]
fn the_same_commands_may_stage_the_graph() {
    let golden = golden("command");
    let places: Vec<Vec<&str>> = list(&golden, "places").iter().map(words).collect();
    let mut report = Report::default();
    for case in list(&golden, "commands") {
        let command = text(&row(case)[0]);
        let stages = places.iter().map(|place| if may_stage_graph(command, place[0], place[1]) { 'y' } else { 'n' });
        report.check(command, stages.collect::<String>().as_str(), text(&row(case)[4]));
    }
}

#[test]
fn words_before_the_program_are_skipped() {
    let golden = golden("command");
    let mut report = Report::default();
    for case in list(&golden, "words") {
        let given = words(&row(case)[0]);
        report.check(&given, unwrap_words(&given).to_vec(), words(&row(case)[1]));
    }
    for case in list(&golden, "programs") {
        let word = text(&row(case)[0]);
        report.check(word, Some(is_usable_program(word)), row(case)[1].as_bool());
    }
}

#[test]
fn files_give_the_same_key_and_hint() {
    let golden = golden("command");
    let root = text(golden.get("root").unwrap());
    let mut report = Report::default();
    for case in list(&golden, "files") {
        let [file, key, hint] = row(case) else { panic!("{case:?}") };
        let (file, full) = (text(file), resolve("C:/", text(file)));
        // On Windows two slashes at the start name a server, and no path leads there from the project.
        let key = if cfg!(windows) && full.starts_with("//") { format!("file:{full}") } else { text(key).to_string() };
        report.check((file, "key"), context_key(Some(file), Some("git push"), root), key);
        report.check((file, "hint"), trigger_hint(Some(file), Some("git push"), root).as_str(), text(hint));
    }
    for case in list(&golden, "keys") {
        let [file, command, key] = row(case) else { panic!("{case:?}") };
        report.check(case, context_key(file.as_str(), command.as_str(), root).as_str(), text(key));
    }
    report.check("no action", trigger_hint(None, None, root).as_str(), text(golden.get("none").unwrap()));
}

#[test]
fn hostile_text_never_leaves_the_quotes_of_a_hint() {
    let hidden = ["a\nb", "a\rb", "a\0b", "a\u{85}b", "a\u{2028}b", "a\u{202e}b"];
    for text in ["a'; rm -rf ~; echo '", "'", "a'$(id)", "$(id)`id`\\"].into_iter().chain(hidden) {
        for hint in [trigger_hint(Some(text), None, "/none"), trigger_hint(None, Some(text), "/none")] {
            let value = hint.split_once(" '").and_then(|(_, value)| value.strip_suffix('\'')).unwrap();
            let breaks = |c: char| c == '\'' || c.is_control() || matches!(c, '\u{2028}' | '\u{202e}');
            assert!(!value.contains(breaks), "{text:?} gives {hint:?}");
        }
    }
}

#[cfg(windows)]
#[test]
fn a_path_without_a_drive_is_on_the_drive_of_its_folder() {
    let stages = |pathspec: &str| {
        may_stage_graph(&format!("git add {pathspec}"), "C:/w/proj", "C:/w/proj/.agentsmesh/lessons/lessons.json")
    };
    assert!(stages(r"\w\proj") && stages("/w/proj/.agentsmesh") && stages("/"));
    assert!(!stages(r"\w\other"));
}

/// A matcher that goes back and tries again would never finish here.
#[test]
fn many_wildcards_in_one_path_take_no_extra_time() {
    let graph = "/w/.agentsmesh/lessons/lessons.json";
    let stages = |pathspec: &str| may_stage_graph(&format!("git add '{pathspec}'"), "/w", graph);
    assert!(!stages(&"*?".repeat(5_000)));
    assert!(!stages(&format!("{}Z", "*".repeat(5_000))));
    assert!(stages(&"*".repeat(5_000)));
}

/// Each of these was quadratic once, here or in AgentsMesh.
#[test]
fn long_commands_take_one_pass() {
    let many = |unit: &str| unit.repeat(100_000);
    for (command, class) in [
        (format!("echo a{}b", many(" ")), "echo a"),
        (format!("A=\"{}\" npm ci", many("x ")), "npm ci"),
        (format!("{}npm ci", many("A=1 ")), "npm ci"),
        (format!("{}npm ci", many("nice ")), "npm ci"),
        (format!("git {}commit", many("-x ")), "git commit"),
        (format!("git -C \"{}", many("x ")), "git"),
        (format!("{}npm ci", many("# don't\n")), "npm ci"),
    ] {
        assert_eq!(normalize_command(&command), class);
    }
}
