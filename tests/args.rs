//! How command lines are read, and which ones are refused.
use oncebit::cli::{check::problem, flags::Flag, parse::{Parsed, Target, parse}, spec::Command};
use std::collections::BTreeSet;

fn read(words: &[&str]) -> Parsed {
    parse(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>())
}

fn command(parsed: &Parsed) -> &'static Command {
    match &parsed.target {
        Target::Command(command) => command,
        Target::Unknown(name) => panic!("unknown command {name}"),
        _ => panic!("no command"),
    }
}

/// Everything that a command gets from its line.
fn meaning(words: &[&str]) -> (&'static str, Vec<(String, Flag)>, Vec<String>) {
    let parsed = read(words);
    let command = command(&parsed);
    assert_eq!(problem(&parsed, command, false), None, "{words:?}");
    (command.name, parsed.flags.iter().map(|(name, flag)| (name.to_string(), flag.clone())).collect(), parsed.args)
}

fn refusal(words: &[&str]) -> String {
    let parsed = read(words);
    problem(&parsed, command(&parsed), false).unwrap_or_else(|| panic!("{words:?} is accepted"))
}

/// Every older form, with the one that the help shows now.
const FORMS: &[(&[&str], &[&str])] = &[
    (&["lessons", "query", "--file", "a", "--cmd", "b"], &["query", "-f", "a", "-c", "b"]),
    (&["lessons", "query", "--command", "b", "--keyword", "k"], &["query", "--cmd", "b", "-k", "k"]),
    (&["lessons", "query", "--always", "--top", "3"], &["query", "-A", "--limit", "3"]),
    (&["lessons", "query", "--always", "--max-tokens", "3", "--all"], &["query", "-A", "-m", "3", "-a"]),
    (&["lessons", "query", "--always", "--session", "auto", "--no-dedup"], &["query", "-A", "-s", "auto", "-D"]),
    (&["lessons", "query", "--always", "--ids", "--format", "md", "--json"], &["query", "-A", "-i", "-F", "md", "-j"]),
    (&["lessons", "add", "R", "--topic", "t", "--trigger-file", "a", "--trigger-file", "b"], &["add", "R", "-t", "t", "-f", "a", "-f", "b"]),
    (&["lessons", "add", "R", "--topic", "t", "--trigger-cmd", "c", "--trigger-kw", "k"], &["add", "R", "-t", "t", "-c", "c", "-k", "k"]),
    (&["lessons", "add", "R", "--topic", "t", "--evidence", "e", "--rationale", "w"], &["add", "R", "-t", "t", "-e", "e", "-w", "w"]),
    (&["lessons", "add", "--rule", "R", "--topic", "t", "--topic-summary", "s"], &["add", "-r", "R", "-t", "t", "-S", "s"]),
    (&["lessons", "topics"], &["topics"]),
    (&["lessons", "show", "a"], &["show", "a"]),
    (&["lessons", "deprecate", "a", "--superseded-by", "b"], &["deprecate", "a", "-b", "b"]),
    (&["lessons", "merge", "a", "b"], &["merge", "a", "b"]),
    (&["lessons", "untrigger", "a", "b"], &["untrigger", "a", "b"]),
    (&["lessons", "strip-markers", "--dry-run"], &["strip-markers", "-n"]),
    (&["lessons", "journal"], &["list"]),
    (&["lessons", "validate"], &["validate"]),
    (&["lessons", "resolve"], &["resolve"]),
    (&["lessons", "stats", "--json"], &["stats", "-j"]),
    (&["lessons", "prune", "--apply", "--cap", "4"], &["prune", "-a", "-c", "4"]),
    (&["lessons", "import-md", "--merge", "--migrated-at", "2026-01-01"], &["import", "-m", "-d", "2026-01-01"]),
    (&["lessons", "import-md", "--force"], &["import", "-f"]),
    (&["lessons", "hook"], &["hook"]),
    (&["agentsmesh", "lessons", "hook"], &["hook"]),
    (&["lessons", "merge-driver", "a", "b", "c"], &["merge-driver", "a", "b", "c"]),
    (&["mcp", "--root", "a"], &["mcp", "-r", "a"]),
    (&["teach", "--id", "i", "--rule", "r", "--evidence", "e", "--db", "d"], &["index", "add", "-i", "i", "-r", "r", "-e", "e", "-d", "d"]),
    (&["recall", "--file", "f", "--symbol", "s", "--check", "c", "--limit", "2"], &["index", "query", "-f", "f", "-s", "s", "-c", "c", "-n", "2"]),
    (&["candidates", "--agentsmesh", "--file", "f"], &["index", "candidates", "-p", "-f", "f"]),
    (&["validate", "--agentsmesh"], &["index", "validate", "--project"]),
    (&["validate", "--db", "d"], &["index", "validate", "--db=d"]),
];

