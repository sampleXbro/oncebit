//! All commands with their options.
use super::spec::{Command, Group, Opt, hidden, switch, value};

const fn command(name: &'static str, group: Group, about: &'static str, options: &'static [Opt]) -> Command {
    Command { name, old: "", group, args: &[], about, options, example: "" }
}

impl Command {
    const fn args(self, args: &'static [&'static str]) -> Self {
        Self { args, ..self }
    }

    const fn example(self, example: &'static str) -> Self {
        Self { example, ..self }
    }

    const fn old(self, old: &'static str) -> Self {
        Self { old, ..self }
    }
}

pub const COMMANDS: &[Command] = &[
    command("init", Group::SetUp, "Set up Oncebit in this project and connect your agents", &[
        value('a', "agent", "<name>", "Connect this agent: claude, codex, cursor, gemini, copilot, or none (repeat; default: those the project uses)").many(),
        hidden("lessons", ""),
        hidden("yes", ""),
        hidden("targets", "<csv>"),
        hidden("all-targets", ""),
        hidden("global", ""),
    ])
    .example("oncebit init --agent claude --agent codex"),
    command("mcp", Group::SetUp, "Start the MCP server on standard input and output", &[
        value('r', "root", "<path>", "The folder of the project (default: the current folder, else CLAUDE_PROJECT_DIR when that has a project)"),
    ]),
    command("query", Group::Daily, "Show the rules for a file, a command or a task", &[
        value('f', "file", "<path>", "A file that you are about to edit (repeat for several)").many(),
        value('c', "cmd", "<command>", "A shell command that you are about to run").old(&["command"]),
        value('k', "keyword", "<text>", "Words of your task"),
        switch('A', "always", "Add the rules that belong to every task"),
        value('n', "limit", "<n>", "Show at most this many rules (default 10)").old(&["top"]),
        value('m', "max-tokens", "<n>", "Show rules of at most this many tokens (default 1200)"),
        switch('a', "all", "Show every match, without a limit"),
        value('s', "session", "<id>|auto", "Leave out what this session has seen; auto finds the session of your agent"),
        switch('D', "no-dedup", "Show the rules again that this session has seen"),
        switch('i', "ids", "Print the id in front of each rule"),
        value('F', "format", "plain|md|json", "The form of the answer (default plain)"),
    ])
    .example("oncebit query --file src/app/page.tsx --cmd \"git commit -m wip\""),
    command("add", Group::Daily, "Save a rule, with what brings it back", &[
        value('t', "topic", "<id>", "The topic of the rule (required)"),
        value('S', "topic-summary", "<text>", "One line about the topic; this makes a new topic"),
        value('f', "file", "<glob>", "Show the rule when a matching file is edited (repeat)").many().old(&["trigger-file"]),
        value('c', "cmd", "<regex>", "Show it when a matching command runs (repeat)").many().old(&["trigger-cmd"]),
        value('k', "keyword", "<text>", "Show it when the task or an error holds these words (repeat)").many().old(&["trigger-kw"]),
        switch('A', "always", "Show it with every task; it needs no trigger then"),
        value('w', "why", "<text>", "Why the rule matters").old(&["rationale"]),
        value('e', "evidence", "<ref>", "Where the rule comes from, such as commit:abc1234 (repeat)").many(),
        value('r', "rule", "<text>", "The rule, in place of the first argument"),
        hidden("new-topic", ""),
        hidden("scope", "always"),
    ])
    .args(&["\"<rule>\""])
    .example("oncebit add \"Run tsc --noEmit before committing type changes\" --topic build --file \"src/build/*.ts\" --evidence commit:abc1234"),
    command("list", Group::Look, "All rules, the oldest first", &[]).old("journal"),
    command("topics", Group::Look, "All topics with their summary", &[]),
    command("show", Group::Look, "One topic with its rules, or one rule with its triggers", &[])
        .args(&["<topic|rule-id>"]).example("oncebit show build"),
    command("stats", Group::Look, "What recall costs, and which rules help (needs \"telemetry\": true in config.json)", &[]),
    command("validate", Group::TidyUp, "Check all rules, and name files that moved or are gone", &[]),
    command("prune", Group::TidyUp, "Find dead and surplus triggers", &[
        switch('a', "apply", "Remove them (without this it only tells)"),
        value('c', "cap", "<n>", "Allow this many triggers for each rule"),
    ])
    .example("oncebit prune --apply"),
    command("deprecate", Group::TidyUp, "Retire a rule", &[
        value('b', "superseded-by", "<id>", "The rule that takes its place"),
    ])
    .args(&["<id>"]).example("oncebit deprecate build-old-rule --superseded-by build-new-rule"),
    command("merge", Group::TidyUp, "Join two rules into the second one", &[])
        .args(&["<duplicate-id>", "<keeper-id>"]).example("oncebit merge build-duplicate build-canonical"),
    command("untrigger", Group::TidyUp, "Remove one trigger from a rule", &[])
        .args(&["<rule-id>", "<trigger-id>"]).example("oncebit untrigger build-old-rule t-kw-8bdcf7aa"),
    command("resolve", Group::TidyUp, "Repair a Git conflict in the rules: both sides stay", &[]),
    command("import", Group::TidyUp, "Bring in an old index.yaml store", &[
        switch('m', "merge", "Add its rules to those that are here"),
        switch('f', "force", "Replace the rules that are here"),
        value('d', "migrated-at", "<date>", "The date of the imported rules (default: today)"),
    ])
    .old("import-md").example("oncebit import --merge"),
    command("strip-markers", Group::TidyUp, "Remove old marks from the texts of the rules", &[
        switch('n', "dry-run", "Only tell what would change"),
    ])
    .example("oncebit strip-markers --dry-run"),
    command("index", Group::Advanced, "Exact links from files, functions and failed checks to rules", &[]).args(&["<command>"]),
    command("hook", Group::Advanced, "Answer an agent hook: JSON in, JSON out (agents call this)", &[]),
    command("merge-driver", Group::Advanced, "Merge two versions of the rules (Git calls this)", &[])
        .args(&["<base>", "<ours>", "<theirs>", "[path]"]),
];

