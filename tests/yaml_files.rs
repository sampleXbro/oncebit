//! What a setup does with hooks.yaml, the features setting and the git files, against AgentsMesh.
mod common;
use common::{Report, TempDir, golden, is_root, list, mode, set_mode, symlink, text};
use oncebit::js::{to_json, Json};
use oncebit::lessons::init::hook_hint::recall_hook_team_hint;
use oncebit::lessons::init::hook_scaffold::{wire_recall_hook, HookOutcome, RECALL_HOOK_COMMAND, TEMPLATE_HOOKS};
use oncebit::lessons::init::hooks_feature::hooks_feature_off_warning;
use oncebit::sys::fs::IoResult;
use oncebit::sys::git_files;
use oncebit::yaml::parse;

fn ensure_gitignore_entries(root: &str, entries: &[&str]) -> IoResult<bool> {
    git_files::ensure_gitignore_entries(root, ".gitignore", entries)
}

fn ensure_gitattributes_entries(root: &str, entries: &[&str]) -> IoResult<bool> {
    git_files::ensure_gitattributes_entries(root, ".gitattributes", entries)
}

const HOOKS: &str = ".agentsmesh/hooks.yaml";
const TOOLS: &str = "Edit|Write|NotebookEdit|Bash|PowerShell";
const TEAM_HINT: &str = "Lessons recall hooks call oncebit from PATH: teammates without it will not get lesson recall.";

fn hooks_file(content: &str) -> TempDir {
    let dir = TempDir::new();
    dir.write(HOOKS, content);
    dir
}

