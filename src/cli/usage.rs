//! The signature of every `lessons` subcommand, and the input checks that follow from it.
use super::flags::{Flag, Flags};
use crate::js::text;

pub struct Subcommand {
    pub name: &'static str,
    /// Square brackets mark what is optional, dots what may repeat.
    pub usage: &'static str,
    pub example: Option<&'static str>,
    pub summary: Option<&'static str>,
    flags: &'static [&'static str],
}

const fn sub(name: &'static str, usage: &'static str, flags: &'static [&'static str]) -> Subcommand {
    Subcommand { name, usage, example: None, summary: None, flags }
}

impl Subcommand {
    const fn example(self, text: &'static str) -> Self {
        Self { example: Some(text), ..self }
    }

    const fn summary(self, text: &'static str) -> Self {
        Self { summary: Some(text), ..self }
    }

    /// `(flag, takes a value, may repeat)` for each flag of the signature.
    fn signature(&self) -> impl Iterator<Item = (&'static str, bool, bool)> {
        let words: Vec<&str> = self.usage.split(' ').collect();
        (0..words.len()).filter_map(move |i| {
            let name = words[i].trim_start_matches('[').strip_prefix("--")?.trim_end_matches(']');
            let value = words.get(i + 1).copied().filter(|next| !words[i].ends_with(']') && !next.contains("--"));
            Some((name, value.is_some(), value.is_some_and(|value| value.ends_with("]..."))))
        })
    }

    fn takes_value(&self, flag: &str) -> bool {
        let alias = matches!((self.name, flag), ("query", "command") | ("add", "rule"));
        alias || self.signature().any(|(name, value, _)| name == flag && value)
    }

    fn may_repeat(&self, flag: &str) -> bool {
        self.signature().any(|(name, _, repeat)| name == flag && repeat)
    }

    /// How many plain arguments it takes: the placeholders before the first flag.
    fn positionals(&self) -> usize {
        let words = self.usage.split(' ').skip(3);
        words.take_while(|word| word.trim_start_matches('"').starts_with('<')).count()
    }

    pub fn usage_line(&self) -> String {
        format!("Usage: {}", self.usage)
    }
}

/// Only `query` has a session. The rule for agents writes `--session auto` there, so they add it to the other
/// subcommands too, where it can change nothing.
const IGNORED_FLAG: &str = "session";

pub const SUBCOMMANDS: [Subcommand; 14] = [
    sub(
        "query",
        "oncebit lessons query [--file <path>]... [--cmd <command>] [--keyword <text>] [--always] [--format plain|md|json] \
         [--top <n>] [--all] [--max-tokens <n>] [--session <id>|auto] [--no-dedup] [--ids]",
        &["file", "cmd", "command", "keyword", "always", "format", "top", "all", "max-tokens", "session", "no-dedup", "ids"],
    )
    .example("oncebit lessons query --file src/app/page.tsx --cmd \"git commit -m wip\""),
    sub(
        "add",
        "oncebit lessons add \"<rule>\" --topic <id> [--trigger-file <glob>]... [--trigger-cmd <regex>]... \
         [--trigger-kw <text>]... [--evidence <ref>]... [--rationale <text>] [--new-topic --topic-summary \"...\"] [--scope always]",
        &["rule", "topic", "trigger-file", "trigger-cmd", "trigger-kw", "evidence", "rationale", "new-topic", "topic-summary", "scope"],
    )
    .example(
        "oncebit lessons add \"Run tsc --noEmit before committing type changes\" --topic build \
         --trigger-file \"src/build/*.ts\" --evidence commit:abc1234",
    ),
    sub("topics", "oncebit lessons topics", &[]),
    sub("show", "oncebit lessons show <topic|lesson-id>", &[])
        .example("oncebit lessons show build")
        .summary("a topic, or one lesson by id with its triggers resolved"),
    sub("deprecate", "oncebit lessons deprecate <id> [--superseded-by <id>]", &["superseded-by"])
        .example("oncebit lessons deprecate build-old-rule --superseded-by build-new-rule"),
    sub("merge", "oncebit lessons merge <loser-id> <keeper-id>", &[])
        .example("oncebit lessons merge build-duplicate build-canonical"),
    sub("untrigger", "oncebit lessons untrigger <lesson-id> <trigger-id>", &[])
        .example("oncebit lessons untrigger build-old-rule t-kw-8bdcf7aa")
        .summary("detach a trigger; GCs it if now unused"),
    sub("strip-markers", "oncebit lessons strip-markers [--dry-run]", &["dry-run"])
        .example("oncebit lessons strip-markers --dry-run"),
    sub("journal", "oncebit lessons journal", &[]),
    sub("validate", "oncebit lessons validate", &[]),
    sub("resolve", "oncebit lessons resolve", &[])
        .summary("union both sides of a git merge conflict in lessons.json"),
    sub("stats", "oncebit lessons stats [--json]", &["json"])
        .summary("recall telemetry summary; needs \"telemetry\": true in config.json or AGENTSMESH_LESSONS_TELEMETRY=1"),
    sub("prune", "oncebit lessons prune [--apply] [--cap <n>]", &["apply", "cap"])
        .example("oncebit lessons prune --apply")
        .summary("dry-run by default; trims over-cap lessons + dead triggers"),
    sub("import-md", "oncebit lessons import-md [--merge] [--force] [--migrated-at <ISO date>]", &["merge", "force", "migrated-at"])
        .example("oncebit lessons import-md --merge"),
];

