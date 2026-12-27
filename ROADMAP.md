# Oncebit roadmap

> **Status on 27 December 2026, version 0.5.0.** Oncebit is a product of its own now ([decision 27](docs/decisions.md#27-oncebit-is-its-own-product-27-december-2026)), and not only an engine for AgentsMesh. The releases 0.2.0 to 0.5.0 below are built, in one step. The [validation notes](VALIDATION.md) show the evidence for each acceptance test. Open are:
>
> - **0.5.0:** a native Node.js binding. The Node.js entry starts the program instead, see [decision 11](docs/decisions.md).
> - **0.6.0:** tracking functions through refactorings. A part is done: `oncebit validate` names the new path of a renamed file and a linked function that is gone ([decision 19](docs/decisions.md)). Draft lessons from verified repairs are dropped ([decision 20](docs/decisions.md)).
> - **1.0.0:** a rehearsal in a real team, and the comparison on historical tasks described at the end. That comparison also needs a run without any lessons, else it cannot show that lessons help at all. The code, the tests, the installers, the Homebrew formula and the runs on every system are written ([decisions 21 and 23](docs/decisions.md)). They have not run on GitHub yet, so Linux and Windows are not proven. Later: crates.io, winget, a Scoop bucket, and certificates of Apple and Microsoft.
> - **After the first npm release:** AgentsMesh takes `oncebit` as a dependency, and its own copy of the feature, about 130 files, goes away. This needs the published package.
> - **For AgentsMesh.** These improvements exist only here and would help there too: the second half of the merge driver command, a `powershell` key in the hook file for Copilot, the exec form of the Claude Code hooks on Windows, `CLAUDE_PROJECT_DIR` for the MCP server, paths such as `/C:/Users`, locks between Windows and WSL, and a second try for a file that another Windows program holds open. A session folder for each user in `/tmp`, and one form of the drive letter in session names, need a change in both programs at the same time.
>
> The text below is the original proposal, from the time when AgentsMesh was the reference. Its commands and its last paragraph about one writer are history. The [Word copy](ROADMAP.docx) holds the same text without this status.

**Recommendation for Oncebit 0.1.1, 23 December 2026**

Build Oncebit into an independent Rust engine that any coding agent can use. Keep AgentsMesh in charge of shared lessons while the two engines run side by side. Switch one capability at a time after the same tests pass in both engines.

## Where the gap is today

Oncebit can teach a standalone rule and retrieve it by exact file, function or failed check ID. The adapter can promote reviewed links. AgentsMesh still writes the shared graph, handles broader searches and decides what the agent sees.

On the [AgentsMesh 0.44.0 reference graph](https://github.com/sampleXbro/agentsmesh/blob/a79e3c032f52a99a4997a9d332109f44edef707d/.agentsmesh/lessons/lessons.json), Oncebit indexed **330 of 695 active lessons**. Of those, 156 had full trigger coverage and 174 had partial coverage. The remaining 365 had no supported trigger. A lesson found by file can still be missed when an agent runs a command. That makes trigger coverage the first priority.

## Proposed releases

| Release | What to build |
| --- | --- |
| 0.2.0 | Read and write the v2 graph without losing IDs, topics, evidence or history. Support file globs, command patterns, keywords and always-on rules. Add upsert, merge, deprecation, trigger removal and pruning. |
| 0.3.0 | Match the host’s BM25 text ranking, trigger specificity and topic scoring. Enforce token limits, track delivered lessons per session and explain why each result ranked where it did. |
| 0.4.0 | Record failures and outcomes, prompt for corrections, warn on recurring failures and measure lesson effectiveness. Use this history when ranking advice. |
| 0.5.0 | Expose the engine through an MCP server, agent hooks and native Node.js bindings. Keep the CLI available when bindings cannot load. |
| 0.6.0 | Track symbols through refactors using syntax trees and rename history. Draft lessons from verified repairs and queue them for review. |
| 1.0.0 | Verify parity, support migration and rollback, handle Git conflicts and publish tested builds for each supported platform. |

## How to decide when to switch

Use [AgentsMesh Lessons](https://samplexbro.github.io/agentsmesh/cli/lessons/) as the compatibility reference. Pin version 0.44.0 for the first comparison. Keep a second test run against the version AgentsMesh ships when adoption begins. Record intentional behavior changes separately so a new feature cannot hide a regression.

### Release acceptance tests

| Release | Evidence required before moving on |
| --- | --- |
| 0.2.0 | Round-trip the reference graph and compare every trigger association. Exercise edits in a temporary copy. Reject invalid writes without changing the last valid graph. |
| 0.3.0 | Replay the same queries and budgets in both engines. Compare IDs, order and emitted text. With three matches and two already shown, the third must still appear. |
| 0.4.0 | Replay repeated errors and unrelated failures. Confirm that only the matching recurrence overrides session suppression. Count only advice actually delivered. |
| 0.5.0 | Compare results across CLI, MCP, hooks and Node.js. Simulate a missing binary and a damaged cache. Preserve ordinary recall and measure end-to-end latency. |
| 0.6.0 | Follow a unique function move. Flag ambiguous renames. Reproduce the original failure, verify the fix and check a nearby valid case before proposing a shared lesson. |
| 1.0.0 | Rehearse migration, concurrent edits, branch conflicts and rollback. Have the previous reader reopen the restored graph. Run the full suite on every supported platform. |

### How to measure learning

Replay 30–50 historical tasks in fresh sessions with identical models, tools and budgets. Compare current Lessons, Lessons with repaired triggers and Oncebit with reviewed links. Hide later fixes and scoring tests. Track first-patch recurrence, task completion, false warnings and cost per resolved task.

**Adopt Oncebit by default** only when compatibility tests pass and fewer first patches repeat a known mistake without lowering completion. Keep one writer for the shared graph throughout migration. Require separate approval for any check that can block a merge.
