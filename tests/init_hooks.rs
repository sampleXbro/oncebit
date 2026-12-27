//! The hooks that `init` puts into the settings of an agent, next to what the user has there.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json, to_json};
use oncebit::lessons::init::agents::{AGENTS, agent};
use oncebit::lessons::init::hooks_json::with_hooks;

/// The new text, or the old one when nothing changes.
fn put(text: &str, name: &str) -> String {
    with_hooks(text, agent(name).unwrap(), false).unwrap().unwrap_or_else(|| text.to_string())
}

fn hooks(text: &str, event: &str) -> String {
    to_json(parse_json(text).unwrap().get("hooks").unwrap().get(event).unwrap_or(&Json::Null))
}

#[test]
fn everything_outside_of_the_hooks_keeps_its_bytes() {
    let ours = to_json(parse_json(&put("", "codex")).unwrap().get("hooks").unwrap());
    for (before, start, end) in [
        ("{\n    \"b\": [1, 2,  3],\n    \"n\": 12345678901234567890\n}\n", "{\n    \"b\": [1, 2,  3],\n    \"n\": 12345678901234567890,\n    \"hooks\": {\n        \"PreToolUse\"", "\n    }\n}\n"),
        ("{\n\t\"hooks\": {},\n\t\"z\": {\"hooks\": 1}\n}", "{\n\t\"hooks\": {\n\t\t\"PreToolUse\"", "\n\t},\n\t\"z\": {\"hooks\": 1}\n}"),
        ("{ \"a\": \"}\\\"{\" }", "{ \"a\": \"}\\\"{\",\n  \"hooks\": {\n    \"PreToolUse\"", "\n  }\n}"),
        ("{}\n", "{\n  \"hooks\": {\n    \"PreToolUse\"", "\n  }\n}\n"),
        ("\u{feff}{\r\n  \"a\": 1\r\n}\r\n", "\u{feff}{\r\n  \"a\": 1,\r\n  \"hooks\": {\r\n    \"PreToolUse\"", "\r\n  }\r\n}\r\n"),
    ] {
        let after = put(before, "codex");
        assert!(after.starts_with(start) && after.ends_with(end), "{before:?}\n{after}");
        assert_eq!(to_json(parse_json(after.trim_start_matches('\u{feff}')).unwrap().get("hooks").unwrap()), ours);
        assert_eq!(after.contains("\r\n"), before.contains("\r\n"));
        assert_eq!(after.replace("\r\n", "").contains('\n'), !before.contains("\r\n"));
        assert_eq!(put(&after, "codex"), after);
    }
}