/// What a setup did, and the new value, the reason or the failure, as in the golden file.
fn wire(dir: &TempDir, template: Option<&str>) -> (&'static str, String) {
    let value = || {
        let entry = |matcher: &str| format!(r#"{{"matcher":"{matcher}","type":"command","command":"{RECALL_HOOK_COMMAND}"}}"#);
        let value = to_json(&parse(&dir.read(HOOKS)).unwrap());
        value.replace(&entry(TOOLS), "<tools>").replace(&entry("*"), "<any>")
    };
    match wire_recall_hook(&dir.path(), template) {
        Ok(HookOutcome::Created) => ("created", value()),
        Ok(HookOutcome::Wired) => ("wired", value()),
        Ok(HookOutcome::Current) => ("current", String::new()),
        Ok(HookOutcome::Skipped { reason }) => ("skipped", reason),
        Err(error) => ("failed", error.message),
    }
}

/// Set up in each file of a group and compare with AgentsMesh. Gives the text before and after.
fn wire_all(group: &str) -> Vec<(String, String)> {
    let golden = golden("yaml-files");
    let stale = text(golden.get("wording").unwrap().get("stale").unwrap());
    let mut report = Report::default();
    let mut changed = Vec::new();
    for case in list(&golden, group) {
        let [before, hint, outcome, details] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let before = text(before);
        let dir = hooks_file(before);
        let hint = match hint {
            Json::Str(command) => Some(stale.replace("{}", command)),
            hint => (hint.as_num() == Some(1.0)).then(|| TEAM_HINT.to_string()),
        };
        report.check(before, recall_hook_team_hint(&dir.path()), hint);
        report.check(before, wire(&dir, None), (text(outcome), text(details).to_string()));
        let after = dir.read(HOOKS);
        if text(outcome) == "wired" {
            report.check(before, wire(&dir, None).0, "current");
            report.check(before, recall_hook_team_hint(&dir.path()).is_some(), true);
            changed.push((before.to_string(), after.clone()));
        } else {
            report.check(before, after.as_str(), before);
        }
        report.check(before, dir.read(HOOKS), after);
    }
    changed
}

#[test]
fn wires_hooks_like_agentsmesh() {
    wire_all("hooks");
}

#[test]
fn wires_damaged_files_like_agentsmesh() {
    wire_all("damagedHooks");
}

/// `u1`, `c2`, … in the order of a text.
fn marks(text: &str) -> Vec<&str> {
    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
    words.filter(|word| word.strip_prefix(['u', 'c']).is_some_and(|rest| rest.parse::<u32>().is_ok())).collect()
}

#[test]
fn keeps_lines_and_comments_of_random_files() {
    let mut report = Report::default();
    for (before, after) in wire_all("randomHooks") {
        report.check(&before, marks(&after), marks(&before));
        // Lines with a `u` mark stay as they are.
        let is_users = |line: &&str| marks(line).iter().any(|mark| mark.starts_with('u'));
        report.check(&before, after.lines().filter(is_users).collect::<Vec<_>>(), before.lines().filter(is_users).collect());
        // A new line is an event, a field of our entry or a blank one.
        let ours = ["PreToolUse", "UserPromptSubmit", "PostToolUseFailure", "SessionStart", "matcher", "type", "command", RECALL_HOOK_COMMAND];
        let is_ours = |line: &str| line.trim().is_empty() || ours.iter().any(|word| line.contains(word));
        // The last part of a list gets a comma, and the byte-order mark may come before another line.
        let plain = |line: &str| line.trim_start_matches('\u{feff}').trim_end_matches(',').to_string();
        let old: Vec<String> = before.lines().map(plain).collect();
        let strange = after.lines().map(plain).filter(|line| !is_ours(line) && !old.contains(line));
        report.check(&before, strange.collect::<Vec<_>>(), Vec::new());
    }
}

/// Files before and after. `<tools>` and `<any>` stand for a new entry, `<command>` for its command, `<others>` for all
/// events but the first one, and `<all>` for all events.
const LAYOUTS: &[(&str, &str)] = &[
    // Comments, blank lines and the order stay.
    (
        r#"# top

PreToolUse: # on the key
  # before
  - matcher: Bash # shell only
    # inside
    command: ./a.sh
    # deep

  # - command: ./old.sh

# next
Stop:
  - command: ./s.sh

# end
"#,
        r#"# top

PreToolUse: # on the key
  # before
  - matcher: Bash # shell only
    # inside
    command: ./a.sh
    # deep

  # - command: ./old.sh
  <tools>

# next
Stop:
  - command: ./s.sh
<others>

# end
"#,
    ),
    // A comment stays behind the entry it stands behind, also in brackets, and goes with a dropped one.
    (
        r#"PreToolUse: [
  { command: ./a.sh } # why
]
Stop: [ { command: ./s.sh }, # bye
]
PostToolUse: [
  { command: ./a.sh },
  { command: agentsmesh lessons hook } # recall
]
"#,
        r#"PreToolUse: [
  { command: ./a.sh }, # why
  { matcher: Edit|Write|NotebookEdit|Bash|PowerShell, type: command, command: <command> }
]
Stop: [ { command: ./s.sh }, # bye
]
PostToolUse: [
  { command: ./a.sh }
]
<others>
"#,
    ),
    (
        r#"{
  Stop: [ { command: ./s.sh } ], # bye
  PostToolUse: [ { command: agentsmesh lessons hook } ] # recall
}
"#,
        r#"{
  Stop: [ { command: ./s.sh } ], # bye
  PreToolUse: [{ matcher: Edit|Write|NotebookEdit|Bash|PowerShell, type: command, command: <command> }],
  UserPromptSubmit: [{ matcher: "*", type: command, command: <command> }],
  PostToolUseFailure: [{ matcher: "*", type: command, command: <command> }],
  SessionStart: [{ matcher: "*", type: command, command: <command> }],
}
"#,
    ),
    // A comment on the column of the events belongs to the next event.
    (
        r#"  PreToolUse:
    - command: ./a.sh
    # deep
  # about Stop
  Stop:
    - command: ./s.sh
"#,
        r#"  PreToolUse:
    - command: ./a.sh
    # deep
    <tools>
  # about Stop
  Stop:
    - command: ./s.sh
  UserPromptSubmit:
    <any>
  PostToolUseFailure:
    <any>
  SessionStart:
    <any>
"#,
    ),
    // An old entry changes in its place, with its quotes, its other keys and its comments.
    (
        r#"PreToolUse:
  - matcher: "Edit|Write|Bash" # why
    'type': command
    command: 'agentsmesh lessons hook' # recall
    timeout: 5
  - command: ./a.sh
"#,
        r#"PreToolUse:
  - matcher: "Edit|Write|NotebookEdit|Bash|PowerShell" # why
    'type': command
    command: '<command>' # recall
    timeout: 5
  - command: ./a.sh
<others>
"#,
    ),
    (
        r#"PreToolUse:
    -   command: >-
          oncebit
          lessons hook
        # note
        timeout: 5 # seconds

    -   command: ./a.sh
"#,
        r#"PreToolUse:
    -   command: <command>
        # note
        timeout: 5 # seconds
        matcher: Edit|Write|NotebookEdit|Bash|PowerShell
        type: command

    -   command: ./a.sh
<others>
"#,
    ),
    // Doubled entries and those of PostToolUse go, comments between entries stay.
    (
        r#"PreToolUse:
  # one
  - matcher: Bash
    type: command
    command: npx agentsmesh lessons hook

  # two
  - matcher: Edit
    command: agentsmesh lessons hook # gone

  # three
  - command: ./a.sh
PostToolUse: # gone
  # four
  - command: agentsmesh lessons hook
# five
Stop: []
"#,
        r#"PreToolUse:
  # one
  - matcher: Bash
    type: command
    command: <command>

  # two

  # three
  - command: ./a.sh
  # four
# five
Stop: []
<others>
"#,
    ),
    // One blank line stays where something goes.
    (
        r#"PostToolUse:
  - command: ./a.sh

  - command: agentsmesh lessons hook

  - command: ./b.sh
"#,
        r#"PostToolUse:
  - command: ./a.sh

  - command: ./b.sh
<all>
"#,
    ),
    (
        r#"Stop: []

PostToolUse:
  - command: agentsmesh lessons hook
  - command: oncebit lessons hook

PreToolUse:
  - command: ./a.sh
"#,
        r#"Stop: []

PreToolUse:
  - command: ./a.sh
  <tools>
<others>
"#,
    ),
    // Events without entries.
    (
        r#"PreToolUse:
Stop: []
SessionStart: ~ # none yet
UserPromptSubmit: []
PostToolUseFailure: [ # nothing
]
"#,
        r#"PreToolUse:
  <tools>
Stop: []
SessionStart: # none yet
  <any>
UserPromptSubmit:
  <any>
PostToolUseFailure:  # nothing

  <any>
"#,
    ),
    (
        r#"PreToolUse: # soon
  # - command: ./a.sh

Stop: []
"#,
        r#"PreToolUse: # soon
  # - command: ./a.sh
  <tools>

Stop: []
<others>
"#,
    ),
    // Lists in brackets.
    (
        r#"PreToolUse: [{ matcher: Bash, command: ./a.sh }] # one
PostToolUse: [ {command: agentsmesh lessons hook}, {command: ./b.sh}, {command: agentsmesh lessons hook} ]
SessionStart: [
  { command: ./c.sh }, # c
  { command: agentsmesh lessons hook, }
]
"#,
        r#"PreToolUse: [{ matcher: Bash, command: ./a.sh }, { matcher: Edit|Write|NotebookEdit|Bash|PowerShell, type: command, command: <command> }] # one
PostToolUse: [ {command: ./b.sh} ]
SessionStart: [
  { command: ./c.sh }, # c
  { command: <command>, matcher: "*", type: command, }
]
UserPromptSubmit:
  <any>
PostToolUseFailure:
  <any>
"#,
    ),
    (
        r#"PostToolUse: [ { command: agentsmesh lessons hook },
  { command: ./a.sh }, { command: agentsmesh lessons hook },
  { command: ./b.sh },
  { command: agentsmesh lessons hook },
]
PreToolUse: [
  { command: npx agentsmesh lessons hook, matcher: Edit, type: command }, # one, two,
  { command: agentsmesh lessons hook }
]
"#,
        r#"PostToolUse: [
  { command: ./a.sh },
  { command: ./b.sh },
]
PreToolUse: [
  { command: <command>, matcher: Edit, type: command }, # one, two,
]
<others>
"#,
    ),
    // A JSON file stays one.
    (
        r#"{
  "PreToolUse": [
    {
      "command": "oncebit lessons hook"
    }
  ],
  "UserPromptSubmit": [],
  "PostToolUse": [
    {
      "command": "agentsmesh lessons hook"
    }
  ]
}
"#,
        r#"{
  "PreToolUse": [
    {
      "command": "<command>",
      "matcher": "Edit|Write|NotebookEdit|Bash|PowerShell",
      "type": "command"
    }
  ],
  "UserPromptSubmit": [{ "matcher": "*", "type": "command", "command": "<command>" }],
  "PostToolUseFailure": [{ "matcher": "*", "type": "command", "command": "<command>" }],
  "SessionStart": [{ "matcher": "*", "type": "command", "command": "<command>" }]
}
"#,
    ),
    (
        r#"{
  "Stop": [],
  "PreToolUse": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "UserPromptSubmit": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "PostToolUseFailure": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "SessionStart": [
    { "command": "<command>", "matcher": "", "type": "command" },
    { "command": "agentsmesh lessons hook" },
    { "command": "oncebit lessons hook" }
  ]
}"#,
        r#"{
  "Stop": [],
  "PreToolUse": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "UserPromptSubmit": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "PostToolUseFailure": [{ "command": "<command>", "matcher": "", "type": "command" }],
  "SessionStart": [
    { "command": "<command>", "matcher": "", "type": "command" }
  ]
}
"#,
    ),
    // Lists on the column of their key, Windows line ends, no line break at the end.
    ("PreToolUse:\r\n- command: ./a.sh\r\nStop:\r\n- command: ./s.sh", "PreToolUse:\r\n- command: ./a.sh\r\n<tools>\r\nStop:\r\n- command: ./s.sh\r\n<others>\r\n"),
    // Where new events go.
    ("", "<all>\n"),
    ("# only a note", "# only a note\n\n<all>\n"),
    ("---\nStop: []\n...\n", "---\nStop: []\n<all>\n...\n"),
    ("Stop:\n  - command: ./s.sh\n  # note\n", "Stop:\n  - command: ./s.sh\n  # note\n\n<all>\n"),
    ("\u{feff}Stop: []", "\u{feff}Stop: []\n<all>\n"),
    ("{}\n", "<all>\n"),
    ("--- {} # none\n", "--- # none\n<all>\n"),
    ("{\n  # none\n}\n", "\n  # none\n\n<all>\n"),
];

