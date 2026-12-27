# Oncebit 0.5.0 validation

27 December 2026. Local checks on macOS arm64 with Rust 1.90.0, Node.js 24.22.2, Git and AgentsMesh `d445fe40`, one commit after 0.44.0, with seven newer changes that have no release yet: the commands of today ([decision 27](docs/decisions.md#27-oncebit-is-its-own-product-27-december-2026)), the choice of rules in the hook ([decision 14](docs/decisions.md)), the names of failures ([decision 15](docs/decisions.md)), the session of `--session auto` with clearer texts ([decision 16](docs/decisions.md)), several files in one query with a new list for each context ([decision 17](docs/decisions.md)), the known rule after a failure ([decision 18](docs/decisions.md)), and the limits for links and memory ([decision 13](docs/decisions.md)).

**The questions.** Does a new user get from the installation to the first rule without help? And do the commands, the hook and the MCP server give the same results as AgentsMesh, which works with the same files? For the second one AgentsMesh itself gives the expected answers: some are recorded in the repository, others come from both programs running side by side.

## What passed

| Check | Size | What it shows |
| --- | --- | --- |
| [Rust tests](tests) | 411 tests | The recorded answers of AgentsMesh for every module, plus commands, the setup of five agents, files, locks, Git repositories, broken input, links, pipes and the exact index. Needs neither Node.js nor AgentsMesh. |
| [Side-by-side runs](tests/parity) | 219 scenarios, each run twice | Exit code, output and every file are equal. In the second run the programs take turns in one project. |
| Random sequences | 180 sequences | The same comparison for commands, hook events and merges picked at random. Each command line mixes older, new and short option names. |
| Random patches (25 December) | 2,400 projects, about 8,300 hook calls | The same answers and logs for patches of up to ten files, commands and failures, with warnings and small token budgets. |
| [Before and after the work on speed](tests/parity/builds.mjs) | 10,301 random calls, and 5,053 after the last fixes | The faster program gives the same answers and files as the one before. |
| [Acceptance tests](tests/reference) on the pinned graph | 10 tests | The promises of the [roadmap](ROADMAP.md) on 695 real lessons, see below. |
| Mixed locks (`sys_processes --ignored`) | 4 tests | Many processes of both programs share the lock and the session files. No write is lost. |
| [Node adapter](tests/adapter.test.mjs) | 26 tests, one of them only for Windows | Links, snapshot, safe fallback, warnings, the frozen 0.1.1 snapshot, the `lessons` entry. |
| [Examples of hooks](tests/guide.rs) | 13 entries for 5 tools in the manual, 13 on the website | Each entry starts the program with an event as its tool sends it, and the answer has the form that the tool reads. |
| [Commands on the pages](tests/pages.rs) | every command in the documents and on the website | It is written in the form of today, and the program knows each option. |
| [Command reference](tests/commands_doc.rs) | every command and option | [docs/commands.md](docs/commands.md) and the help say the same. |
| [Without Unix](scripts/check-cfg.sh) | the program and all tests | The code compiles as on a system that is not Unix. It does not run there. |
| [Smoke test](scripts/smoke.sh) | 1 walk | The first day of a new user with the finished program: setup, capture, recall, hook, MCP, a merge of two branches and the exact index. |
| [Install script](tests/release/unix.test.mjs) for macOS and Linux | 21 tests | Good, wrong, cut and missing files, other systems, curl and wget, four shells, and an update of a program that runs. |
| [Release scripts](tests/release) and [names](tests/release_files.rs) | 12 and 7 tests | The content of each archive, checksums, the Homebrew formula, the Scoop manifest, the steps of publishing with a fake `gh`, pinned actions and equal names in every file. |
| [Homebrew](packaging/homebrew/try.sh) | 1 walk | Install, test, update and remove in a separate copy of Homebrew 7.0.21 on macOS arm64. The hook and the merge driver of an old project work after the update. In this copy the check of the build tools was switched off, because the ones on this computer are older than Homebrew wants. |
| [npm packages](tests/release/npm.test.mjs) | 12 tests | The packages of a release, installed from a registry on the same computer: with npm, pnpm and Yarn 1 the real program does the whole smoke test. Yarn 4 uses the Node.js module. No tool may ask another registry. |
| [Website](website/tests) | 54 tests | Links, headings, titles, descriptions, sitemap and structured data of 22 pages, before and after the first release. In a real browser with the size and the touch screen of a phone the paused page drew nothing in two passes over the whole page. Lighthouse gives each page of the sitemap 100 of 100 for accessibility, best practices and SEO. |
| [Host comparison](tests/agentsmesh.integration.mjs) of the adapter | 4 tests | Schema checks against the installed parser, the declared types, and ranking with links on the pinned graph. |

Before the release we also looked for what these tests may miss:

- **Hostile projects.** Everything in a cloned project may come from a stranger. Links that lead out of it or to a device, 8,000 huge patterns, 20,000 lessons with the same rule, 60,000 broken ones, 300,000 wrong references and ids of a million letters: each command ended after about a second and stayed below 300 MB. Only YAML takes more, up to 250 times the size of the file, so a file above 2 MB is refused. [Limits](tests/limits.rs) and [links](tests/links.rs) have their own tests.
- **Broken input.** Texts, graphs, hook events, MCP messages and `hooks.yaml` files were changed at random and given to 34 functions, more than 3,000 times each in the last run and more than 25,000 times in the longest one. The program never crashed.
- **Independent reviews.** Six reviews read the program next to AgentsMesh: Git, setup, MCP, safety, completeness and quality. Two more read only the fixes, and one the first changes of 26 December. Later that day three audits compared the program with its design document, looked for faults on Windows and Linux, and measured the speed. Five more reviews then read the result and the last fixes. Each finding was tried out, then fixed or listed as an [intended difference](docs/agentsmesh-port.md#intended-differences).
- **Wide random rounds.** The recorded answers are a small sample. Before the release each module also ran against thousands of fresh random cases of the host, for example 24,000 three-way merges, 20,000 validated graphs, 20,000 log files, 10,000 sessions, 10,000 recalls in 2,100 projects and 4,400 imports of old stores. After the change of the failure names we did this again for the error class (256,000 texts, 60,000 of them with an address or a token) and the command class (24,000 commands), and after the change for several files with 6,644 recalls, 1,157 of them with more than one file. No difference was left.
- **Deliberate breaks.** We changed single lines of the program and expected a test to fail. A break that no test caught led to a new test, unless it changed nothing that a user could see.

## Acceptance tests of the roadmap

The [pinned graph](https://github.com/sampleXbro/agentsmesh/blob/a79e3c032f52a99a4997a9d332109f44edef707d/.agentsmesh/lessons/lessons.json) holds 695 active lessons.

| Release | Result |
| --- | --- |
| 0.2.0 | A round trip and a series of edits give the same bytes as AgentsMesh. Refused changes leave the file as it was. |
| 0.3.0 | The same queries and budgets give the same IDs, order and text. With three matches and two already shown, the third one appears. |
| 0.4.0 | A shown lesson comes back only after its own failure repeats. Only printed lessons count as shown. |
| 0.5.0 | Command line, hook, MCP server and Node.js entry agree. A missing program and a damaged cache leave ordinary recall in place. |
| 1.0.0, in part | Both programs capture at the same time, branches merge, and the old graph opens in AgentsMesh again. Other platforms are still open. |

## How long an agent waits

One hook call on the pinned graph without logs, from start to end of the process, median of 11 on an Apple laptop:

| Call | AgentsMesh 0.44 | Oncebit 0.5.0 |
| --- | ---: | ---: |
| Before an edit, with recall | 216 ms | 8 ms |
| Before a command that no lesson matches | 185 ms | 3 ms |

A project that is in use for months also has logs. This is one with 817 lessons and an outcome log of 1.7 MB, 40 calls each. "Before" is the program of the morning of 26 December, without [decision 22](docs/decisions.md):

| Call | Before, median | Now, median | Now, p95 | Memory before | Memory now |
| --- | ---: | ---: | ---: | ---: | ---: |
| Before an edit | 43 ms | 11 ms | 12 ms | 16 MB | 10 MB |
| Before a patch of 8 files | 47 ms | 15 ms | 16 ms | 17 MB | 10 MB |
| Before a command without lessons | 18 ms | 4 ms | 5 ms | 9 MB | 6 MB |
| Before `ls`, which failed before | 27 ms | 5 ms | 6 ms | 14 MB | 6 MB |
| With a prompt | 32 ms | 12 ms | 13 ms | 16 MB | 9 MB |
| `oncebit query --file` | 28 ms | 10 ms | 11 ms | 16 MB | 9 MB |

The design document asks for 100 ms at p95 for a cold hook. The program file has 2.5 MB. On 27 December the program of today and the one from before that work ran in turns on a busy computer: a start took the same time, and each call in a project with a log took less than half of it.

The time varies by machine and load. Measure yours with `node scripts/bench.mjs --graph lessons.json --log outcome-log.jsonl target/release/oncebit`, or run `node --test tests/reference/recall.test.mjs` with the inputs below.

## Sessions with real agents

Tests with events written by hand cannot show how an agent behaves. So we ran Claude Code and Codex in small projects, each set up only by the steps of the [guide](docs/lessons.md).

**The project** needs `npm run seed` before `npm test`, and nothing says so but the error `ZoneTableError`. In the first session the agent meets this failure. In the second one the user corrects it: functions must return an error and not throw. Two more sessions start in fresh clones, with new tasks.

| Agent | What it saved | New sessions in fresh clones |
| --- | --- | --- |
| Claude Code with Haiku 5.5, 2 rounds | the failure and the correction, 4 of 4 | 4 of 4 ran the seed before the tests and returned the error |
| Codex with gpt-6.3-astra, 1 round | the failure and the correction, 2 of 2 | 1 of 1 did the same |
| Codex with gpt-6-luna, a small model, 2 rounds | nothing: it stopped at the failing test and wrote "Lesson: none" | without lessons 1 of 4 ran the seed before the first test. In a project with the two lessons of Claude Code 2 of 2 did, and both returned the error |

- **The hook alone.** Without the instructions in `CLAUDE.md` the hook showed the known rule right after the failure, and 3 of 3 runs named the fix at once. Without the hook the agent could not name it.
- **The MCP server.** An agent without a shell in another folder asked for rules, saved one and listed the topics with `oncebit mcp --root`.
- **With the commands of today.** On 27 December Claude Code with Haiku 5.5 worked in a project where only `oncebit init --agent claude` had run. It asked with `oncebit query`, met the failure, repaired it and saved one rule with `oncebit add` at the first try. In a fresh clone the hook brought this rule with the next task, and the agent kept the step that the rule protects.
- **Earlier runs.** On 26 December, 32 runs of Claude Code and Codex called AgentsMesh or Oncebit 137 times, and no call was refused. After `/compact` in the sandbox of Claude Code, the rule came back.
- **What went wrong.** Two of ten saves were refused at first, one for a wrong flag and one for a new topic without `--new-topic`. The messages say what is right, and the second try worked. Since then `--topic-summary` alone makes a new topic. Small models in Codex often save nothing: Codex does not tell its hooks that a command failed, so nothing reminds them. An agent that pipes a command (`npm test | tail`) hides the failure from every hook.

These are few runs of small tasks. They do not measure how much time or how many mistakes the lessons save.

## Exact index

The code of the exact index is the one of 0.1.2, so its measurements still stand: with 100,000 synthetic lessons, five matching symbols took 106 ns and one file that matches all lessons 0.89 ms (medians, in memory). Run `cargo run --offline --locked --release --example scale` for your machine, and [measure.mjs](examples/measure.mjs) for the command line.

## Repeat the checks

`./scripts/check.sh` runs everything that needs no AgentsMesh. The comparisons need a trusted build of it. Without these variables the script says what it skipped.

```sh
export ONCEBIT_AGENTSMESH_CLI=/absolute/path/to/agentsmesh/dist/cli.js
export ONCEBIT_AGENTSMESH_API=/absolute/path/to/agentsmesh/dist/lessons.js
export ONCEBIT_GRAPH=/absolute/path/to/reference/.agentsmesh/lessons/lessons.json
./scripts/check.sh
```

All tests work on copies in the temporary folder, also when its path has a space. To check a packed program, run `sh scripts/package.sh`, unpack the archive from `dist/` and set `ONCEBIT_BIN` to its program. `dist/SHA256SUMS` lists the checksums. The guide [Oncebit and AgentsMesh](docs/agentsmesh-port.md#how-the-comparison-works) explains the golden files and the wide rounds.

## Not verified

- **Codex, Cursor, Gemini CLI and Copilot with the commands of today.** Only Claude Code has worked with them, in the two sessions above. For the others the hook, the manual for agents and the messages have tests.
- **npm on Windows and Linux, and the publishing on npm.** Nothing is published. The test ran on macOS only.
- **A real phone.** The browser had its size and said that it has a touch screen.
- **Linux and Windows.** The code has branches for both, and tests for their rules run on every computer. Nobody has built or run the program there. The first run of CI will.
- **Rust 1.85.** It is the oldest version we aim for. Only 1.90 was used.
- **The workflows, `install.ps1`, the Scoop manifest, `brew style` and `brew audit`.** They were written and checked by reading, by a YAML parser and by tests of their parts. The names of the runners, the versions of Rust and Alpine, and the commits of the actions were compared with their web pages on 26 December 2026. The first run of CI will show the rest.
- `rustfmt` and `clippy` were not available.
- **The effect on agents.** Equal advice was proven, not better work. The [sessions with real agents](#sessions-with-real-agents) show that the parts work together, and what a rule can change in one small project. The comparison on historical tasks in the [roadmap](ROADMAP.md) is still open.
- Long use by a team, remote CI and network drives.
