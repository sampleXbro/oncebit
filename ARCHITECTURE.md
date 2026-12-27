# Oncebit architecture

**Decision for 0.5.0** — One Rust library with two independent parts and thin programs around it. The **lessons** are the product: rules for coding agents with recall, capture, hooks and merges. The **exact index** is a small functional core for programs. They share no state, only the crate.

The lessons answer a question of coding agents. **What did this team learn that matters for the next step?** The exact index answers a narrower one for a caller that knows which files, functions or checks a change touches. **Which corrections apply, and why?**

## Parts and their dependencies

The arrows show which part uses which. The Rust compiler builds the library and the program as separate targets in one Cargo package. There are no external crates and no unsafe code.

```mermaid
flowchart TD
    Agent["Coding agent"] -->|"hook event"| CLI["oncebit program"]
    Agent -->|"MCP"| MCP["src/mcp"]
    Git["Git"] -->|"merge driver"| CLI
    Host["Node.js host"] --> Node["Node adapter"]
    Node -->|"starts"| CLI
    CLI --> MCP
    CLI --> Commands["src/cli"]
    CLI --> Exact["Exact index: model, index, format"]
    Commands --> Lessons["src/lessons"]
    MCP --> Lessons
    Lessons --> Sys["src/sys: files, locks, Git"]
    Lessons --> Js["src/js: JSON, text, dates"]
    Lessons -->|"reads and writes"| Graph[".oncebit"]
    Npm["npm package"] -->|"starts"| CLI
    Embed["Rust application"] --> Exact
    Embed --> Lessons
```

| Responsibility | Change here | Boundary |
| --- | --- | --- |
| Exact index: types and invariants | [lib.rs](src/lib.rs), [model.rs](src/model.rs) | Re-export `Lesson`, `Query`, `Index`, `Match`, `Reason` and `Error`. Keep target keys and collection layouts private. |
| Exact index: candidates and order | [index.rs](src/index.rs) | Read typed keys, consolidate hits and return borrowed lessons. No filesystem, process, clock or session access. |
| Exact index: records | [format.rs](src/format.rs) | Convert UTF-8 text to and from an index. Construct records through the same validated builders as embedded callers. |
| Exact index: commands and storage | [main.rs](src/main.rs), [exact.rs](src/exact.rs), [output.rs](src/output.rs), [storage.rs](src/storage.rs), [project_index.rs](src/project_index.rs), [projection.rs](src/projection.rs) | The `index` commands: bound reads, publish standalone writes, read the snapshot or its sources, encode JSON. |
| Lessons: rules and matching | [src/lessons](src/lessons/mod.rs) | Matching, ranking, validation, capture, curation and merging are plain functions over a graph. Only `graph`, `git`, `logs`, `session`, `init`, `hook` and `union` read and write files, through `src/sys`. `capture`, `matching`, `glob` and `recall` only ask whether a path exists, where a link leads and what the settings say. |
| All commands | [commands.rs](src/cli/commands.rs), [spec.rs](src/cli/spec.rs) | One table with every command, option, short form and older form. [parse.rs](src/cli/parse.rs), [check.rs](src/cli/check.rs), [help.rs](src/cli/help.rs) and the [command reference](docs/commands.md) are made from it. |
| Lessons: commands and server | [src/cli](src/cli/mod.rs), [src/mcp](src/mcp/mod.rs) | Turn arguments and messages into calls, and answers into text or JSON. No rule of the feature lives here. |
| Lessons: the place of the files | [place.rs](src/lessons/graph/place.rs) | `.oncebit/`, or the folder that a host chose for this run, and the names of the files in it. The file that marks a project of the host. [root.rs](src/lessons/graph/root.rs) finds the project. |
| What a host program sets | [host.rs](src/host.rs), [cli/host.rs](src/cli/host.rs) | The command and the program that our texts name, and the four options `--root`, `--folder`, `--as` and `--marker`. They are taken once, before anything else runs. |
| Lessons: the setup of agents | [src/lessons/init](src/lessons/init/mod.rs) | [agents.rs](src/lessons/init/agents.rs) says where each agent looks. [hooks_json.rs](src/lessons/init/hooks_json.rs) and [instructions.rs](src/lessons/init/instructions.rs) change only our own entries and block. [entry.rs](src/lessons/init/entry.rs) knows every form of our entry. |
| The shared base | [src/js](src/js/mod.rs), [src/sys](src/sys/mod.rs) | JSON, text, dates and patterns with the results of JavaScript; files, locks, processes and Git. |
| Install and release | [install.sh](install.sh), [install.ps1](install.ps1), [packaging](packaging), [scripts](scripts), [workflows](.github/workflows) | A release is built from a tag, never from this checkout. The npm packages hold the same programs as the archives. Nothing here is part of the library. See [releasing](docs/releasing.md). |
| Website | [website](website/README.md) | Static pages from Markdown, built without dependencies. The manual, the command reference and the changelog on the site are the files of this repository. |
| Node adapter | [adapters/node](adapters/node/index.mjs) | Validate the v2 schema and links, publish the snapshot, start a trusted program with input, exit code and stable errors, and merge eligible rows. Keep the public [TypeScript declarations](adapters/node/index.d.mts) and the [types of the answers](adapters/node/answers.d.mts) aligned. |

## Storage and ownership