#[test]
fn every_older_form_means_what_the_new_one_means() {
    for (old, new) in FORMS {
        assert_eq!(meaning(old), meaning(new), "{old:?}");
    }
}

#[test]
fn every_command_and_option_has_a_place_in_the_table() {
    use oncebit::cli::commands::{COMMANDS, INDEX};
    let seen: BTreeSet<(&str, String)> = FORMS.iter().flat_map(|(_, new)| {
        let (name, flags, _) = meaning(new);
        flags.into_iter().map(move |(flag, _)| (name, flag)).chain([(name, String::new())])
    }).collect();
    assert_eq!(meaning(&["add", "R", "-t", "t", "-A"]).1[1].0, "always");
    for command in COMMANDS.iter().chain(INDEX).filter(|command| !["init", "index"].contains(&command.name)) {
        assert!(seen.contains(&(command.name, String::new())), "{} is missing", command.name);
    }
    for command in COMMANDS.iter().filter(|command| command.name != "init") {
        // `--scope always` became `--always`, which is another option.
        let is_new = |name: &str| (command.name, name) == ("add", "always");
        for option in command.options.iter().filter(|option| option.is_shown() && !is_new(option.long)) {
            assert!(seen.contains(&(command.name, option.long.to_string())), "{} --{} is missing", command.name, option.long);
        }
    }
}

#[test]
fn names_and_letters_are_unique_in_a_command() {
    use oncebit::cli::commands::{COMMANDS, INDEX};
    for command in COMMANDS.iter().chain(INDEX) {
        let all: Vec<_> = command.all_options().collect();
        let names: Vec<&str> = all.iter().flat_map(|option| option.old.iter().copied().chain([option.long])).collect();
        let letters: Vec<char> = all.iter().filter_map(|option| option.short).collect();
        assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len(), "{}: {names:?}", command.name);
        assert_eq!(letters.iter().collect::<BTreeSet<_>>().len(), letters.len(), "{}: {letters:?}", command.name);
        assert!(all.iter().all(|option| option.short.is_some() || !option.is_shown()), "{} has an option without a letter", command.name);
    }
}

#[test]
fn a_value_and_a_switch_can_be_written_in_every_usual_way() {
    let same = |forms: &[&[&str]]| forms.iter().for_each(|form| assert_eq!(meaning(form), meaning(forms[0]), "{form:?}"));
    same(&[&["query", "-A", "--limit", "5"], &["query", "-A", "--limit=5"], &["query", "-A", "-n5"], &["query", "-A", "-n", "5"], &["query", "-A", "-n=5"], &["query", "-An5"]]);
    same(&[&["query", "-A", "-i", "-f", "x"], &["query", "-Ai", "--file=x"], &["query", "-Aifx"], &["query", "--always=true", "--ids", "-fx"]]);
    same(&[&["--json", "topics"], &["topics", "-j"], &["topics", "--json"], &["-j", "lessons", "topics"]]);
    same(&[&["show", "a"], &["show", "--", "a"], &["lessons", "show", "a"]]);
    assert_eq!(read(&["query", "--always=false"]).flags.get("always"), Some(&Flag::On(false)));
}

