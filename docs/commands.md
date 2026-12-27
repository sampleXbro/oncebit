# Command reference

Every command, with a short form for each option. The [manual](lessons.md) explains when to use them. `oncebit --help` prints the list of commands, and `oncebit help query` prints one command with its options.

Good to know:

- A value follows after a space or after `=`: `--limit 5`, `--limit=5`, `-n 5`.
- An option without a `<value>` is on when it is there. `--all=false` switches it off, and any other value is refused.
- An option that says “repeat” may stand there several times: `-f src/a.ts -f src/b.ts`.
- What follows after `--` is never an option: `oncebit add --topic cli -- "--force is not enough"`.
- Commands take effect in the project of the current folder: the nearest folder with lessons, else the top folder of the Git repository.

**Exit codes.** 0: done. 1: the command failed, for example because an id does not exist. 2: an argument is missing or wrong, or the change would break the file with the rules. With `--json` the answer has the fields `success`, `command`, `error`, `code` and `data`.

## Options of every command

| Option | Meaning |
| --- | --- |
| `-j, --json` | Print the answer as JSON. |
| `-h, --help` | Print this help. |
| `-V, --version` | Print the version. |
| `--root <path>` | Work in this folder and not in the current one. |
| `--folder <path>` | The folder of the rules in the project (default .oncebit), for a host program. |
| `--as <command>` | The command that texts show in place of oncebit, for a host program. |
| `--marker <file>` | The file that marks a project which has no rules yet, for a host program. |

The last four may stand in front of the command: `oncebit --root ../other topics`. [Use Oncebit in your own program](library.md) explains them.

## Set up

### init

Set up Oncebit in this project and connect your agents.

```text
oncebit init [options]
```

```sh
oncebit init --agent claude --agent codex
```

| Option | Meaning |
| --- | --- |
| `-a, --agent <name>` | Connect this agent: claude, codex, cursor, gemini, copilot, or none (repeat; default: those the project uses). |

### mcp

Start the MCP server on standard input and output.

```text
oncebit mcp [options]
```

| Option | Meaning |
| --- | --- |
| `-r, --root <path>` | The folder of the project (default: the current folder, else CLAUDE_PROJECT_DIR when that has a project). |

## Every day

### query

Show the rules for a file, a command or a task.

```text
oncebit query [options]
```

```sh
oncebit query --file src/app/page.tsx --cmd "git commit -m wip"
```

| Option | Meaning |
| --- | --- |
| `-f, --file <path>` | A file that you are about to edit (repeat for several). |
| `-c, --cmd <command>` | A shell command that you are about to run. |
| `-k, --keyword <text>` | Words of your task. |
| `-A, --always` | Add the rules that belong to every task. |
| `-n, --limit <n>` | Show at most this many rules (default 10). |
| `-m, --max-tokens <n>` | Show rules of at most this many tokens (default 1200). |
| `-a, --all` | Show every match, without a limit. |
| `-s, --session <id>\|auto` | Leave out what this session has seen; auto finds the session of your agent. |
| `-D, --no-dedup` | Show the rules again that this session has seen. |
| `-i, --ids` | Print the id in front of each rule. |
| `-F, --format plain\|md\|json` | The form of the answer (default plain). |

### add

Save a rule, with what brings it back.

```text
oncebit add "<rule>" [options]
```

```sh
oncebit add "Run tsc --noEmit before committing type changes" --topic build --file "src/build/*.ts" --evidence commit:abc1234
```

| Option | Meaning |
| --- | --- |
| `-t, --topic <id>` | The topic of the rule (required). |
| `-S, --topic-summary <text>` | One line about the topic; this makes a new topic. |
| `-f, --file <glob>` | Show the rule when a matching file is edited (repeat). |
| `-c, --cmd <regex>` | Show it when a matching command runs (repeat). |
| `-k, --keyword <text>` | Show it when the task or an error holds these words (repeat). |
| `-A, --always` | Show it with every task; it needs no trigger then. |
| `-w, --why <text>` | Why the rule matters. |
| `-e, --evidence <ref>` | Where the rule comes from, such as commit:abc1234 (repeat). |
| `-r, --rule <text>` | The rule, in place of the first argument. |

## Look

### list

All rules, the oldest first.

```text
oncebit list
```

### topics

All topics with their summary.

```text
oncebit topics
```

### show

One topic with its rules, or one rule with its triggers.

```text
oncebit show <topic|rule-id>
```

```sh
oncebit show build
```

### status

Where the rules are, and whether they can be read.

```text
oncebit status
```

`--json` gives `state`, which is `ready`, `none` or `unreadable`, and `root`, `graph`, `lessons`, `isSetUp`, `version` and, when something is wrong, `problem`. Unreadable rules end it with 1. It starts no other program, so it is quick.

### stats

What recall costs, and which rules help (needs "telemetry": true in config.json).

```text
oncebit stats
```

## Tidy up

### validate

Check all rules, and name files that moved or are gone.

```text
oncebit validate
```

### prune

Find dead and surplus triggers.

```text
oncebit prune [options]
```

```sh
oncebit prune --apply
```

| Option | Meaning |
| --- | --- |
| `-a, --apply` | Remove them (without this it only tells). |
| `-c, --cap <n>` | Allow this many triggers for each rule. |

### deprecate

Retire a rule.

```text
oncebit deprecate <id> [options]
```

```sh
oncebit deprecate build-old-rule --superseded-by build-new-rule
```

| Option | Meaning |
| --- | --- |
| `-b, --superseded-by <id>` | The rule that takes its place. |

### merge

Join two rules into the second one.