/// Put in what the short names of a layout stand for.
fn expand(layout: &str) -> String {
    let line_break = if layout.contains("\r\n") { "\r\n" } else { "\n" };
    let events = layout.replace("<all>", "PreToolUse:\n  <tools>\n<others>");
    let events = events.replace("<others>", "UserPromptSubmit:\n  <any>\nPostToolUseFailure:\n  <any>\nSessionStart:\n  <any>");
    let mut out = String::new();
    for line in events.lines() {
        let (indent, name) = line.split_at(line.len() - line.trim_start().len());
        let matcher = match name {
            "<tools>" => TOOLS,
            "<any>" => "\"*\"",
            _ => {
                out += &format!("{line}{line_break}");
                continue;
            }
        };
        for part in [format!("- matcher: {matcher}"), "  type: command".into(), "  command: <command>".into()] {
            out += &format!("{indent}{part}{line_break}");
        }
    }
    out.replace("<command>", RECALL_HOOK_COMMAND)
}

#[test]
fn writes_entries_in_the_style_of_the_file() {
    let mut report = Report::default();
    for (before, after) in LAYOUTS {
        let before = before.replace("<command>", RECALL_HOOK_COMMAND);
        let dir = hooks_file(&before);
        report.check(&before, wire(&dir, None).0, "wired");
        report.check(&before, dir.read(HOOKS), expand(after));
    }
}

