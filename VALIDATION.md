# Oncebit 0.5.0 validation

26 December 2026. Local checks on macOS arm64 with Rust 1.90.0, Node.js 24.22.2, Git and AgentsMesh `d445fe40`, one commit after 0.44.0, with four newer changes that have no release yet: the choice of rules in the hook ([decision 14](docs/decisions.md)), the names of failures ([decision 15](docs/decisions.md)), the session of `--session auto` with clearer texts ([decision 16](docs/decisions.md)), and several files in one query with a new list for each context ([decision 17](docs/decisions.md)).

**The question.** Do `oncebit lessons`, the hook, the MCP server and the setup give the same results as AgentsMesh? The host itself gives the expected answers: some are recorded in the repository, others come from both programs running side by side.

## What passed

| Check | Size | What it shows |
| --- | --- | --- |
| [Rust tests](tests) | 272 tests | The recorded answers of the host for every module, plus files, locks, Git repositories, broken input, links, pipes and the exact index. Needs neither Node.js nor AgentsMesh. |
| [Side-by-side runs](tests/parity) | 210 scenarios, each run twice | Exit code, output and every file are equal. In the second run the programs take turns in one project. |
| Random sequences | 240 sequences | The same comparison for commands, hook events and merges picked at random. |
| Random patches | 2,400 projects, about 8,300 hook calls | The same answers and logs for patches of up to ten files, commands and failures, with warnings and small token budgets. |
| [Acceptance tests](tests/reference) on the pinned graph | 10 tests | The promises of the [roadmap](ROADMAP.md) on 695 real lessons, see below. |
| Mixed locks (`sys_processes --ignored`) | 4 tests | Many processes of both programs share the lock and the session files. No write is lost. |
| [Node adapter](tests/adapter.test.mjs) | 19 tests | Links, snapshot, safe fallback, the frozen 0.1.1 snapshot, the `lessons` entry. |
| [Host comparison](tests/agentsmesh.integration.mjs) of the adapter | 2 tests | Schema checks against the installed parser, and ranking with links on the pinned graph. |

Before the release we also looked for what these tests may miss:

- **Hostile projects.** Everything in a cloned project may come from a stranger. Links that lead out of it or to a device, 8,000 huge patterns, 20,000 lessons with the same rule, 60,000 broken ones, 300,000 wrong references and ids of a million letters: each command ended after about a second and stayed below 300 MB. Only YAML takes more, up to 250 times the size of the file, so a file above 2 MB is refused. [Limits](tests/limits.rs) and [links](tests/links.rs) have their own tests.
- **Broken input.** Texts, graphs, hook events, MCP messages and `hooks.yaml` files were changed at random and given to 34 functions, more than 3,000 times each in the last run and more than 25,000 times in the longest one. The program never crashed.
- **Independent reviews.** Six reviews read the port next to the host: Git, setup, MCP, safety, completeness and quality. Two more read only the fixes, and one the changes of 26 December. Each finding was tried out, then fixed or listed as an [intended difference](docs/agentsmesh-port.md#intended-differences).
- **Wide random rounds.** The recorded answers are a small sample. Before the release each module also ran against thousands of fresh random cases of the host, for example 24,000 three-way merges, 20,000 validated graphs, 20,000 log files, 10,000 sessions, 10,000 recalls in 2,100 projects and 4,400 imports of old stores. After the change of the failure names we did this again for the error class (40,000 texts) and the command class (24,000 commands), and after the change for several files with 6,644 recalls, 1,157 of them with more than one file. No difference was left.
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

One hook call on the pinned graph, from start to end of the process, median of 11 on a laptop:

| Call | AgentsMesh 0.44 | Oncebit 0.5.0 |
| --- | ---: | ---: |
| Before an edit, with recall | 227 ms | 16 ms |
| Before a command that no lesson matches | 192 ms | 3 ms |

The time varies by machine and load. Run `node --test tests/reference/recall.test.mjs` with the inputs below to measure yours.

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

All tests work on copies in the temporary folder. To check the packaged program, run `ONCEBIT_BIN="$PWD/bin/macos-arm64/oncebit" ./scripts/check.sh`. Verify the files with `shasum -a 256 -c SHA256SUMS`. The [port guide](docs/agentsmesh-port.md#how-the-comparison-works) explains the golden files and the wide rounds.

## Not verified

- **Linux and Windows.** The code has branches for both. Nobody has built or run them.
- **Rust 1.85.** It is the oldest version we aim for. Only 1.90 was used.
- `rustfmt` and `clippy` were not available.
- **The effect on agents.** Equal advice was proven, not better work. A few real sessions on 25 December 2026 show only that the parts work together. Two Claude Code sessions at the same time each got the rule before their edit. After a failure, one saved a lesson at the first try. One Codex session asked for rules in the shell, but saved no lesson after its failure. On 26 December, 32 runs of Claude Code and Codex called one of the two programs 137 times, and no call was refused. All 11 queries with several files worked, and all 14 lessons with a new topic were saved at the first try. After `/compact` in the sandbox of Claude Code, the rule came back. The comparison on historical tasks in the [roadmap](ROADMAP.md) is still open.
- Long use by a team, remote CI and network drives.