| Data | Writer | Lifetime and recovery |
| --- | --- | --- |
| `.oncebit/lessons.json` | The commands and `oncebit mcp` | The graph with the rules, reviewed in Git. Each writer takes the same lock, checks the whole graph and replaces the file in one step. |
| `*.jsonl` in the same folder | Recall, hooks and capture | Local logs, ignored by Git, bounded in size. Safe to delete. |
| Session files in the temporary folder | Recall and hooks | Which lessons a session has seen. They expire on their own. |
| Hooks, instructions and the skill `oncebit` of each agent | `oncebit init`, only its own entries and its marked block | The text around them belongs to the user. |
| Standalone `*.oncebit` store | Standalone commands or an embedding application | User-owned durable data. The program acquires a sibling lock, validates the old store, writes and syncs the replacement, then renames it. |
| `.oncebit/links.json` | Repository contributors through review | Optional associations from lesson IDs to files, symbols and checks. |
| `.oncebit/cache/project.idx` | Node sync adapter | Local to the working tree. Ignore in Git. Recreate it from its two sources. |

The snapshot of the exact index leaves out unsupported triggers and some evidence. **Never reconstruct the shared graph from it.** Standalone teaching has no path into the shared graph.

## How a lesson reaches an agent

1. The agent is about to edit a file or run a command. Its tool sends the event to `oncebit hook`.
2. The hook finds the project of the touched file. For a command it first asks a small cache whether any lesson could match at all, so that most commands cost only a few milliseconds.
3. Matching tests every trigger under a fixed work budget. Lessons that this session has seen are removed, then the rest are ranked and cut to the limit and the token budget.
4. The hook prints the rules in the format of the tool and records only what it printed as shown.
5. When the action fails, the hook records the failure. It shows the rules that name this error, if there are any, and reminds the agent to capture a lesson. A repeat of the same failure brings the rule back. Codex does not report failures, so there this step is left to the agent.

On any problem the hook prints nothing and ends with success. A broken graph gives one notice per session, and so does a line that a host adds with `--notice`.

## Exact index: two read paths

**Embedded Rust.** Construct an index with `Index::parse` or `Index::teach`. Reuse it across requests. Build one query for the entire edit. `Index::recall` returns the best distinct lessons up to the supplied limit. See [the example](examples/embed.rs).

**A Node.js host.** During an edit the host computes its ordinary candidates and calls `augment` with the current validated graph. The program checks the snapshot against the graph and the links. It uses the snapshot while it is current, else it reads both sources directly. The adapter takes the rule text from the graph of the host. A failed lookup leaves ordinary advice available with a warning.

For example, the [reviewed links](examples/links.json) attach one rule to a function and to a separate test file. An edit to the named function promotes the rule. A sibling function in the same source file does not. A file-only edit to the reviewed test still promotes it.

### Why there are two limits

A standalone caller can ask for the first two hits. The integration must first exclude IDs the host already showed. If the order is A, B, C and A and B have been shown, the answer is C. Truncating to two inside Rust would lose C.

`Index::linked_candidates` returns every match for reviewed targets in order and excludes copied file triggers. The program serializes only their IDs. The host applies eligibility, deduplication and the row cap, then enforces its token budget when rendering. The lessons feature follows the same rule inside one program: it removes shown lessons before it ranks and cuts.

## Scaling and concurrency

**Exact index.** Each target key maps to a list of lesson offsets. Keys within one lesson are unique. A single matching list needs no deduplication map. With several lists, a query-local map keeps the best reason per lesson. Failed checks outrank qualified symbols, which outrank exact files. Within a reason, prefer the target shared by fewer lessons, then sort by ascending ID. Hash iteration and insertion order cannot break a tie.

For **Q** query keys, **T** indexed keys, **P** matching offsets, **U** unique hits and **K** returned hits, a bounded read takes expected work proportional to `Q log(T + 1) + P + U + K log(K + 1)` for bounded key lengths. Additional memory grows with U. When all linked candidates are requested, K equals U.

- **Many readers.** A Rust host can share an immutable `Arc<Index>`. Each query owns its temporary results. Mutations require exclusive access.
- **Changing inputs.** A long-lived host can build a replacement off the read path, validate it, then swap references under a short lock.
- **Many repositories.** Keep one index per worktree and source revision. Never key a shared cache solely by lesson ID or branch name.
- **Large stores.** The program and the sync adapter limit each input to 32 MiB. The [scale probe](examples/scale.rs) measures in-memory queries only.

**Lessons.** Every command reads the graph fresh, so there is no server to keep in step. The hook reads the outcome log once and does only the work that its answer needs ([decision 22](docs/decisions.md)). A query tests all triggers in stored order. Glob and command patterns share a fixed budget of steps, so a large or hostile graph costs a bounded time. Writers wait for each other at the lock, shared by all processes. A lock older than a minute, or of a process that has ended, is taken over.

## How to extend the design

1. **Behavior of lessons.** Write the expected result first: a test, a case in [tests/golden](tests/golden) or a [scenario](tests/parity/scenarios). A change of the graph, the lock, the logs or the session files needs a dated [decision](docs/decisions.md), because an older Oncebit may work in the same project.
2. **New command or option.** Add it to the table in [commands.rs](src/cli/commands.rs). Then write the command reference anew: the test [commands_doc.rs](tests/commands_doc.rs) says how.
3. **New trigger of the exact index.** Define its semantics in the model. Add matching and precedence in the index. Update the codec, the projection and the adapter only when the target has a lossless representation. Test positive, nearby negative and mixed-order cases.
4. **New agent.** Add it to [agents.rs](src/lessons/init/agents.rs) and teach the hook its events. Without hooks the [MCP server](docs/lessons.md#use-the-mcp-server) is enough.
5. **New host of the exact index.** Adapt its events to the public query types or the command line. Compare with the same fixtures before adding a second transport.
6. **New persistence backend.** Add a loader and writer outside the ranking engine. Introduce a shared interface when two implementations need it. Preserve stable IDs, validate migrations against the full source and exercise rollback.

The [compatibility contracts](docs/contracts.md) define what consumers can rely on. The [decision record](docs/decisions.md) explains when to revisit these boundaries. The [roadmap](ROADMAP.md) lists what is open.