#[test]
fn leaves_files_alone_that_it_cannot_edit_safely() {
    let old = "command: agentsmesh lessons hook";
    let cases = [
        ("Stop: &list\n  - command: ./a.sh\nPreToolUse: *list\n".to_string(), "takes the entries of PreToolUse from an alias"),
        (format!("PostToolUse:\n  - note: |+\n      text\n  - {old}\n\nStop: []\n"), "cannot be edited safely: The layout is not supported"),
        ("&all PreToolUse: []\n".into(), "cannot be edited safely: The layout is not supported"),
        (format!("PreToolUse: [{old}]\n"), "cannot be edited safely: The layout is not supported"),
        ("[a]: b\n".into(), "cannot be edited safely: A list or a map as a key is not supported"),
        ("%YAML 1.1\n---\nStop: []\n".into(), "cannot be edited safely: YAML version 1.1 is not supported at line 1, column 7"),
    ];
    let mut report = Report::default();
    for (before, reason) in cases {
        let dir = hooks_file(&before);
        report.check(&before, wire(&dir, None), ("skipped", format!("{HOOKS} {reason}")));
        report.check(&before, dir.read(HOOKS), before.clone());
    }
}

#[test]
fn makes_a_missing_file_from_the_template() {
    let golden = golden("yaml-files");
    let mut report = Report::default();
    for case in list(&golden, "templates") {
        let [template, outcome, details] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let dir = TempDir::new();
        report.check(template, wire(&dir, template.as_str()), (text(outcome), text(details).to_string()));
        report.check(template, std::path::Path::new(&dir.join(HOOKS)).exists(), text(outcome) == "created");
    }
    let wording = golden.get("wording").unwrap();
    let dir = TempDir::new();
    assert_eq!(TEMPLATE_HOOKS, text(wording.get("template").unwrap()));
    assert_eq!(wire(&dir, Some(TEMPLATE_HOOKS)).0, "created");
    assert_eq!(dir.read(HOOKS), text(wording.get("created").unwrap()));
    assert_eq!(wire(&dir, Some(TEMPLATE_HOOKS)).0, "current");
}