const STORE: Opt = value('d', "db", "<file>", "A store of its own (default: lessons.oncebit of this checkout)");
const PROJECT: Opt = switch('p', "project", "Read the rules and links of this project, change nothing").old(&["agentsmesh"]);
const FILE: Opt = value('f', "file", "<path>", "A file (repeat)").many();
const SYMBOL: Opt = value('s', "symbol", "<name>", "A function or class in the --file before it").many();
const CHECK: Opt = value('c', "check", "<id>", "A failed check, such as a test (repeat)").many();

/// The commands behind `oncebit index`. Each one was a command of its own before.
pub const INDEX: &[Command] = &[
    command("index add", Group::Advanced, "Save a rule for exact targets", &[
        value('i', "id", "<id>", "The id of the rule (required)"),
        value('r', "rule", "<text>", "The rule (required)"),
        value('e', "evidence", "<ref>", "Where the rule comes from (required)"),
        FILE, SYMBOL, CHECK, STORE,
    ])
    .old("teach").example("oncebit index add --id total --file src/total.ts --symbol total --rule \"Round after the sum\" --evidence pr-12"),
    command("index query", Group::Advanced, "The rules for exact targets, as JSON", &[
        FILE, SYMBOL, CHECK,
        value('n', "limit", "<n>", "Show at most this many rules, 1 to 100 (default 3)"),
        STORE, PROJECT,
    ])
    .old("recall").example("oncebit index query --file src/total.ts --symbol total"),
    command("index candidates", Group::Advanced, "The ids of all rules with a reviewed link, for programs", &[FILE, SYMBOL, CHECK, PROJECT])
        .old("candidates").example("oncebit index candidates --check tests.total"),
    command("index validate", Group::Advanced, "Check the store, or the snapshot of this project", &[STORE, PROJECT]).old("validate"),
];

/// A command by its name, also behind the older word `lessons`.
pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| command.name == name || (!name.is_empty() && command.old == name))
}

/// A command behind `oncebit index`, or the older one that stood alone.
pub fn find_index(name: &str) -> Option<&'static Command> {
    INDEX.iter().find(|command| command.name.strip_prefix("index ") == Some(name) || command.old == name)
}
