//! Finds command patterns that would fire on every recall: they match the empty command or most
//! of a fixed list of unrelated ones.
use super::command::get_command_matcher;
use crate::lessons::types::WorkBudget;

pub const COMMAND_PROBE_CORPUS: [&str; 20] = [
    "git status",
    "git commit -m \"wip\"",
    "pnpm test",
    "npx vitest run src/x.test.ts",
    "ls -la",
    "cat README.md",
    "rm -rf dist",
    "mkdir -p build/out",
    "node scripts/build.js",
    "docker compose up -d",
    "curl -s https://example.com",
    "echo hello > out.txt",
    "sed -i 's/a/b/' file.txt",
    "pnpm lint --fix",
    "python3 -m pytest",
    "cargo build --release",
    "make",
    "npm install --global typescript",
    "cp a.txt b.txt",
    "grep -rn TODO src",
];

/// A pattern is broad when it matches more than this share of the list.
const BROAD_HIT_RATIO: f64 = 0.5;

/// The work for one command. No real pattern comes near it.
const PROBE_BUDGET: i64 = 100_000;

/// `false` for a pattern that cannot run: it has its own finding.
pub fn is_broad_command_pattern(pattern: &str) -> bool {
    let Some(matcher) = get_command_matcher(pattern) else { return false };
    let hits = |command: &str| matcher.test(command, &mut WorkBudget { remaining: PROBE_BUDGET });
    let count = || COMMAND_PROBE_CORPUS.iter().filter(|command| hits(command)).count();
    hits("") || count() as f64 > COMMAND_PROBE_CORPUS.len() as f64 * BROAD_HIT_RATIO
}