#[test]
fn a_file_that_cannot_be_read_or_written_is_a_failure() {
    let dir = TempDir::new();
    dir.write(&format!("{HOOKS}/x"), "");
    assert_eq!(wire(&dir, Some(TEMPLATE_HOOKS)), ("failed", "EISDIR: illegal operation on a directory, read".into()));
    assert_eq!(recall_hook_team_hint(&dir.path()), None);
    assert_eq!(recall_hook_team_hint(&dir.join("nowhere")), None);
    let failure = ensure_gitignore_entries(&dir.join(HOOKS), &["x"]).map_err(|fail| fail.message);
    assert_eq!(failure, Ok(true));
    let ignores = dir.write(".gitignore/x", "").replace("/x", "");
    let message = format!("Failed to read {ignores}: EISDIR: illegal operation on a directory, read. Ensure the file exists and is readable.");
    assert_eq!(ensure_gitignore_entries(&dir.path(), &["x"]).map_err(|fail| (fail.code, fail.message)), Err(("EISDIR", message)));
}

#[test]
fn modes_and_links_of_files() {
    use std::fs::{read_dir, symlink_metadata};
    if is_root() {
        return;
    }

    let dir = hooks_file("Stop: []\n");
    set_mode(dir.join(HOOKS), 0o444);
    assert_eq!(wire(&dir, None), ("failed", format!("EACCES: permission denied, open '{}'", dir.join(HOOKS))));

    // A link is replaced, the file behind it stays.
    dir.write("mine.txt", "linked\n");
    symlink("mine.txt", dir.join(".gitignore"));
    assert_eq!(ensure_gitignore_entries(&dir.path(), &["x"]), Ok(true));
    assert_eq!((dir.read(".gitignore"), dir.read("mine.txt")), ("linked\nx\n".into(), "linked\n".into()));
    assert!(symlink_metadata(dir.join(".gitignore")).unwrap().is_file());

    // The folder must be writable, the file need not be.
    set_mode(dir.join(".gitignore"), 0o444);
    set_mode(dir.path(), 0o555);
    let fail = ensure_gitignore_entries(&dir.path(), &["y"]).unwrap_err();
    let start = format!("Failed to write {}: EACCES: permission denied, open '", dir.join(".gitignore"));
    assert!(fail.message.starts_with(&start) && fail.message.ends_with("'. Check permissions and disk space."), "{}", fail.message);
    set_mode(dir.path(), 0o755);
    assert_eq!(ensure_gitignore_entries(&dir.path(), &["y"]), Ok(true));
    assert_ne!(mode(dir.join(".gitignore")), 0o444);
    assert_eq!(read_dir(dir.path()).unwrap().count(), 3);
}

#[test]
fn warns_about_missing_hooks_like_agentsmesh() {
    let mut report = Report::default();
    for case in list(&golden("yaml-files"), "features") {
        let [project, local, warning] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let dir = TempDir::new();
        for (name, content) in [("agentsmesh.yaml", project), ("agentsmesh.local.yaml", local)] {
            if let Some(content) = content.as_str() {
                dir.write(name, content);
            }
        }
        report.check((project, local), hooks_feature_off_warning(&dir.path()), warning.as_str().map(str::to_string));
    }
}

fn adds_lines(group: &str, add: fn(&str, &[&str]) -> IoResult<bool>) {
    let mut report = Report::default();
    for case in list(&golden("yaml-files"), group) {
        let [before, lines, after] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let lines: Vec<&str> = lines.as_arr().unwrap().iter().map(text).collect();
        let (dir, file) = (TempDir::new(), format!(".{group}"));
        if let Some(before) = before.as_str() {
            dir.write(&file, before);
        }
        report.check((before, &lines), add(&dir.path(), &lines), Ok(after.as_str().is_some()));
        if let Some(content) = after.as_str().or(before.as_str()) {
            report.check((before, &lines), dir.read(&file), content.to_string());
        }
    }
}

#[test]
fn adds_lines_to_git_files_like_agentsmesh() {
    adds_lines("gitignore", ensure_gitignore_entries);
    adds_lines("gitattributes", ensure_gitattributes_entries);
}