#[test]
fn a_text_with_a_dash_in_front_stays_a_text() {
    let rule = "--no-verify is forbidden";
    assert_eq!(meaning(&["add", rule, "-t", "git"]).2, [rule]);
    assert_eq!(meaning(&["add", "--topic", "git", "-n is not a limit here"]).2, ["-n is not a limit here"]);
    assert_eq!(meaning(&["add", "--", "--force"]).2, ["--force"]);
    let value = |words: &[&str], name: &str| read(words).flags.get(name).cloned();
    assert_eq!(value(&["add", "R", "-w", "--force loses work"], "why"), Some(Flag::Text("--force loses work".into())));
    assert_eq!(value(&["query", "--cmd=--version"], "cmd"), Some(Flag::Text("--version".into())));
    assert_eq!(value(&["query", "-c", "-rf"], "cmd"), Some(Flag::Text("-rf".into())));
    assert_eq!(value(&["add", "R", "-w", "-force is slow"], "why"), Some(Flag::Text("-force is slow".into())));
    assert_eq!(value(&["add", "R", "-Afsrc/my file.ts"], "file"), Some(Flag::Text("src/my file.ts".into())));
    assert_eq!(meaning(&["add", "-t", "git", "-Always sign"]).2, ["-Always sign"]);
}

/// An agent that writes `--file $FILE` with an empty variable must hear of it.
#[test]
fn a_missing_value_is_never_filled_with_the_next_option() {
    let missing = "--file needs a value. To pass a value that starts with -, write --file=<value>.\nUsage: oncebit query [--file <path>]...";
    for words in [&["query", "--file"][..], &["query", "--file", "--cmd", "x"], &["query", "-f", "-c", "x"], &["query", "--file="], &["query", "--file", ""],
        &["query", "--file", "--file", "b"], &["query", "--file", "a", "--file"], &["lessons", "query", "-f"]] {
        assert!(refusal(words).starts_with(missing), "{words:?}: {}", refusal(words));
    }
    // Several letters behind one dash, or a letter with its value.
    for (words, name) in [(&["query", "-c", "-fsrc/a.ts"][..], "cmd"), (&["query", "-c", "-Ai"], "cmd"), (&["query", "--file", "-n5"], "file"),
        (&["add", "R", "-t", "t", "-w", "-Af", "src/a.ts"], "why")] {
        assert!(refusal(words).starts_with(&format!("--{name} needs a value.")), "{words:?}: {}", refusal(words));
    }
}

/// `--force=no` that means yes would delete rules.
#[test]
fn a_switch_is_on_or_off_and_nothing_else() {
    for value in ["no", "0", "off", "False", "", "yes"] {
        for words in [["import", &format!("--force={value}")], ["prune", &format!("--apply={value}")]] {
            let name = words[1].split('=').next().unwrap();
            assert_eq!(refusal(&words).lines().next(), Some(&*format!("{name} takes no value. Write {name}, or {name}=false to switch it off.")), "{words:?}");
        }
    }
    assert_eq!(read(&["prune", "--apply=true"]).flags.get("apply"), Some(&Flag::On(true)));
}

