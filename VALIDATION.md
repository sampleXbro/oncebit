# Oncebit 0.5.0 validation

27 and 28 December 2026. Local checks on macOS arm64 with Rust 1.90.0, Node.js 24.22.2 and Git.

**The questions.** Does a new user get from the installation to the first rule without help? And are the answers of the commands, the hook and the MCP server right?

**Where the expected answers come from.** The lessons began in another program, called the first program below. Its answers are recorded in [tests/golden](tests/golden). Until 27 December 2026 the two programs also ran side by side. The last comparison had no difference: 26 of 26 files with recorded answers, and 219 of 219 scenarios. Then the ties were cut ([decision 31](docs/decisions.md#31-oncebit-stands-alone-27-december-2026)), and the recorded answers belong to this repository.

## What passed

| Check | Size | What it shows |
| --- | --- | --- |
| [Rust tests](tests) | 394 tests | The recorded answers for every module, plus commands, the setup of five agents, files, locks, Git repositories, broken input, links, pipes and the exact index. Needs no Node.js. |
| [Scenarios](tests/parity/run.mjs) | 183 scenarios, each run twice | Two equal projects give the same exit code, output and files, and what each scenario expects. In the second run two builds take turns in one project. |
| [Random calls](tests/parity/builds.mjs) | 5,000 or more calls for each change that nobody may see | Two builds give the same answers and files, also with damaged and hostile files. |
| [Locks and processes](tests/sys_processes.rs) | 8 tests | Many processes share the lock and the session files, some are killed while they have the lock. No write is lost. |
| [Node.js library](tests/library.test.mjs) | 39 tests, one of them only for Windows | Any command with its input, exit code and messages, each error code, the settings of a host, links, snapshot, safe fallback, the bytes of a snapshot. The types are compiled against [real answers](tests/answers.test.mjs) of every command. |
| Settings of a host: [folders and command](tests/host.rs), [texts](tests/host_texts.rs), [marker](tests/marker.rs), [notice](tests/hook_notice.rs) | 24 tests, and one round of all scenarios | `--root`, `--folder`, `--as` and `--marker` for commands, hook, server, setup and exact index, and `hook --notice` in the form of each agent. On 27 December 2026 all scenarios also ran once with the rules in another folder. The result was the same, apart from steps whose own paths did not fit that folder. |
| [Examples of hooks](tests/guide.rs) | 13 entries for 5 tools in the manual, 13 on the website | Each entry starts the program with an event as its tool sends it, and the answer has the form that the tool reads. |
| [Commands on the pages](tests/pages.rs) | every command in the documents and on the website | It is written in the form of today, and the program knows each option. |
| [Command reference](tests/commands_doc.rs) | every command and option | [docs/commands.md](docs/commands.md) and the help say the same. |
| [Without Unix](scripts/check-cfg.sh) | the program and all tests | The code compiles as on a system that is not Unix. The tests of paths and commands also run, with the rules of Windows. |
| [Smoke test](scripts/smoke.sh) | 1 walk | The first day of a new user with the finished program: setup, capture, recall, hook, MCP, a merge of two branches and the exact index. |
| [Install script](tests/release/unix.test.mjs) for macOS and Linux | 21 tests | Good, wrong, cut and missing files, other systems, curl and wget, four shells, and an update of a program that runs. |
| [Release scripts](tests/release) and [names](tests/release_files.rs) | 12 and 7 tests | The content of each archive, checksums, the Homebrew formula, the Scoop manifest, the steps of publishing with a fake `gh`, pinned actions and equal names in every file. |
| [Homebrew](packaging/homebrew/try.sh) | 1 walk | Install, test, update and remove in a separate copy of Homebrew 7.0.21 on macOS arm64. The hook and the merge driver of an old project work after the update. In this copy the check of the build tools was switched off, because the ones on this computer are older than Homebrew wants. |
| [npm packages](tests/release/npm.test.mjs) | 14 tests | The packages of a release, installed from a registry on the same computer: with npm, pnpm and Yarn 1 the real program does the whole smoke test. Yarn 4 uses the Node.js module. No tool may ask another registry. |
| [A host in one file](tests/release/bundle.test.mjs) | 2 tests, only with `bun` | A small host that Bun packed into one file works without the package beside it, as an ES module and as CommonJS. |
| [Website](website/tests) | 53 tests | Links, headings, titles, descriptions, sitemap and structured data of 23 pages, before and after the first release. In a real browser with the size and the touch screen of a phone the paused page drew nothing in two passes over the whole page. Lighthouse gives each page of the sitemap 100 of 100 for accessibility, best practices and SEO. |
| [No tie to another program](tests/alone.rs) | 1 test | No file but the license names the first program. |

Before the release we also looked for what these tests may miss:

- **Hostile projects.** Everything in a cloned project may come from a stranger. Links that lead out of it or to a device, 8,000 huge patterns, 20,000 lessons with the same rule, 60,000 broken ones, 300,000 wrong references and ids of a million letters: each command ended after about a second and stayed below 300 MB. [Limits](tests/limits.rs) and [links](tests/links.rs) have their own tests.
- **Broken input.** Texts, graphs, hook events and MCP messages were changed at random and given to 34 functions, more than 3,000 times each in the last run and more than 25,000 times in the longest one. The program never crashed.
- **Independent reviews.** Six reviews read the program next to the first one: Git, setup, MCP, safety, completeness and quality. Two more read only the fixes, and one the first changes of 26 December. Later that day three audits compared the program with its design document, looked for faults on Windows and Linux, and measured the speed. Five more reviews then read the result and the last fixes. Each finding was tried out, then fixed or decided.
- **Wide random rounds.** The recorded answers are a small sample. Before the cut each module also ran against thousands of fresh random cases of the first program, for example 24,000 three-way merges, 20,000 validated graphs, 20,000 log files, 10,000 sessions and 10,000 recalls in 2,100 projects. After the change of the failure names we did this again for the error class (256,000 texts, 60,000 of them with an address or a token) and the command class (24,000 commands), and after the change for several files with 6,644 recalls, 1,157 of them with more than one file. No difference was left.
- **Deliberate breaks.** We changed single lines of the program and expected a test to fail. A break that no test caught led to a new test, unless it changed nothing that a user could see.

## The promises of each release

These were checked before the cut on a real graph with 695 active lessons, side by side with the first program:

| Release | Result |
| --- | --- |
| 0.2.0 | A round trip and a series of edits give the same bytes. Refused changes leave the file as it was. |
| 0.3.0 | The same queries and budgets give the same IDs, order and text. With three matches and two already shown, the third one appears. |
| 0.4.0 | A shown lesson comes back only after its own failure repeats. Only printed lessons count as shown. |
| 0.5.0 | Command line, hook, MCP server and Node.js entry agree. A missing program and a damaged cache leave ordinary recall in place. |

## How long an agent waits

One hook call on a real graph with 695 lessons and without logs takes 8 ms before an edit, and 3 ms before a command that no lesson matches. This is the median of 11 calls on an Apple laptop, from start to end of the process.

A project that is in use for months also has logs. This is one with 817 lessons and an outcome log of 1.7 MB, 40 calls each. "Before" is the program of the morning of 26 December, without [decision 22](docs/decisions.md):

| Call | Before, median | Now, median | Now, p95 | Memory before | Memory now |
| --- | ---: | ---: | ---: | ---: | ---: |
| Before an edit | 43 ms | 11 ms | 12 ms | 16 MB | 10 MB |
| Before a patch of 8 files | 47 ms | 15 ms | 16 ms | 17 MB | 10 MB |
| Before a command without lessons | 18 ms | 4 ms | 5 ms | 9 MB | 6 MB |
| Before `ls`, which failed before | 27 ms | 5 ms | 6 ms | 14 MB | 6 MB |
| With a prompt | 32 ms | 12 ms | 13 ms | 16 MB | 9 MB |
| `oncebit query --file` | 28 ms | 10 ms | 11 ms | 16 MB | 9 MB |

The design document asks for 100 ms at p95 for a cold hook. The program file has 2.2 MB. On 27 December the program of today and the one from before that work ran in turns on a busy computer: a start took the same time, and each call in a project with a log took less than half of it.

The time varies by machine and load. Measure yours with `node scripts/bench.mjs --graph lessons.json --log outcome-log.jsonl target/release/oncebit`.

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
- **Earlier runs.** On 26 December, 32 runs of Claude Code and Codex called the lessons 137 times, and no call was refused. After `/compact` in the sandbox of Claude Code, the rule came back.
- **What went wrong.** Two of ten saves were refused at first, one for a wrong flag and one for a new topic without `--new-topic`. The messages say what is right, and the second try worked. Since then `--topic-summary` alone makes a new topic. Small models in Codex often save nothing: Codex does not tell its hooks that a command failed, so nothing reminds them. An agent that pipes a command (`npm test | tail`) hides the failure from every hook.

These are few runs of small tasks. They do not measure how much time or how many mistakes the lessons save.

## Exact index

The code of the exact index is the one of 0.1.2, so its measurements still stand: with 100,000 synthetic lessons, five matching symbols took 106 ns and one file that matches all lessons 0.89 ms (medians, in memory). Run `cargo run --offline --locked --release --example scale` for your machine, and [measure.mjs](examples/measure.mjs) for the command line.

## Repeat the checks

`./scripts/check.sh` runs everything that works on your computer, and says what it skipped. For a change that nobody may see, build the program before and after it and compare:

```sh
node tests/parity/run.mjs OLD NEW
node tests/parity/builds.mjs OLD NEW --calls 5000
```

All tests work on copies in the temporary folder, also when its path has a space. To check a packed program, run `sh scripts/package.sh`, unpack the archive from `dist/` and set `ONCEBIT_BIN` to its program. `dist/SHA256SUMS` lists the checksums.

## Not verified

- **Codex, Cursor, Gemini CLI and Copilot with the commands of today.** Only Claude Code has worked with them, in the two sessions above. For the others the hook, the manual for agents and the messages have tests.
- **The publishing on npm.** Nothing is published. The packages themselves are tested, on Windows only by CI.
- **A program of `bun build --compile`.** macOS stops the ones of Bun 1.3.13 at their start, also those without Oncebit. The same host in one JavaScript file works, made by Bun or by esbuild.
- **A real phone.** The browser had its size and said that it has a touch screen.
- **Linux and Windows by hand.** Only [CI](.github/workflows/ci.yml) builds and tests the program there. Its first run was on 27 December 2026, and [decision 21](docs/decisions.md) names what it found.
- **The release workflow, the Scoop manifest, `brew style`, `brew audit` and the Alpine container.** They were written and checked by reading, by a YAML parser and by tests of their parts. The first run of CI stopped before Alpine and Homebrew.
- `rustfmt` and `clippy` were not available.
- **The effect on agents.** Equal advice was proven, not better work. The [sessions with real agents](#sessions-with-real-agents) show that the parts work together, and what a rule can change in one small project. The comparison on historical tasks in the [roadmap](ROADMAP.md) is still open.
- Long use by a team, remote CI and network drives.
