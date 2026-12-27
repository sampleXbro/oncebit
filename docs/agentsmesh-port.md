# Oncebit and AgentsMesh

The lessons feature began in [AgentsMesh](https://github.com/sampleXbro/agentsmesh), and Oncebit 0.5.0 started as a complete port of it in Rust. Since 27 December 2026 Oncebit is a product of its own and the home of the feature ([decision 27](decisions.md#27-oncebit-is-its-own-product-27-december-2026)). This page is for contributors. It says where each part of the first program lives here, where the two differ on purpose, and how to prove that they still agree.

**Why they must agree.** `agentsmesh lessons` is the same feature in TypeScript, until AgentsMesh uses this program. Both work in one project at the same time. So they have the same commands and options, and they give the same ids, order, texts, exit codes and file bytes, unless a difference is listed under [Intended differences](#intended-differences).

**Which version to compare with.** The commands of today came to AgentsMesh after its release 0.44.0 and have no release yet. A checkout that fits has `src/cli/commands/lessons-spec.ts`. With AgentsMesh 0.44.0 many scenarios fail, but the files fit: both read and write the graph, the lock, the logs and the sessions of the other one. Decisions [14](decisions.md) to [18](decisions.md) name what else is newer than 0.44.0.

## Where things live

`src/lessons/` is a tree of modules without a command line. `src/cli/` turns arguments into calls and answers into text or JSON, and holds the table with all commands. `src/mcp/` is the MCP server. `src/js/`, `src/sys/` and `src/yaml/` hold what the host gets from Node.js and npm packages.

| AgentsMesh `src/lessons/…` | Oncebit `src/lessons/…` |
| --- | --- |
| graph-schema, graph-store, mutate, graph-problem | `graph/{model,schema,check,shape,text,store,mutate,problem}.rs` |
| paths, project-root, lessons-dir-guard, lessons-lock, leftovers | `graph/{paths,root,dir_guard,lock,leftovers}.rs`, `sys/lock/` |
| query, action-match, regex-safety, command-pattern-breadth, keyword-match, keyword-signal, normalize-query-file | `matching/`, `sys/links.rs` |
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
| init, skill, recall-hook-scaffold, recall-hook-hint, hooks-feature, runtime-ignores, the managed rule block | `init/{mod,skill,hook_scaffold,hook_hint,hooks_feature,ignores,contract}.rs` |
| `src/cli/commands/`: lessons-commands, lessons-spec, lessons-parse, lessons-check, lessons-usage | `src/cli/{commands,spec,parse,check,help}.rs` |
| git-operation, git-path-history, project-files | `git/` |

Three pieces replace what JavaScript gives the host for free:

- **`src/js/`** — JSON with the key order, number format and error texts of Node.js, string lengths in UTF-16 units, SHA-1, dates, and a small regular expression engine for the patterns written in our own code. Never give it a pattern from a graph: those go to `lessons::linear`, which cannot be slowed down by a hostile pattern.
- **`src/yaml/`** — reads YAML for the old store and edits `hooks.yaml` without touching what the user wrote.
- **`src/js/unicode.txt`** — tables written by [tools/unicode-gen.mjs](../tools/unicode-gen.mjs) from the Unicode version of Node.js 24.

Some files have no counterpart there. `src/links.rs` reads the links of the exact index. `init/{agents,connect,instructions,hooks_json,entry,json_text}.rs` connect the agents, which `agentsmesh generate` does in AgentsMesh. `src/lessons/work.rs` counts parsed rows, globs and rules, so that a test can say that the hook does little work ([decision 22](decisions.md)).

## Intended differences

| Topic | AgentsMesh | Oncebit | Why |
| --- | --- | --- | --- |
| Name in texts | `agentsmesh lessons …` | `oncebit …` | The text must name the program that runs. `agentsmesh generate`, `agentsmesh.yaml` and `.agentsmesh/` keep their names. |
| Place of a new graph without `agentsmesh.yaml` | `.agentsmesh/lessons/` | `.oncebit/` | Each program has its own folder for a new project. Both read either place, in the same order ([decision 28](decisions.md)). |
| Start of the program | PATH or `npx` | PATH only | `npx` starts Node.js and npm before each action of the agent. The output of `init` says when the program is not on PATH. |
| Hook entry in `.agentsmesh/hooks.yaml` | `agentsmesh lessons hook` | `oncebit agentsmesh lessons hook`, the same as `oncebit hook` | Setup rewrites an entry of AgentsMesh in place, so each event has one recall hook. The longer form keeps `agentsmesh generate` and `lint` correct, see [decision 12](decisions.md). A later `agentsmesh init --lessons` adds its own entry again. |
| Merge driver command | `agentsmesh lessons merge-driver …` | `oncebit merge-driver …`, and `git merge-file …` when the shell of Git finds no `oncebit` | In `.agentsmesh/` the driver name and the `.gitattributes` line are equal, in `.oncebit/` the driver is called `oncebit`. A working driver of AgentsMesh is left alone. A driver that does not start leaves our side without conflict marks, and the next `git add` drops the other branch. Setup also replaces the older command without the second half. |
| Is the program for the merge driver on PATH? | a folder with that name counts, and on Windows each ending of `PATHEXT` | only a file, and on Windows only `oncebit` or `oncebit.exe` | The shell of Git starts neither a folder nor `oncebit.cmd`. |
| `init` | creates a project of AgentsMesh, and with `--lessons` the lessons too | sets up Oncebit; `--lessons` is an older form and changes nothing | Oncebit is only the lessons. |
| `init` in a folder without `agentsmesh.yaml` | creates a full project first | writes `.oncebit/` and connects the agents itself | Nobody else would connect them ([decision 29](decisions.md)). |
| `init` with `--yes`, `--targets` or `--all-targets` | uses them for a new project | accepted, changes nothing | They come from old notes. `--agent` names an agent. |
| `init` with a wrong option or an extra word | ignores some of them | refused with the reason and exit code 2 | As with every other command. |
| `init --global` | not with `--lessons`, exit code 1 | refused with exit code 2 | It is a wrong line. |
| `--help` behind an unknown command | the list of commands, exit code 0 | the reason, exit code 2 | A script must see the mistake. |
| `hook --help`, `merge-driver --help` | the list of commands | the help of this command | One table holds all commands here. |
| An unknown command in a folder that is gone | says that the folder is gone | says that the command is unknown | It needs no folder. |
| `hooks.yaml` with YAML 1.1, a list or map as a key, an event that takes its entries from an alias, or a layout that cannot be edited safely | the whole file is written anew | the file stays as it is, and the output says why | A user's file must not lose anything. AgentsMesh would drop the entries behind an alias. |
| An old `index.yaml` with YAML 1.1, a list or map as a key, or the tags `!!binary`, `!!merge`, `!!omap`, `!!pairs`, `!!set` or `!!timestamp` | read | refused with the reason, nothing is changed | AgentsMesh never wrote such a file. |
| An old store whose aliases copy more than 16 MB, or whose lessons would take more than 64 MB, and an `index.yaml` or `hooks.yaml` above 2 MB | read | refused with the reason, nothing is changed | A small file must not fill the memory ([decision 13](decisions.md)). |
| An id of more than 300 characters in the graph | allowed | refused like any other mistake in the file | Same reason: many messages repeat the id. Capture makes ids of about 60 characters. |
| Many lessons with the same rule, or triggers with the same pattern | each finding names all the others | each finding names 20 of them and the number of the rest | Same reason: the messages of 10,000 twins would hold 100 million names. |
| More than 10,000 references to missing topics or triggers, or as many repeated ones | a finding for each | 10,000 findings, and one with the number of the rest. Repair such a graph by hand | Same reason. |
| A log of the lessons folder that is a link | the records go into the file behind it | nothing is logged | Git stores links, so a cloned project could make the hook write into any file of the user. |
| `init` has to write a file, but a link leads it out of the Git checkout, or into its `.git` folder | writes there; `.gitignore` and `.gitattributes` become copies of the file behind the link | refuses to write that file | Same reason. Links to other files of the checkout are allowed, so the projects of one repository can share their rules. The lessons folder itself must lie in the project, as in AgentsMesh. |
| A file of the project that is a link to a device or a pipe | read, maybe for ever | refused as "not a regular file" | Same reason. |
| An old `index.yaml` that is a link out of the lessons folder | read | refused, nothing is changed | An error message would show a part of the file behind the link. |
| `init` finds the rule block or the manual with other line ends (`\r\n`) | writes the file again | leaves it alone | Git for Windows checks files out like that, so every setup would report a change. |
| `init` has to change a file that is not UTF-8, such as a `_root.md` in Latin-1 | writes it back with U+FFFD for each foreign letter | stops and names the file. It adds the lines to a `.gitignore` or `.gitattributes` without a change to the rest | A user's file must not lose a letter. |
| A graph that is read-only, on Windows | the message says `chmod u+w …` | it says `attrib -r …` | There is no `chmod`. |
| A hook event names a folder that does not exist | no answer | looks in `CLAUDE_PROJECT_DIR`, then in the working folder. On Windows also when the named folder has no lessons | Containers and Cursor on Windows (`/C:/Users/…`) name folders in their own way, and nobody would see why the rules are missing. |
| The answer of the hook, on Windows | UTF-8 | the same JSON with `\uXXXX` for each other letter | PowerShell 5.1 can read the output of a program in an old code page. |
| Too many arguments, on Windows | the message says to quote the value | it also says that PowerShell 5.1 takes inner double quotes away | The value was quoted. |
| Folder of the MCP server | the working folder | `--root`, the working folder, or `CLAUDE_PROJECT_DIR` when the working folder has no lessons | Not every client starts a server in the project. |
| `mcp` with an unknown flag or an extra word | ignores it and serves the working folder | refused with the reason and exit code 2 | `--rooot` would else save lessons in the wrong project. |
| Control characters in texts of the project, printed to a terminal | printed as they are | left out, except line ends and tabs | They could clear the screen or hide a line of a cloned project. A pipe, a file and an agent get the same bytes as from AgentsMesh. |
| The folder of the session files belongs to another user | each recall waits two seconds | goes on at once; only on Windows it waits | Outside Windows such a refusal does not pass. |
| A lock from the other side of Windows and WSL | its process is looked up on the wrong side, so the lock is taken over at once | only its age counts | Both sides have the same host name and different process numbers. Only Linux writes down the start of a process, so the lock tells where it is from. |
| Reading a file that another Windows program has open for a moment | fails | tried again for less than half a second, as with writes | A virus scanner or a backup must not switch recall off. |
| The hook, in a project that a newer AgentsMesh generated | says that the installed program is older and must be upgraded | names both versions of AgentsMesh and says to look for a newer oncebit | Our version numbers are not those of AgentsMesh. |
| The hint that lessons are not set up | names `agentsmesh init --lessons` | names `oncebit init` | Many people have no AgentsMesh. |
| The hint of `init` for teammates without the program | only next to a `package.json`, and tells how to add a package | in every project, and says that they get no recall without it | A package in one project is not on the PATH. |
| MCP server | about 50 tools, and the resources of the project | the five lessons tools, no resources | Oncebit is only the lessons. The server is called `oncebit-mcp`. |
| Half of a Unicode pair (`"\ud83d"`) | kept | read as U+FFFD; a graph that holds one is not written | Rust text cannot hold it. Refusing is better than damaging the file. |
| A time without a zone in the graph or a log (`2026-12-24T10:00:00`) | local time | UTC | The standard library does not know the local zone. Both programs write the zone, so this needs a file edited by hand. |
| A time in another form than ISO 8601 (`24 Dec 2026`) | read | no time | JavaScript guesses many forms. Neither program writes them. |
| Error text for a graph that does not fit the schema, in the library | the raw list of issues as JSON | `path: message` for the first 100 issues | No command shows either: both print the shared diagnosis first. |
| A renamed file in `validate` | says that the path is gone | also says the new path that Git shows | The rule is easy to repair then ([decision 19](decisions.md)). |
| `.oncebit/links.json` in `validate` | not read | problems of the links are warnings, with codes that start with `LINK` | The links belong to Oncebit. Without the file nothing changes. |
| `--verbose` | a failure prints the JavaScript stack | accepted, changes nothing | There is no such stack. |
| The reader of the output closes early (`… \| head -1`) | crashes with `write EPIPE`, exit code 1 | ends quietly, exit code 0 | Nothing went wrong. |
| Names of JavaScript objects, such as `show constructor` | may find a built-in | not found | Not a behavior anyone wants. |
| Lock of a program that is stopped with Ctrl-C | removed by a signal handler | stays, and the next program takes it over at once, because its process is gone | The standard library has no signal handlers. |
| Whether the holder of a lock still runs | asked with a signal | read from `/proc`, `ps`, `kill -0` or `tasklist`; no answer counts as running | Our code has no `unsafe`. |
| macOS reports `EINVAL` while a lock is taken, because its folder vanished in that moment | the command fails | the lock is tried again | Nothing is wrong with the project. |

## What stays in AgentsMesh

Some commands of AgentsMesh look at the lessons files too. Oncebit does not have them, and they work with the files Oncebit writes:

| AgentsMesh command | What it does with lessons |
| --- | --- |
| `lint` | Shows the findings of `validate`, and warns when the lessons block is missing in `.agentsmesh/rules/_root.md`. |
| `generate` | Turns `hooks.yaml`, the rule block and the skill into the files of each agent. Reports an unreadable graph, a missing `hooks` feature and a merge driver that is not set up. |
| `check` | Fails when the graph cannot be read. |
| `import` | Writes the lessons files again when the project has a graph. |
| `plugins/agentsmesh-lessons` | The Claude Code plugin with the hooks and tools of AgentsMesh itself. |

Oncebit needs none of this. In a project with `agentsmesh.yaml`, AgentsMesh is the tool that brings the hooks and rules to the agents.

## How the comparison works

**Golden tests.** `tests/golden/export/<area>.mts` runs the functions of AgentsMesh on many inputs and writes `tests/golden/<area>.json`. It puts our names in place of `agentsmesh lessons`. `tests/<area>.rs` runs ours on the same inputs. The files in the repository hold the hand-written cases and a small random round, so `cargo test` needs neither Node.js nor AgentsMesh. The outputs of common tools for `error-class` come from the tests of the host, `tests/unit/lessons/tool-failures.ts`, so both programs are checked with one table.

```sh
# Write all golden files, and the two that the MCP server is built from, again from a checkout of AgentsMesh with its packages installed.
sh scripts/golden.sh /path/to/agentsmesh

# A much wider random round for one area, without changing the repository.
cd /path/to/agentsmesh
CASES=20000 node_modules/.bin/tsx ONCEBIT/tests/golden/export/logs.mts /tmp/logs.json
cd ONCEBIT && ONCEBIT_GOLDEN=/tmp/logs.json cargo test --offline --release --test logs
```

**Side-by-side runs.** `tests/parity/run.mjs` runs the same steps with both programs in two equal projects and compares exit codes, output and every file. Each scenario runs a second time with the programs taking turns, which shows that each reads what the other wrote. The programs also get the older and the short names of options, picked at random. A project without lessons gets an `agentsmesh.yaml` first, because each program has its own place for a new graph.

```sh
cargo build --offline --locked --release
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js node tests/parity/run.mjs            # everything
ONCEBIT_AGENTSMESH_CLI=/path/to/agentsmesh/dist/cli.js node tests/parity/run.mjs recall     # one group
```

A change that no user should see, for example for speed, has its own check. It runs random calls with an old and a new program and compares every answer and file:

```sh
node tests/parity/builds.mjs /path/to/old/oncebit /path/to/new/oncebit --calls 5000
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

## Change a behavior

1. Start here. Write the test with the result you want, then change the Rust side.
2. Make the same change in AgentsMesh while it has its own copy, or add a row to the [intended differences](#intended-differences) with the reason.
3. Run `scripts/golden.sh` with that checkout and look at the changed golden files. They must show your change and nothing else.
4. Run `cargo test` and the side-by-side runs. Add a case for what no test reached.
5. Does the change alter the graph, the lock, the logs or the session files? Then an AgentsMesh that is already released must still read them. Add a dated decision.

`SUPPORTED_AGENTSMESH` holds the newest version whose projects we know. The recall hook uses it to tell people about a project that a newer AgentsMesh manages. Raise it after the comparison with that version.