#[test]
fn a_wrong_line_is_refused_with_the_way_out() {
    let first = |words: &[&str]| refusal(words).lines().next().unwrap().to_string();
    assert_eq!(first(&["query", "--flie", "a"]), "Unknown option --flie for `oncebit query`. Did you mean --file?");
    assert_eq!(first(&["lessons", "query", "--maxtokens", "9"]), "Unknown option --maxtokens for `oncebit query`. Did you mean --max-tokens?");
    assert_eq!(first(&["add", "R", "--trigger-files", "a"]), "Unknown option --trigger-files for `oncebit add`. Did you mean --file?");
    assert_eq!(first(&["topics", "--file", "a"]), "Unknown option --file for `oncebit topics`.");
    assert_eq!(first(&["topics", "--sesion", "auto"]), "Unknown option --sesion for `oncebit topics`.");
    assert_eq!(first(&["topics", "-x"]), "Unknown option -x for `oncebit topics`.");
    assert_eq!(first(&["query", "--cmd", "a", "--command", "b"]), "--cmd was given 2 times; pass it once.");
    assert_eq!(first(&["topics", "a", "b"]), "Unexpected extra argument(s): a b — `oncebit topics` takes no arguments, only options.");
    assert_eq!(first(&["show", "a", "b"]), "Unexpected extra argument(s): b — `oncebit show` takes 1 argument; quote a value of several words.");
    assert_eq!(first(&["merge", "a", "b", "c"]), "Unexpected extra argument(s): c — `oncebit merge` takes 2 arguments; quote a value of several words.");
    assert_eq!(refusal(&["deprecate", "a", "--by", "b"]), "Unknown option --by for `oncebit deprecate`.\nUsage: oncebit deprecate <id> [--superseded-by <id>]");
}

/// Older rules for agents write `--session auto` behind every command, and AgentsMesh has `--verbose`.
#[test]
fn some_options_are_accepted_everywhere() {
    for command in [&["topics"][..], &["lessons", "show", "a"], &["add", "R", "--topic", "t"]] {
        for session in [&["--session", "auto"][..], &["--session"], &["--session", "a", "--session", "b"]] {
            meaning(&[command, &["--verbose"], session].concat());
        }
    }
    assert!(refusal(&["query", "--always", "--session"]).starts_with("--session needs a value."));
    for old in [&["--lessons"][..], &["--lessons", "--yes"], &["--targets", "claude-code,cursor"], &["--all-targets"]] {
        meaning(&[&["init"], old].concat());
    }
    meaning(&["add", "R", "--topic", "t", "--new-topic", "--topic-summary", "s", "--scope", "always"]);
}

#[test]
fn the_command_is_found_or_named() {
    let name = |words: &[&str]| match read(words).target {
        Target::Command(command) => command.name.to_string(),
        Target::Overview => "overview".into(),
        Target::IndexOverview => "index overview".into(),
        Target::Unknown(name) => format!("unknown {name}"),
    };
    for (words, want) in [
        (&[][..], "overview"), (&["--help"], "overview"), (&["help"], "overview"), (&["lessons"], "overview"), (&["lessons", "--help"], "overview"),
        (&["agentsmesh"], "overview"), (&["-h", "query"], "query"), (&["help", "query"], "query"), (&["lessons", "help", "import-md"], "import"),
        (&["index"], "index overview"), (&["help", "index"], "index overview"), (&["help", "index", "add"], "index add"),
        (&["index", "help", "add"], "index add"), (&["index", "learn"], "unknown index learn"),
        (&["learn"], "unknown learn"), (&["lessons", "teach"], "unknown teach"), (&["lessons", "validate", "--db", "x"], "validate"),
    ] {
        assert_eq!(name(words), want, "{words:?}");
    }
    assert!(read(&["lessons", "topics"]).is_old && !read(&["topics"]).is_old);
}

/// Windows PowerShell 5.1 gives `--cmd 'git commit -m "fix the bug"'` to a program as three words.
#[test]
fn windows_users_are_told_about_lost_quotes() {
    let parsed = read(&["query", "--cmd", "git commit -m fix", "the", "bug"]);
    let said = |windows| problem(&parsed, command(&parsed), windows).unwrap();
    let (first, usage) = said(false).split_once('\n').map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
    let hint = " Windows PowerShell 5.1 takes the double quotes inside a value away: leave them out, or use the tools of `oncebit mcp`.";
    assert_eq!(said(true), format!("{first}{hint}\n{usage}"));
    // An agent starts the server, and it takes only a folder.
    let server = read(&["mcp", "one"]);
    assert_eq!(problem(&server, command(&server), true), problem(&server, command(&server), false));
}
