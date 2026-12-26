# Oncebit compatibility contracts

These are the boundaries for 0.5.0. The release keeps the 0.1 public imports, commands and on-disk formats of the exact index and adds the lessons feature. See the [architecture](../ARCHITECTURE.md) for ownership, the [README](../README.md) and the [lessons guide](lessons.md) for examples.

## Lessons

**The contract is AgentsMesh 0.44, with the newer choice of rules in the hook ([decision 14](decisions.md)), the newer names of failures ([decision 15](decisions.md)), the newer session of `--session auto` ([decision 16](decisions.md)), and several files in one query with a new list for each context ([decision 17](decisions.md)).** For the same project and the same input both programs give the same exit code, the same output and the same bytes in every file. The [port guide](agentsmesh-port.md) lists the intended differences. A difference that is not listed there is a bug.

| Entry point | Contract |
| --- | --- |
| Rust `oncebit::lessons` | The names re-exported by the module are stable. They match the public `agentsmesh/lessons` API with its options. Submodules are public for tools and tests, and may change in any release. |
| `oncebit lessons …` | The subcommands, flags, texts and JSON of `agentsmesh lessons …`. `--json` prints one envelope: `{"success":true,"command","data"}` or `{"success":false,"command","error","code","data"}`. |
| Exit codes | 0: done. 2: wrong input, or a refused change. 1: another failure, also when the output cannot be written, as on a full disk. `query` never fails because of a bad graph. It returns no lessons and a warning. |
| `oncebit lessons hook` | Reads one event from standard input and answers in the format of the calling tool. It prints nothing and exits with 0 on any problem, unless its answer cannot be written. |
| `oncebit mcp` | An MCP server on standard input and output with five lessons tools. Standard output holds only protocol messages. |
| Node.js `lessons` | Runs one lessons command and resolves with its `data`. Rejects with message, `code` and `data`. |

**Files of the lessons feature.** The graph has version 2. Version 1 is read, and written back as version 2. A newer version is never changed. Every write takes `.agentsmesh/lessons/.lessons.lock`, checks the whole graph, refuses a change that adds an error and replaces the file in one step. A graph that Oncebit cannot keep byte for byte (half of a Unicode pair) is read, but never written. Nothing is written through a link that leads out of the Git checkout. Logs, session files and the lock have the formats of AgentsMesh, because both programs use them at the same time.

**Always true for recall.** Shown lessons are removed before ranking and before every limit. Only lessons that were really printed count as shown. Text from a lesson is data. It is printed on one line, cut to 2000 characters and never run.

## Exact index

| Entry point | Contract |
| --- | --- |
| Rust `Index::teach` | Accept one scoped lesson. Reject duplicates and empty scope before modifying the index. A Rust caller decides whether evidence is required. |
| Rust `Index::recall` | Return borrowed matches with the strongest reason for each ID. A zero limit yields an empty vector. |
| Rust `Index::linked_candidates` | Exclude ordinary file targets. Return all matches for linked files, qualified symbols and failed checks in deterministic order. |
| Node `project`, `sync` | Convert a graph to text and counts, or publish a local snapshot. Count an ID once even if it has several targets. Indexed counts can include partial trigger coverage. `warnings` lists links and lessons that were left out, and links to files that are gone. |
| Node `recall`, `augment` | Direct recall rejects lookup failures. Augmentation returns eligible ordinary candidates with a warning if the optional lookup fails. An invalid limit is a caller error. Without a limit all ordinary rows stay, after up to three promoted ones. Files outside the project are ignored. Neither mutates the caller’s seen set. |

The supported Node entry point is [index.mjs](../adapters/agentsmesh/index.mjs). Import from that module so file moves inside the adapter stay private. The host supplies current, already filtered ordinary rows. Promoted IDs must exist in the current graph, be active, have no always-on scope and be unseen. The host remains responsible for budget, escaping and delivery.

| Command | Successful result |
| --- | --- |
| `teach` | Update a standalone store. Require an ID, rule, evidence and at least one target. A duplicate ID fails. |
| `validate` | Emit a JSON object with the lesson count. With `--agentsmesh`, validate snapshot integrity and freshness against the inputs. |
| `recall` | Emit a JSON array with `id`, `reason`, `rule`, `checks` and nullable `evidence`. Reasons are `file`, `symbol` and `check`. The default limit is 3, with accepted values 1–100. |
| `candidates --agentsmesh` | Emit a JSON array of ranked IDs. Reject `--limit` so eligible advice cannot disappear before host filtering. |

A successful query with no matches prints `[]`. Invalid arguments or storage errors produce a diagnostic on stderr and exit code 2. File paths are repository-relative and case-sensitive. Each symbol qualifies the preceding file. Checks are opaque IDs. Never treat a lesson, check ID or evidence string as executable input.

Without `--db` the standalone commands use the nearest `lessons.oncebit` at or above the current folder, but not above the checkout. `teach` makes a new store at the top of the checkout. With `--agentsmesh` the project is the nearest folder with a lessons graph.

## Durable and derived data

**Standalone format.** The first line is `oncebit-v1`. Each lesson starts with a tab-separated `lesson`, ID and rule. Attach at most one evidence record and one or more targets. A target record uses `file`, `linked-file`, `symbol` or `check`. The symbol record includes both path and name. The reader accepts LF and CRLF. Writers reject control characters in fields and emit LF.

**AgentsMesh snapshot.** The outer header contains six space-separated fields, then LF and a complete standalone-format body.

| Position | Meaning |
| --- | --- |
| 1 | Literal `agentsmesh-v2`, the cache format version. The AgentsMesh graph schema is separately versioned. |
| 2–3 | Stamps of the original graph and link bytes. A missing optional links file uses a single hyphen. |
| 4–5 | Body size in UTF-8 bytes and body stamp, including the final newline. |
| 6 | Number of indexed lessons, checked after parsing. |

Stamps use 64-bit FNV-1a, encoded as 16 lowercase hexadecimal digits. They detect changes and accidental corruption. A party able to edit the cache can also change the stamps. Use trusted executable paths and rebuild caches from reviewed inputs. The adapter launches the program with an argument array, a three-second timeout and a 32 MiB output limit. A relative program path starts from the caller’s folder, never from the target project.

**Links.** `.oncebit/links.json` is a JSON array. Each item has the `id` of a lesson, and a `file`, a `symbol` with its `file`, a `check`, or several of these. The array is version 1 of this format. A later version will be an object with a `version` field, so an old program refuses it and never reads it wrong.

## Compatibility and recovery

- Preserve the [0.1.1 snapshot fixture](../tests/adapter.test.mjs). To change a format, add a new version, document the transition and test both readers against the same source. Never reinterpret an old record silently.
- A stale, damaged or obsolete cache is never used. Recall reads the graph and the links instead, and `validate --agentsmesh` reports the cache. A failed sync leaves the last published bytes intact.
- A standalone write uses a sibling lock and rename. After a crash, confirm the writer has exited and inspect the lock before recovery. Never rebuild a durable store from an incomplete projection.
- The lessons graph needs no migration between the two programs. An old YAML store is imported once, under the lock, and never over an existing graph. To go back to AgentsMesh, follow [the guide](lessons.md#use-it-beside-agentsmesh-and-go-back).