/// Each event ends with one entry of ours, and the entries of the user stay.
#[test]
fn older_entries_become_the_new_one() {
    let group = |command: &str| format!(r#"{{"hooks":[{{"type":"command","command":"{command}"}}]}}"#);
    let new = group("oncebit hook");
    let mine = group("npm run lint");
    for (before, after) in [
        (vec![], vec![new.clone()]),
        (vec![mine.clone()], vec![mine.clone(), new.clone()]),
        (vec![group("oncebit lessons hook")], vec![new.clone()]),
        (vec![group("oncebit agentsmesh lessons hook"), mine.clone()], vec![new.clone(), mine.clone()]),
        (vec![group("agentsmesh lessons hook")], vec![new.clone()]),
        (vec![group("npx --no agentsmesh lessons hook")], vec![new.clone()]),
        (vec![group("oncebit lessons hook"), mine.clone(), group("oncebit hook")], vec![new.clone(), mine.clone()]),
        // The guide tells people with a short PATH to write where the program is.
        (vec![group("/opt/homebrew/bin/oncebit hook")], vec![group("/opt/homebrew/bin/oncebit hook")]),
        (vec![group("/opt/homebrew/bin/oncebit lessons hook")], vec![group("/opt/homebrew/bin/oncebit hook")]),
        (vec![group("npx oncebit hook")], vec![group("npx oncebit hook")]),
        // Not ours.
        (vec![group("my-oncebit hook")], vec![group("my-oncebit hook"), new.clone()]),
        (vec![group("oncebit hooks")], vec![group("oncebit hooks"), new.clone()]),
    ] {
        let text = format!(r#"{{"hooks":{{"UserPromptSubmit":[{}],"Stop":[{mine}]}}}}"#, before.join(","));
        let done = put(&text, "claude");
        assert_eq!(hooks(&done, "UserPromptSubmit"), format!("[{}]", after.join(",")), "{before:?}");
        assert_eq!(hooks(&done, "Stop"), format!("[{mine}]"));
        assert_eq!(put(&done, "claude"), done);
    }
}

/// Two entries for different tools are two halves, and no copy.
#[test]
fn an_entry_goes_only_when_another_one_does_its_work() {
    const NEW: &str = "oncebit hook";
    let group = |(matcher, command): &(&str, &str)| format!(r#"{{"matcher":"{matcher}","hooks":[{{"type":"command","command":{}}}]}}"#, to_json(&Json::from(*command)));
    for (before, after) in [
        (&[("Edit", "oncebit lessons hook"), ("Bash", "oncebit lessons hook")][..], &[("Edit", NEW), ("Bash", NEW)][..]),
        (&[("Edit|Bash", NEW), ("Bash", NEW), ("Bash|Write", NEW)], &[("Edit|Bash", NEW), ("Bash|Write", NEW)]),
        (&[("", NEW), ("Bash", NEW)], &[("", NEW)]),
        (&[("*", NEW), ("", NEW)], &[("*", NEW)]),
        (&[("Bash", NEW), ("*", NEW)], &[("Bash", NEW), ("*", NEW)]),
        (&[("*", NEW), ("Edit", r#""/opt/my tools/oncebit" lessons hook"#), ("Bash", "npx agentsmesh lessons hook")], &[("*", NEW)]),
        // The line does something else, too.
        (&[("*", NEW), ("*", "cd sub && oncebit lessons hook"), ("*", "oncebit hook; ./log.sh")], &[("*", NEW), ("*", "cd sub && oncebit hook"), ("*", "oncebit hook; ./log.sh")]),
        (&[("*", "oncebit hook || true")], &[("*", "oncebit hook || true")]),
        (&[("*", "oncebit lessons hook 2>/dev/null")], &[("*", "oncebit hook 2>/dev/null")]),
    ] {
        let list = |items: &[(&str, &str)]| format!("[{}]", items.iter().map(group).collect::<Vec<_>>().join(","));
        let done = put(&format!(r#"{{"hooks":{{"PreToolUse":{}}}}}"#, list(before)), "claude");
        assert_eq!(hooks(&done, "PreToolUse"), list(after), "{before:?}");
    }
    // An entry with a condition does only a part of the work.
    let some = r#"[{"hooks":[{"type":"command","command":"oncebit hook","if":"Bash(git *)"}]},{"hooks":[{"type":"command","command":"oncebit hook"}]}]"#;
    assert_eq!(hooks(&put(&format!(r#"{{"hooks":{{"PreToolUse":{some}}}}}"#), "claude"), "PreToolUse"), some);
}

/// The guide tells people with a short PATH to write the full path. Every form keeps it.
#[test]
fn the_program_stays_where_the_user_has_it() {
    for (name, event, before, after) in [
        ("claude", "SessionStart", r#"[{"hooks":[{"type":"command","command":"C:\\Tools\\oncebit.exe","args":["lessons","hook"]}]}]"#, r#"[{"hooks":[{"type":"command","command":"C:\\Tools\\oncebit.exe","args":["hook"]}]}]"#),
        (
            "copilot",
            "sessionStart",
            r#"[{"type":"command","bash":"/opt/bin/oncebit lessons hook","powershell":"C:\\Tools\\oncebit.exe lessons hook; exit $LASTEXITCODE","timeoutSec":5}]"#,
            r#"[{"type":"command","bash":"/opt/bin/oncebit hook","powershell":"C:\\Tools\\oncebit.exe hook; exit $LASTEXITCODE","timeoutSec":5}]"#,
        ),
    ] {
        assert_eq!(hooks(&put(&format!(r#"{{"hooks":{{"{event}":{before}}}}}"#), name), event), after, "{name}");
    }
}

#[test]
fn what_the_user_chose_for_our_entry_stays() {
    let text = r#"{"hooks":{"PreToolUse":[{"matcher":"Edit","hooks":[{"type":"command","command":"oncebit lessons hook","timeout":5},{"type":"command","command":"x"}]}]}}"#;
    assert_eq!(
        hooks(&put(text, "claude"), "PreToolUse"),
        r#"[{"matcher":"Edit","hooks":[{"type":"command","command":"oncebit hook","timeout":5},{"type":"command","command":"x"}]}]"#
    );
}

/// Claude Code starts the program itself then, and a missing one cannot block an edit.
#[test]
fn on_windows_claude_code_gets_the_words_apart() {
    let claude = agent("claude").unwrap();
    let entry = r#"[{"hooks":[{"type":"command","command":"oncebit","args":["hook"]}]}]"#;
    let new = with_hooks("", claude, true).unwrap().unwrap();
    assert_eq!(hooks(&new, "UserPromptSubmit"), entry);
    // Two people of one team do not change it back and forth.
    assert_eq!(with_hooks(&new, claude, false).unwrap(), None);
    assert_eq!(with_hooks(&put("", "claude"), claude, true).unwrap(), None);
    let old = new.replace("[\n              \"hook\"", "[\n              \"lessons\", \"hook\"");
    assert_ne!(old, new);
    assert_eq!(hooks(&with_hooks(&old, claude, true).unwrap().unwrap(), "UserPromptSubmit"), entry);
}

/// In any mix of entries nothing of the user goes, each event has an entry of ours, and a second run changes nothing.
#[test]
fn no_mix_of_entries_loses_one_of_the_user() {
    let mut random = common::random::Random::new(7);
    for _ in 0..3000 {
        let mut foreign = 0;
        let mut groups = Vec::new();
        for _ in 0..random.below(5) {
            let entries: Vec<String> = (0..random.below(4)).map(|_| {
                let command = random.pick(&["oncebit hook", "oncebit lessons hook", "/a/oncebit hook", "agentsmesh lessons hook", "mine", "mine; oncebit hook", "oncebit list"]);
                foreign += usize::from(command.contains("mine") || command.contains("list"));
                format!(r#"{{"type":"command","command":"{command}"}}"#)
            }).collect();
            let matcher = random.pick(&["", "*", "Edit", "Bash", "Edit|Bash"]);
            groups.push(format!(r#"{{"matcher":"{matcher}","hooks":[{}]}}"#, entries.join(",")));
        }
        let before = format!(r#"{{"hooks":{{"PreToolUse":[{}]}}}}"#, groups.join(","));
        let after = put(&before, "claude");
        let event = hooks(&after, "PreToolUse");
        assert_eq!(event.matches("mine").count() + event.matches("oncebit list").count(), foreign, "{before}\n{event}");
        assert!(event.contains("oncebit hook") && !event.contains("lessons hook"), "{before}\n{event}");
        assert_eq!(put(&after, "claude"), after);
    }
}

#[test]
fn a_version_is_added_where_the_agent_wants_one() {
    for agent in AGENTS {
        let text = put("{}", agent.name);
        let has_version = matches!(agent.name, "cursor" | "copilot");
        assert_eq!(parse_json(&text).unwrap().get("version"), has_version.then_some(&Json::from(1.0)), "{text}");
        assert_eq!(put(&text, agent.name), text);
    }
    assert!(put("{\"version\": 2}", "cursor").contains("\"version\": 2"));
}

#[test]
fn a_file_that_cannot_be_edited_safely_is_refused() {
    for (text, why) in [
        ("{ // mine\n}", "not plain JSON"),
        ("[]", "does not hold"),
        ("{\"hooks\": []}", "`hooks`"),
        ("{\"hooks\": {\"SessionStart\": {}}}", "`SessionStart`"),
        ("{\"hooks\": {}, \"hooks\": {}}", "`hooks` twice"),
        // Only the last one would come back.
        (r#"{"hooks": {"Stop": [{"hooks": []}], "Stop": []}}"#, "`Stop` twice"),
        (r#"{"hooks": {"Stop": [{"command": "a\"}", "command" : "b"}]}}"#, "`command` twice"),
        ("{\"hooks\": {\"Stop\": [{\"command\": \"\\ud83d\"}]}}", "half of a letter"),
    ] {
        let said = with_hooks(text, agent("claude").unwrap(), false).unwrap_err();
        assert!(said.contains(why), "{text}: {said}");
    }
}

/// One bad file does not stop the others, and the user reads what to do.
#[test]
fn the_other_files_are_written_anyway() {
    let dir = TempDir::new();
    dir.write(".claude/settings.json", "{ // mine\n}");
    let chosen = [agent("claude").unwrap(), agent("cursor").unwrap()];
    let report = oncebit::lessons::init::init_lessons(&dir.path(), Some(&chosen)).unwrap();
    assert_eq!(dir.read(".claude/settings.json"), "{ // mine\n}");
    assert!(dir.read(".cursor/hooks.json").contains("oncebit hook") && dir.read("AGENTS.md").contains("oncebit query"));
    assert!(report.warnings.len() == 1 && report.warnings[0].contains(".claude/settings.json"), "{:?}", report.warnings);
}
