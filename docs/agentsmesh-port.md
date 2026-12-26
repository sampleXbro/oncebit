# The AgentsMesh lessons port

Oncebit holds a complete port of the lessons feature of AgentsMesh **0.44.0** (at `d445fe40`, one commit after the release): the same graph file, commands, hooks and MCP tools, written in Rust with the standard library only. This page is for contributors. It says where each part of the host lives here, where we differ on purpose, and how to prove that both programs still agree.

**The host is the specification.** Same ids, same order, same texts, same exit codes, same file bytes. A result that looks odd in AgentsMesh is odd here too, unless it is listed under [Intended differences](#intended-differences). To change behavior, change it in both programs or add a dated decision.

**Newer than 0.44.0.** The port follows four changes of AgentsMesh that have no release yet. The first is the choice of rules ([decision 14](decisions.md)): the rule that names the file comes first, a warning names the best rules, the files of a patch take turns by path, a failed patch counts for the file that its error names, and tokens are masked in the outcome log. Without a session ID a warning takes no places from the rules below it. The recall log gets one row for each file that is looked at. The second is the names of failures ([decision 15](decisions.md)): the class of an error comes from the line that names it, and the class of a command skips flag values with spaces, and comments. The third is the session of `--session auto` and the clearer texts ([decision 16](decisions.md)). The fourth is several files in one query, `--session` in every subcommand, and a new list for each context ([decision 17](decisions.md)). With AgentsMesh 0.44.0 on one side these answers differ, and some scenarios fail. Compare with a checkout that has `src/lessons/hook-files.ts`, `src/lessons/telling-line.ts`, `src/lessons/host-session-env.ts` and `src/lessons/shell-context.ts`.

## Where things live

`src/lessons/` is a tree of modules without a command line. `src/cli/` turns arguments into calls and answers into text or JSON. `src/mcp/` is the MCP server. `src/js/`, `src/sys/` and `src/yaml/` hold what the host gets from Node.js and npm packages.

| AgentsMesh `src/lessons/…` | Oncebit `src/lessons/…` |
| --- | --- |
| graph-schema, graph-store, mutate, graph-problem | `graph/{model,schema,text,store,mutate,problem}.rs` |
| paths, project-root, lessons-dir-guard, lessons-lock, leftovers | `graph/{paths,root,dir_guard,lock,leftovers}.rs`, `sys/lock/` |
| query, action-match, regex-safety, command-pattern-breadth, keyword-match, keyword-signal, normalize-query-file | `matching/` |
| regex-linear/* | `linear/` |
| glob-*, file-glob-liveness, trigger-file-glob, the glob test of picomatch | `glob/` |
| command-class, command-wrappers, context-key, git-staging-command, capture-trigger-hint | `command/` |
| ranking-text, rule-line, rule-key, diff-terms, error-class, telling-line, secret-words, failure-text, conflict-markers, patch-paths | `text/` |
| ranking, ranking-signals, lexical-retrieval | `ranking/` |
| recall, recall-core, recall-always, recall-config, recall-telemetry | `recall/` |
| graph-snapshot | `hook/project.rs` |
| add, add-helpers, add-gates, capture, capture-guardrails, capture-near-duplicate, trigger-effectiveness, prune, auto-prune | `capture/` |
| deprecate, merge, untrigger, retire-lineage, strip-markers | `curate/` |
| validate, validate-* | `validate/` |
| merge-graph, merge-lesson, merge-sides, merge-stages, textual-merge, resolve-conflict, merge-driver-setup | `union/` |
| import-legacy*, auto-migrate | `legacy/` |
| jsonl-log, telemetry, capture-telemetry, outcome-log, effectiveness, log-record-guards | `logs/` |
| stats, stats-* | `stats/` |
| seen-store, seen-cache, session-window, host-session-env, shell-context, cmd-fastpath | `session/` |
| hook, hook-*, exact-triggers, capture-nudge, recurrence-gate, recurrence-coverage | `hook/` |
| init, skill, recall-hook-scaffold, recall-hook-hint, hooks-feature, runtime-ignores, the managed rule block | `init/` |
| git-operation, git-path-history, project-files | `git/` |

Three pieces replace what JavaScript gives the host for free:

- **`src/js/`** — JSON with the key order, number format and error texts of Node.js, string lengths in UTF-16 units, SHA-1, dates, and a small regular expression engine for the patterns written in our own code. Never give it a pattern from a graph: those go to `lessons::linear`, which cannot be slowed down by a hostile pattern.
- **`src/yaml/`** — reads YAML for the old store and edits `hooks.yaml` without touching what the user wrote.
- **`src/js/unicode.txt`** — tables written by [tools/unicode-gen.mjs](../tools/unicode-gen.mjs) from the Unicode version of Node.js 24.

## Intended differences

| Topic | AgentsMesh | Oncebit | Why |
| --- | --- | --- | --- |
| Name in texts | `agentsmesh lessons …` | `oncebit lessons …` | The text must name the program that runs. `agentsmesh generate`, `agentsmesh.yaml`, `.agentsmesh/` and the `AGENTSMESH_*` variables keep their names. |
| Start of the program | PATH or `npx` | PATH only | There is no npm package. |
| Hook entry | `agentsmesh lessons hook` | `oncebit agentsmesh lessons hook`, the same as `oncebit lessons hook` | Setup rewrites an entry of AgentsMesh in place, so each event has one recall hook. The longer form keeps `agentsmesh generate` and `lint` correct, see [decision 12](decisions.md). A later `agentsmesh init --lessons` adds its own entry again. |
| Merge driver command | `agentsmesh lessons merge-driver …` | `oncebit lessons merge-driver …` | The driver name and `.gitattributes` line stay equal. A working driver of AgentsMesh is left alone. |
| `init` without `--lessons` | creates a full project | exit code 2 with a hint | Only the lessons part is ported. |
| `init --lessons` in a folder without `agentsmesh.yaml` | creates a full project first | sets up lessons only, and says that `agentsmesh init` must run before `agentsmesh generate` | Same reason. |
| `init --lessons` with `--yes`, `--targets` or `--all-targets` in a folder without `agentsmesh.yaml` | uses them for the new project | accepted, changes nothing | Same reason. In a project that exists, AgentsMesh does not look at them either. |
| `hooks.yaml` with YAML 1.1, a list or map as a key, an event that takes its entries from an alias, or a layout that cannot be edited safely | the whole file is written anew | the file stays as it is, and the output says why | A user's file must not lose anything. AgentsMesh would drop the entries behind an alias. |
| An old `index.yaml` with YAML 1.1, a list or map as a key, or the tags `!!binary`, `!!merge`, `!!omap`, `!!pairs`, `!!set` or `!!timestamp` | read | refused with the reason, nothing is changed | AgentsMesh never wrote such a file. |
| An old store whose aliases copy more than 16 MB, or whose lessons would take more than 64 MB, and an `index.yaml` or `hooks.yaml` above 2 MB | read | refused with the reason, nothing is changed | A small file must not fill the memory ([decision 13](decisions.md)). |
| An id of more than 300 characters in the graph | allowed | refused like any other mistake in the file | Same reason: many messages repeat the id. Capture makes ids of about 60 characters. |
| Many lessons with the same rule, or triggers with the same pattern | each finding names all the others | each finding names 20 of them and the number of the rest | Same reason: the messages of 10,000 twins would hold 100 million names. |
| More than 10,000 references to missing topics or triggers, or as many repeated ones | a finding for each | 10,000 findings, and one with the number of the rest. Repair such a graph by hand | Same reason. |
| A log of the lessons folder that is a link | the records go into the file behind it | nothing is logged | Git stores links, so a cloned project could make the hook write into any file of the user. |
| `init --lessons` has to write a file, but a link leads it out of the Git checkout, or into its `.git` folder | writes there; `.gitignore` and `.gitattributes` become copies of the file behind the link | refuses to write that file | Same reason. Links to other files of the checkout are allowed, so the projects of one repository can share their rules. The lessons folder itself must lie in the project, as in AgentsMesh. |
| A file of the project that is a link to a device or a pipe | read, maybe for ever | refused as "not a regular file" | Same reason. |
| An old `index.yaml` that is a link out of the lessons folder | read | refused, nothing is changed | An error message would show a part of the file behind the link. |
| The hint of `init --lessons` for teammates without the program | only next to a `package.json`, and tells how to add a package | in every project, and says that they get no recall without it | There is no npm package. |
| MCP server | about 50 tools, and the resources of the project | the five lessons tools, no resources | Only the lessons part is ported. The server is called `oncebit-mcp`. |
| Half of a Unicode pair (`"\ud83d"`) | kept | read as U+FFFD; a graph that holds one is not written | Rust text cannot hold it. Refusing is better than damaging the file. |
| A time without a zone in the graph or a log (`2026-12-24T10:00:00`) | local time | UTC | The standard library does not know the local zone. Both programs write the zone, so this needs a file edited by hand. |
| A time in another form than ISO 8601 (`24 Dec 2026`) | read | no time | JavaScript guesses many forms. Neither program writes them. |
| Error text for a graph that does not fit the schema, in the library | the raw list of issues as JSON | `path: message` for the first 100 issues | No command shows either: both print the shared diagnosis first. |
| `--verbose` | a failure prints the JavaScript stack | accepted, changes nothing | There is no such stack. |
| The reader of the output closes early (`… \| head -1`) | crashes with `write EPIPE`, exit code 1 | ends quietly, exit code 0 | Nothing went wrong. |
| Names of JavaScript objects, such as `show constructor` | may find a built-in | not found | Not a behavior anyone wants. |
| Lock of a program that is stopped with Ctrl-C | removed by a signal handler | stays, and the next program takes it over at once, because its process is gone | The standard library has no signal handlers. |
| Whether the holder of a lock still runs | asked with a signal | read from `/proc`, `ps`, `kill -0` or `tasklist`; no answer counts as running | Our code has no `unsafe`. |
| macOS reports `EINVAL` while a lock is taken, because its folder vanished in that moment | the command fails | the lock is tried again | Nothing is wrong with the project. |

## What stays in AgentsMesh

Some commands of AgentsMesh look at the lessons files too. They are not part of this port, and they work with the files Oncebit writes:

| AgentsMesh command | What it does with lessons |
| --- | --- |
| `lint` | Shows the findings of `lessons validate`, and warns when the lessons block is missing in `.agentsmesh/rules/_root.md`. |
| `generate` | Turns `hooks.yaml`, the rule block and the skill into the files of each agent. Reports an unreadable graph, a missing `hooks` feature and a merge driver that is not set up. |
| `check` | Fails when the graph cannot be read. |
| `import` | Writes the lessons files again when the project has a graph. |
| `plugins/agentsmesh-lessons` | The Claude Code plugin with the hooks and tools of AgentsMesh itself. |

So Oncebit is enough to capture, recall, merge and serve lessons. AgentsMesh is still the tool that spreads the hooks and rules to the agents.

## How the comparison works

**Golden tests.** `tests/golden/export/<area>.mts` runs the host's own functions on many inputs and writes `tests/golden/<area>.json`. `tests/<area>.rs` runs ours on the same inputs. The files in the repository hold the hand-written cases and a small random round, so `cargo test` needs neither Node.js nor AgentsMesh. The outputs of common tools for `error-class` come from the tests of the host, `tests/unit/lessons/tool-failures.ts`, so both programs are checked with one table.

```sh
# Write all golden files, and the two that the MCP server is built from, again from a checkout of AgentsMesh with its packages installed.
sh scripts/golden.sh /path/to/agentsmesh

# A much wider random round for one area, without changing the repository.
cd /path/to/agentsmesh
CASES=20000 node_modules/.bin/tsx ONCEBIT/tests/golden/export/logs.mts /tmp/logs.json
cd ONCEBIT && ONCEBIT_GOLDEN=/tmp/logs.json cargo test --offline --release --test logs
```

**Side-by-side runs.** `tests/parity/run.mjs` runs the same steps with both programs in two equal projects and compares exit codes, output and every file. Each scenario runs a second time with the programs taking turns, which shows that each reads what the other wrote.

```sh
cargo build --offline --locked --release
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js node tests/parity/run.mjs            # everything
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js node tests/parity/run.mjs recall     # one group
```

`ignore`, `view` and `turns: false` in a scenario mark a difference that is meant. Each one has a comment with the reason.

**Acceptance tests on a real graph.** `tests/reference/` holds the promises of the roadmap: the same edits give the same graph, a refused change changes nothing, two programs that capture at once lose no lesson, branches merge, the same queries and budgets give the same lessons, a shown lesson comes back only after its own failure repeats, and all ways to recall agree. They work on a copy of the graph you name.

```sh
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js ONCEBIT_GRAPH=/path/to/lessons.json node --test tests/reference/
```

**Running at the same time.** Both programs share the lock of the lessons folder and the session files. `tests/sys_processes.rs` starts several of our processes at once. Its ignored tests mix them with processes of AgentsMesh, kill some while they have the lock, and leave broken locks behind.

```sh
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js cargo test --offline --test sys_processes -- --ignored
```

A known limit of the lock, in both programs: a crash within a few microseconds can leave a lock folder without an owner. Several waiting programs may then disturb a lock that one of them has just taken. Each write checks its lock right before it saves, so it does not overwrite newer work. But that command can fail with "lost the lessons lock", or the others wait until the lock is a minute old.

## Follow a newer AgentsMesh

1. Read the host's changelog and the diff of `src/lessons`, `src/cli/commands/lessons*`, `src/mcp` and their tests.
2. Run `scripts/golden.sh` with the new checkout and look at the changed golden files. They show what the port must learn.
3. Change the Rust side until `cargo test` and the side-by-side runs pass. Add cases for what no test reached.
4. Update `SUPPORTED_AGENTSMESH` and the version on this page. The recall hook uses it to tell people about a project that a newer AgentsMesh manages.
