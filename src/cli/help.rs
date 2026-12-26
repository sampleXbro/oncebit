//! Help texts. The flag tables also tell the parser which flags take a value.
use super::usage::{self, SUBCOMMANDS};

pub type FlagHelp = (&'static str, &'static str);

const GLOBAL_FLAGS: &[FlagHelp] = &[
    ("--help", "Show this help output and exit"),
    ("--version", "Print CLI version and exit"),
    ("--verbose", UNUSED),
    ("--json", "Output machine-readable JSON (single envelope to stdout)"),
];

const UNUSED: &str = "Accepted as in AgentsMesh; changes nothing here";

const INIT_FLAGS: &[FlagHelp] = &[
    ("--global", "Refused as in AgentsMesh: lessons belong to one project"),
    ("--yes", UNUSED),
    ("--targets <csv>", UNUSED),
    ("--all-targets", UNUSED),
    (
        "--lessons",
        "Scaffold the lessons recall + capture subsystem under .agentsmesh/lessons/ and append the procedural rule to \
         .agentsmesh/rules/_root.md. Safe to run on an already-initialized project to retroactively add the subsystem.",
    ),
];

/// A description starts with the subcommand it belongs to.
const LESSONS_FLAGS: &[FlagHelp] = &[
    ("--file <path>", "query: project-relative path of the file about to be edited (repeat for several files)"),
    ("--cmd <command>", "query: shell command about to run"),
    ("--keyword <text>", "query: free-form task description"),
    ("--format plain|md|json", "query: output format (default plain)"),
    ("--top <n>", "query: keep the top n ranked matches (default 10)"),
    ("--all", "query: return every match (no cap)"),
    ("--max-tokens <n>", "query: cap results by cumulative rule-token cost"),
    ("--always", "query: include always-on lessons (scope: always) in the result"),
    ("--session <id>|auto", "query: suppress lessons already delivered in this session (auto derives the key)"),
    ("--no-dedup", "query: re-show lessons the session dedup would suppress"),
    ("--ids", "query: prefix each printed rule with its lesson id"),
    ("--rule \"<text>\"", "add: imperative rule (required)"),
    ("--topic <id>", "add: topic id (required, also with --new-topic)"),
    ("--trigger-file <glob>", "add: file_glob trigger (repeat the flag; value is opaque)"),
    ("--trigger-cmd <regex>", "add: command_pattern trigger, valid regex (repeat the flag)"),
    ("--trigger-kw <text>", "add: keyword trigger (repeat the flag; value is opaque)"),
    ("--evidence <ref>", "add: evidence reference (commit:SHA, lesson:id, …)"),
    ("--rationale <text>", "add: optional why-this-matters note stored on the lesson"),
    ("--new-topic --topic-summary \"...\"", "add: create a new topic"),
    ("--scope always", "add: always-on lesson delivered on every task, no trigger needed"),
    ("--superseded-by <id>", "deprecate: replacement lesson id"),
    ("--dry-run", "strip-markers: preview changes; report the count without writing"),
    ("--json", "stats: emit the recall-telemetry report as JSON instead of the text summary"),
    ("--apply", "prune: write the curation (dry-run by default)"),
    ("--cap <n>", "prune: override the per-lesson trigger cap"),
    ("--merge", "import-md: fold legacy lessons into an existing lessons.json (recover stranded)"),
    ("--force", "import-md: overwrite existing lessons.json"),
    ("--migrated-at <ISO date>", "import-md: stamp on imported lessons"),
];

/// Usage, description and flags of one of our commands.
fn command(name: &str) -> (&'static str, String, &'static [FlagHelp]) {
    match name {
        "init" => (
            "oncebit init --lessons [flags]",
            "Set up AgentsMesh lessons in this project: the graph, its settings, the lessons skill, the rule for \
             agents, the recall hooks and the Git merge driver. Run `agentsmesh generate` afterwards."
                .into(),
            INIT_FLAGS,
        ),
        "mcp" => ("oncebit mcp", "Start the oncebit MCP server (stdio)".into(), &[]),
        _ => (
            "oncebit lessons <subcommand> [args] [flags]",
            format!(
                "Query and capture lessons from .agentsmesh/lessons/lessons.json. Subcommands: {}.",
                SUBCOMMANDS.map(|sub| sub.name).join(", ")
            ),
            LESSONS_FLAGS,
        ),
    }
}

/// Whether a flag of `command` takes a value; `None` for a flag the help does not list.
pub fn takes_value(name: &str, flag: &str) -> Option<bool> {
    let own = if matches!(name, "init" | "lessons" | "mcp") { command(name).2 } else { &[] };
    let words = |(name, _): &FlagHelp| name.split(' ').collect::<Vec<_>>();
    let mut found = None;
    for words in GLOBAL_FLAGS.iter().chain(own).map(words) {
        for (i, word) in words.iter().enumerate() {
            if word.strip_prefix("--") == Some(flag) {
                found = Some(words.get(i + 1).is_some_and(|next| !next.starts_with("--")));
            }
        }
    }
    found
}

/// The flags a command accepts, with their dashes left out.
pub fn accepted_flags(name: &str) -> Vec<&'static str> {
    let flags = GLOBAL_FLAGS.iter().chain(command(name).2);
    flags.flat_map(|(name, _)| name.split(' ')).filter_map(|word| word.strip_prefix("--")).collect()
}

fn format_flags(flags: &[FlagHelp]) -> String {
    if flags.is_empty() {
        return "  (no command-specific flags)".into();
    }
    let width = flags.iter().map(|(name, _)| name.len() + 2).max().unwrap_or(0).max(18);
    flags.iter().map(|(name, text)| format!("  {name:width$}{text}")).collect::<Vec<_>>().join("\n")
}

/// The help of a command, or of one `lessons` subcommand.
pub fn command_help(name: &str, sub: Option<&str>) -> String {
    let (usage, description, flags) = command(name);
    match sub.filter(|sub| name == "lessons" && !sub.is_empty()) {
        Some(sub) => subcommand_help(sub),
        None => format!(
            "{usage}\n\n{description}\n\nCommand flags:\n{}\n\nGlobal flags:\n{}",
            format_flags(flags),
            format_flags(GLOBAL_FLAGS)
        ),
    }
}

fn subcommand_help(sub: &str) -> String {
    let own = |(name, text): &FlagHelp| Some((*name, text.strip_prefix(sub)?.strip_prefix(':')?.trim_start()));
    let flags: Vec<FlagHelp> = LESSONS_FLAGS.iter().filter_map(own).collect();
    let known = usage::find(sub);
    let usage = known.map_or_else(|| format!("oncebit lessons {sub} [flags]"), |known| known.usage.to_string());
    let example = known.and_then(|known| known.example).map_or_else(String::new, |line| format!("\n\nExample:\n  {line}"));
    format!("{usage}\n\nCommand flags:\n{}\n\nGlobal flags:\n{}{example}", format_flags(&flags), format_flags(GLOBAL_FLAGS))
}

/// The overview of all `lessons` subcommands, one line each.
pub fn lessons_overview() -> Vec<String> {
    let line = |sub: &usage::Subcommand| {
        let signature = sub.usage.strip_prefix("oncebit lessons ").unwrap_or(sub.usage);
        format!("  {signature}{}", sub.summary.map_or_else(String::new, |summary| format!("   ({summary})")))
    };
    let head = ["Usage: oncebit lessons <subcommand> [args] [flags]", "", "Subcommands:"].map(String::from);
    head.into_iter().chain(SUBCOMMANDS.iter().map(line)).collect()
}