```text
oncebit merge <duplicate-id> <keeper-id>
```

```sh
oncebit merge build-duplicate build-canonical
```

### untrigger

Remove one trigger from a rule.

```text
oncebit untrigger <rule-id> <trigger-id>
```

```sh
oncebit untrigger build-old-rule t-kw-8bdcf7aa
```

### resolve

Repair a Git conflict in the rules: both sides stay.

```text
oncebit resolve
```

### strip-markers

Remove old marks from the texts of the rules.

```text
oncebit strip-markers [options]
```

```sh
oncebit strip-markers --dry-run
```

| Option | Meaning |
| --- | --- |
| `-n, --dry-run` | Only tell what would change. |

## Advanced

### index

Exact links from files, functions and failed checks to rules.

```text
oncebit index <command>
```

### index add

Save a rule for exact targets.

```text
oncebit index add [options]
```

```sh
oncebit index add --id total --file src/total.ts --symbol total --rule "Round after the sum" --evidence pr-12
```

| Option | Meaning |
| --- | --- |
| `-i, --id <id>` | The id of the rule (required). |
| `-r, --rule <text>` | The rule (required). |
| `-e, --evidence <ref>` | Where the rule comes from (required). |
| `-f, --file <path>` | A file (repeat). |
| `-s, --symbol <name>` | A function or class in the --file before it. |
| `-c, --check <id>` | A failed check, such as a test (repeat). |
| `-d, --db <file>` | A store of its own (default: lessons.oncebit of this checkout). |

### index query

The rules for exact targets, as JSON.

```text
oncebit index query [options]
```

```sh
oncebit index query --file src/total.ts --symbol total
```

| Option | Meaning |
| --- | --- |
| `-f, --file <path>` | A file (repeat). |
| `-s, --symbol <name>` | A function or class in the --file before it. |
| `-c, --check <id>` | A failed check, such as a test (repeat). |
| `-n, --limit <n>` | Show at most this many rules, 1 to 100 (default 3). |
| `-d, --db <file>` | A store of its own (default: lessons.oncebit of this checkout). |
| `-p, --project` | Read the rules and links of this project, change nothing. |

### index candidates

The ids of all rules with a reviewed link, for programs.

```text
oncebit index candidates [options]
```

```sh
oncebit index candidates --check tests.total
```

| Option | Meaning |
| --- | --- |
| `-f, --file <path>` | A file (repeat). |
| `-s, --symbol <name>` | A function or class in the --file before it. |
| `-c, --check <id>` | A failed check, such as a test (repeat). |
| `-p, --project` | Read the rules and links of this project, change nothing. |

### index validate

Check the store, or the snapshot of this project.

```text
oncebit index validate [options]
```

| Option | Meaning |
| --- | --- |
| `-d, --db <file>` | A store of its own (default: lessons.oncebit of this checkout). |
| `-p, --project` | Read the rules and links of this project, change nothing. |

### hook

Answer an agent hook: JSON in, JSON out (agents call this).

```text
oncebit hook [options]
```

| Option | Meaning |
| --- | --- |
| `-n, --notice <text>` | One line that each agent context gets once, for a host program. |

### merge-driver

Merge two versions of the rules (Git calls this).

```text
oncebit merge-driver <base> <ours> <theirs> [path]
```

## MCP tools

`oncebit mcp` serves five tools. A field that takes a glob, a regular expression or words also takes a list of them.

| Tool | Fields |
| --- | --- |
| `lessons_query` | `file`, `command`, `keyword`, `always`, `limit`, `max_tokens`, `no_dedup`, `session`, `verbose` |
| `lessons_add` | `rule` and `topic`, with `topic_summary` for a new topic, `file`, `command`, `keyword`, `always`, `why`, `evidence` |
| `lessons_topics` | none |
| `lessons_show` | `topic`: the id of a topic or of one lesson |
| `lessons_deprecate` | `id`, `superseded_by` |

`lessons_query`, `lessons_topics` and `lessons_show` are marked as read-only for your client.

## Environment

| Variable | Meaning |
| --- | --- |
| `ONCEBIT_SESSION_ID` | The session for `--session auto` and for the MCP server. |
| `ONCEBIT_TELEMETRY` | `1` or `0`: write the log for `stats` or not, whatever `config.json` says. |
| `ONCEBIT_OUTCOME_LOG` | `1` or `0`: the same for the log of shown rules and failures. |
| `ONCEBIT_CONTEXT` | The hook sets it for the shell of Claude Code. Do not set it yourself. |

## Older forms

These forms keep working, so old notes, hooks and scripts do not break. The help does not show them.

| Older form | Today |
| --- | --- |
| `oncebit lessons <command>` | `oncebit <command>` |
| `lessons journal` | `list` |
| `query --top` | `query --limit` |
| `query --command` | `query --cmd` |
| `add --trigger-file`, `--trigger-cmd`, `--trigger-kw` | `add --file`, `--cmd`, `--keyword` |
| `add --scope always` | `add --always` |
| `add --rationale` | `add --why` |
| `add --new-topic --topic-summary` | `add --topic-summary` |
| `teach` | `index add` |
| `recall` | `index query` |
| `candidates` | `index candidates` |
| `validate --db` | `index validate --db` |
| MCP: `cmd`, `max-tokens`, `no-dedup` | `command`, `max_tokens`, `no_dedup` |
| MCP: `trigger_files`, `trigger_commands`, `trigger_keywords`, and `trigger_file`, `trigger_cmd`, `trigger_kw` | `file`, `command`, `keyword` |
| MCP: `rationale`, `scope: "always"`, `new_topic` | `why`, `always: true`, `topic_summary` alone |
