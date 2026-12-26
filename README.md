# Oncebit

**Teach a fix once. Recall it where it matters.**

Oncebit 0.5.0 is a local Rust program and library that remembers corrections for coding agents. It needs no external Rust crates, no network and no model calls. It has two parts:

| Part | What it does |
| --- | --- |
| **[Lessons](docs/lessons.md)** | The complete lessons feature of AgentsMesh 0.44: one shared graph, recall by file, command and task, capture, curation, agent hooks, an MCP server and Git merges. It reads and writes the same files as AgentsMesh. |
| **[Exact index](#the-exact-index)** | Recall by exact file, function or failing check ID, from a small standalone store or as an addition to the results of AgentsMesh. |

The name plays on “once bitten” and a bit of knowledge retained by the repository. This is an unpublished prototype. No registry or trademark rights have been reserved, and no license has been chosen yet.

## Start here

- [Lessons guide](docs/lessons.md): set up a project, recall, capture, hooks, MCP, teams, and the way back to AgentsMesh.
- [Architecture](ARCHITECTURE.md) explains the library, the program, the adapter and who owns which file.
- [AGENTS.md](AGENTS.md) gives contributors a quick guide to changes and checks. [The port guide](docs/agentsmesh-port.md) maps every part of the host to ours.
- [Compatibility contracts](docs/contracts.md) and [design decisions](docs/decisions.md) describe what to preserve and when to revisit a choice.
- [Validation](VALIDATION.md) lists what was tested and what was not.
- The [roadmap](ROADMAP.md) shows what is done and what is open.

## Install

On Apple Silicon use the program in `bin/macos-arm64/`. It is linker-signed and has not been notarized. On other systems build it with stable Rust 1.85 or newer. Only macOS arm64 has been tested.

```sh
cargo build --offline --locked --release    # writes target/release/oncebit
```

Copy the program to a folder on your PATH, because hooks and Git start it by its plain name. Then check it:

```sh
oncebit --version
```

## Lessons in two minutes

```sh
cd your-project
oncebit init --lessons

oncebit lessons add "Normalize paths in command output to forward slashes" \
  --topic windows-paths --new-topic --topic-summary "Paths on all systems" \
  --trigger-file "src/cli/*.ts"

oncebit lessons query --file src/cli/print.ts
```

The last command prints the rule. With the hooks in place your agent gets it without asking. Read [the guide](docs/lessons.md) for the hooks, the MCP server and work in a team.

## Upgrade from 0.1.2

Replace the program and the whole adapter folder together. Rust imports, commands, stores, the snapshot format and the Node.js entry point stay compatible. New or different:

- **Lessons.** `oncebit lessons`, `oncebit init --lessons` and `oncebit mcp` are new. Nothing writes to the AgentsMesh graph until you use them.
- **No stale index.** `recall --agentsmesh` and `candidates --agentsmesh` read the graph and the links directly when the snapshot is missing, old or damaged. `validate --agentsmesh` still reports it.
- **A link to a retired lesson costs only that link.** `sync` leaves out links to retired or missing lessons and reports them. Before, one such link stopped the whole sync.
- **Sub-folders work.** The program finds the project, and the standalone store of the checkout, from any folder in it.
- **`augment`** keeps every host row when you give no `limit`, ignores files outside the project, accepts absolute paths inside it, and says what really failed.
- **`lessons()`** in the Node.js entry point runs any lessons command and returns its data.

## Build and test

Local tests used Rust 1.90.0 and Node.js 24.22.2 on macOS arm64. The library, the program and `cargo test` need no Node.js. `./scripts/check.sh` runs all checks. These are the single steps:

```sh
cargo test --offline --locked
cargo build --offline --locked --release
cargo run --offline --locked --example embed
node --test tests/adapter.test.mjs
```

Set `ONCEBIT_BIN` to the absolute path of the program if it is not in `target/release`. To use the library directly, add `oncebit = { path = "../oncebit" }` under the dependencies of your project. See [the exact index example](examples/embed.rs) and [the lessons example](examples/lessons.rs).

## The exact index

The first part of Oncebit. A lesson connects a rule to exact files, named functions or failing check IDs. Use it standalone, or let it add reviewed links to the results of AgentsMesh.

```sh
oncebit recall --db examples/checkout.oncebit --file src/checkout.ts --symbol total
```

The first JSON result is `checkout-tax` because it applies to the function. The file-wide currency rule follows it. Replace `total` with `pay` to see only the currency rule.

### Teach a correction

Create a small standalone store. The example uses a fictional checkout project.

```sh
oncebit teach --db demo.oncebit \
  --id checkout-tax --file src/checkout.ts --symbol total \
  --check checkout.sum-before-rounding \
  --rule "Round the total after summing line items." \
  --evidence "checkout.test.ts, fractional line items"

oncebit validate --db demo.oncebit
oncebit recall --db demo.oncebit --check checkout.sum-before-rounding
```

Without `--db` the program uses the nearest `lessons.oncebit` at or above your folder, or makes one at the top of the checkout. Use a new ID for a new rule. Teaching fails on duplicate IDs, missing evidence, malformed stores or empty scope. The CLI writes a sibling lock file and atomically renames it over the standalone store after validation. If a process crashes, inspect the lock and recover it only after confirming the writer has stopped. Commit reviewed standalone stores to Git if you want to share them. Exclude lock files.

A file plus a symbol is a scoped target. To include a separate file-only fallback, pass another `--file` without `--symbol`. A named check is a separate matching signal. Use unique, repository-qualified check IDs. Check names and evidence are opaque data. Oncebit neither executes the tests nor verifies that a repair caused them to pass.

#### Selection rules

1. Build one query for the entire edit. Repeat `--file PATH [--symbol NAME]` and `--check ID` as needed.
2. Prefer an exact failed check, then a symbol in its defining file, then an exact file. For equal match types, the least shared target wins. ID breaks remaining ties.
3. Return a lesson once, with its strongest reason, before applying the limit. The public `recall` command defaults to three rows and accepts limits from 1 to 100. A successful no-match prints `[]`. An error is reported on stderr with exit code 2.

Matching is case-sensitive. Supply repository-relative paths. Backslashes are normalized and traversal is rejected. No filename inference, AST parsing or automatic relocation is performed. The caller must supply symbol names. The in-memory index holds a posting list for each target, so repeated queries need only visit matching lists. Standalone files use the tab-separated `oncebit-v1` format illustrated by [checkout.oncebit](examples/checkout.oncebit). Stores and input files are limited to 32 MiB each.

### Connect to AgentsMesh 0.44

The Node.js adapter reads the v2 graph at `.agentsmesh/lessons/lessons.json` and never writes it. It has no runtime npm dependencies. Use it when a Node.js host builds the final answer for the agent. Without such a host, `oncebit lessons` is all you need.

**Scope matters.** The exact index holds the literal paths of active lessons and the reviewed links. Globs, command patterns, keywords, always-on rules, ranking, sessions and token limits belong to ordinary recall, in AgentsMesh or in `oncebit lessons`. A miss in the exact index must never suppress ordinary recall. `oncebit lessons query` and the hook do not read the links, so their answers equal those of AgentsMesh. The [port guide](docs/agentsmesh-port.md) says which version that is.

#### 1. Add reviewed links

Create or extend `.oncebit/links.json` in the target project. The following example is specific to the [AgentsMesh snapshot](https://github.com/sampleXbro/agentsmesh/tree/a79e3c032f52a99a4997a9d332109f44edef707d). Other projects should use their own active lesson IDs and real symbols.

```json
[
  {
    "id": "link-rebaser-rule-27",
    "file": "src/core/reference/link-token-context.ts",
    "symbol": "shouldRewritePathToken",
    "check": "reference.quoted-paths"
  }
]
```

The check ID is a proposed label. The host must associate it with the relevant test result. The [full example](examples/agentsmesh-links.json) also attaches the rule to the classifier tests. A link to an unknown, retired or always-on lesson is left out, and sync reports it together with links to files that are gone. Correct such links when you see the report. A malformed link stops the sync.

Commit the links if approved. Add `.oncebit/cache/` to the project's ignore rules. The cache is disposable: it only saves the time to read the graph.

#### 2. Sync and query

Set `ONCEBIT_HOME` to the absolute path of this folder. Run from the target repository root.

```sh
node "$ONCEBIT_HOME/adapters/agentsmesh/sync.mjs" .
oncebit validate --agentsmesh
oncebit recall --agentsmesh --file src/core/reference/link-token-context.ts --symbol shouldRewritePathToken
```

`sync` writes only to `.oncebit/cache/agentsmesh.idx`. It reports the counts of active, indexed, explicitly linked and deferred lessons. A lesson with both literal and wildcard triggers can be indexed for only its literal portion. Sync validates the complete v2 input, including topics and records outside the index, before publishing a new snapshot. The bundled offline validator targets the 0.44 graph schema. The integration example also passes the installed host’s `parseGraph` to `sync(root, parseGraph)`. A rejected graph leaves the previous snapshot intact.

Recall uses the snapshot only while it fits both sources and is undamaged. Else it reads the graph and the links directly, with the same result. `validate --agentsmesh` tells you when a new sync is due. The checks find changes and accidental damage. They do not authenticate the content, so never take a cache from a stranger.

#### 3. Enrich existing recall

[Run the integration example](examples/agentsmesh.mjs) in a checkout with the example links and the installed AgentsMesh package. You can provide the path to its built `dist/lessons.js` as a second argument.

```sh
node "$ONCEBIT_HOME/examples/agentsmesh.mjs" "$(command -v oncebit)"
```

The example shows the top IDs before and after enrichment using the actual AgentsMesh query and ranking functions. It writes no session or delivery state. In an existing host, use [the adapter](adapters/agentsmesh/index.mjs) and [TypeScript declarations](adapters/agentsmesh/index.d.mts).

```js
const { lessons, warning } = await augment(normalCandidates, validatedGraph, {
  binary: trustedAbsoluteBinaryPath,
  root: repositoryRoot,
  files: [{ file: changedPath, symbol: changedFunction }],
  failedChecks: failedCheckIds,
  seen: alreadyShownIds,
  limit: 5,
})
```

Call before committing session state. Supply compact, already filtered `{ id, rule }` candidates. Failed checks rank first, then file-qualified symbols, then explicit file links from `.oncebit/links.json`. Literal paths copied from the graph keep their normal host ranking. A link with a symbol applies only to that symbol. Add a separate file-only link for file-wide advice.

Without `limit` all ordinary rows stay, and up to three promoted rows come before them. The adapter asks `oncebit candidates --agentsmesh` for ranked IDs only. This command accepts the same file, symbol and check targets as `recall`, without a display limit. The Rust equivalent is `Index::linked_candidates`. The host filters unavailable, retired, always-on and seen IDs before taking the requested number of rows. It fills free slots from ordinary candidates, preserving order and removing duplicates. Promoted text comes from the current host graph. The supplied `seen` set is read-only.

If the lookup fails, the adapter returns the ordinary candidates with a warning that names the cause. Apply the host's final size budget, escaping and trust rules, then record only emitted IDs.

#### 4. Call lessons commands from Node.js

```js
import { lessons } from './adapters/agentsmesh/index.mjs'

const answer = await lessons(['query', '--file', changedPath], { binary: trustedAbsoluteBinaryPath, root: repositoryRoot })
```

`lessons` runs one `oncebit lessons` command and returns the data of its `--json` answer. A refused command rejects with its message, `code` and `data`. If the program cannot start, the promise rejects too, so a host can fall back to its own recall.

## Limits

- A lesson is advice. Neither a rule nor a check ID gives authority to run a command or change CI policy.
- Reviewed links need care after a refactoring. Oncebit reports links to files that are gone. It cannot see that a function changed its meaning.
- Only macOS on Apple Silicon has been tested. Linux and Windows code paths exist and have not run.
- See [validation](VALIDATION.md) for what was tested. The next experiment should compare repaired triggers with symbol links on held-out tasks, measuring first-patch failures and false positives.