pub fn find(name: &str) -> Option<&'static Subcommand> {
    SUBCOMMANDS.iter().find(|sub| sub.name == name)
}

/// Usage and example, added to the errors of `add`.
pub fn add_hint() -> String {
    let add = &SUBCOMMANDS[1];
    format!("\n{}\nExample: {}", add.usage_line(), add.example.unwrap_or_default())
}

/// Why the input is refused: an ignored typo would silently change what is captured or recalled.
pub fn check(sub: &Subcommand, flags: &Flags, args: &[String]) -> Option<String> {
    flags.iter().find_map(|(name, value)| flag_problem(sub, name, value)).or_else(|| extra_arguments(sub, args))
}

fn flag_problem(sub: &Subcommand, name: &str, value: &Flag) -> Option<String> {
    let usage = sub.usage_line();
    if name == IGNORED_FLAG && !sub.flags.contains(&name) {
        return None;
    }
    if !sub.flags.contains(&name) && !["json", "verbose", "help"].contains(&name) {
        // `add "--no-verify is forbidden"` reads as a flag; say how to pass it.
        let joined = if sub.name == "add" { "rule" } else { "<flag>" };
        let hint = if name.chars().any(text::is_space) {
            format!(" To pass text that starts with --, join it to its flag with =, e.g. --{joined}=\"--{name}\".")
        } else {
            String::new()
        };
        return Some(format!("Unknown flag --{name} for `lessons {}`.{hint}\n{usage}", sub.name));
    }
    let missing = match value {
        Flag::On(on) => *on,
        Flag::Text(text) => text.is_empty(),
        Flag::Many(all) => all.iter().any(String::is_empty),
    };
    if sub.takes_value(name) && missing {
        return Some(format!("--{name} needs a value. To pass a value that starts with --, write --{name}=<value>.\n{usage}"));
    }
    match value {
        Flag::Many(all) if !sub.may_repeat(name) => {
            Some(format!("--{name} was given {} times; pass it once.\n{usage}", all.len()))
        }
        _ => None,
    }
}

fn extra_arguments(sub: &Subcommand, args: &[String]) -> Option<String> {
    let limit = sub.positionals();
    let extra = args.get(limit..).filter(|extra| !extra.is_empty())?.join(" ");
    let takes = match limit {
        0 => "takes no positional arguments.".to_string(),
        1 => "takes 1 positional argument; quote a multi-word value.".to_string(),
        n => format!("takes {n} positional arguments; quote a multi-word value."),
    };
    Some(format!("Unexpected extra argument(s): {extra} — `lessons {}` {takes}\n{}", sub.name, sub.usage_line()))
}
