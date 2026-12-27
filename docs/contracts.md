# Oncebit compatibility contracts

These are the boundaries for 0.5.0. The release keeps the 0.1 public imports, commands and on-disk formats of the exact index and adds the lessons feature. The [command reference](commands.md) lists every command, option and MCP field. See the [architecture](../ARCHITECTURE.md) for ownership, the [README](../README.md) and the [lessons guide](lessons.md) for examples.

## Lessons

**Oncebit is the specification** ([decision 27](decisions.md#27-oncebit-is-its-own-product-27-december-2026)). `agentsmesh lessons` is the same feature. For the same project and the same input both programs give the same exit code, the same output and the same bytes in every file. The [port guide](agentsmesh-port.md) lists the intended differences. A difference that is not listed there is a bug.

| Entry point | Contract |
| --- | --- |
| Rust `oncebit::lessons` | The names re-exported by the module are stable. They match the public `agentsmesh/lessons` API with its options. Submodules are public for tools and tests, and may change in any release. |
| `oncebit …` | The commands and options of the [command reference](commands.md). The names and the short forms are stable, and so are the [older forms](commands.md#older-forms). The texts for people may change. `--json` prints one envelope: `{"success":true,"command","data"}` or `{"success":false,"command","error","code","data"}`. |
| Exit codes | 0: done. 2: a missing or malformed argument, or a change that would break the graph. 1: another failure, also an id that does not exist, and output that cannot be written, as on a full disk. `query` never fails because of a bad graph. It returns no lessons and a warning. |
| `oncebit hook` | Reads one event from standard input and answers in the format of the calling tool. It prints nothing and exits with 0 on any problem, unless its answer cannot be written. |
| `oncebit mcp [--root <path>]` | An MCP server on standard input and output with five lessons tools. Standard output holds only protocol messages. The names of the tools and fields are stable, and older field names are accepted. It serves the project of `--root`, else of the working folder, else of `CLAUDE_PROJECT_DIR`. A `--root` that is not a folder, an unknown flag and an extra word end it with exit code 2. |
| Node.js `lessons` | Runs one lessons command and resolves with its `data`. Rejects with message, `code` and `data`. |

**Files of the lessons feature.** They are in `.oncebit/`, or in `.agentsmesh/lessons/` for a project of AgentsMesh ([decision 28](decisions.md#28-a-folder-of-its-own-and-nothing-moves-27-december-2026)). The form is the same in both. The graph has version 2. Version 1 is read, and written back as version 2. A newer version is never changed. Every write takes `.lessons.lock` in that folder, checks the whole graph, refuses a change that adds an error and replaces the file in one step. A graph that Oncebit cannot keep byte for byte (half of a Unicode pair) is read, but never written. Nothing is written through a link that leads out of the Git checkout. Logs, session files and the lock have the formats of AgentsMesh, because both programs use them at the same time.

**Always true for recall.** Shown lessons are removed before ranking and before every limit. Only lessons that were really printed count as shown. Text from a lesson is data. It is printed on one line, cut to 2000 characters and never run.

## Exact index

| Entry point | Contract |
| --- | --- |
| Rust `Index::teach` | Accept one scoped lesson. Reject duplicates and empty scope before modifying the index. A Rust caller decides whether evidence is required. |
| Rust `Index::recall` | Return borrowed matches with the strongest reason for each ID. A zero limit yields an empty vector. |
| Rust `Index::linked_candidates` | Exclude ordinary file targets. Return all matches for linked files, qualified symbols and failed checks in deterministic order. |
| Node `project`, `sync` | Convert a graph to text and counts, or publish a local snapshot. Count an ID once even if it has several targets. `partial` counts the indexed lessons that also have a glob, a command or a keyword, which only `oncebit query` can match. `warnings` lists links and lessons that were left out, and links to files that are gone. |
| Node `recall`, `augment` | Direct recall rejects lookup failures. Augmentation returns eligible ordinary candidates with a `warning` if the optional lookup fails. What the program says about broken links or a damaged snapshot comes as `warning` too. Without `.oncebit/links.json` it starts no program. An invalid limit is a caller error. Without a limit all ordinary rows stay, after up to three promoted ones. Files outside the project are ignored. Neither mutates the caller’s seen set. |

The supported Node entry point is [index.mjs](../adapters/agentsmesh/index.mjs). Import from that module so file moves inside the adapter stay private. The host supplies current, already filtered ordinary rows. Promoted IDs must exist in the current graph, be active, have no always-on scope and be unseen. The host remains responsible for budget, escaping and delivery.

| Command | Successful result |
| --- | --- |
| `index add` | Update a standalone store. Require an ID, rule, evidence and at least one target. A duplicate ID fails. |
| `index validate` | Emit a JSON object with the lesson count. With `--project`, validate snapshot integrity and freshness against the inputs. |
| `index query` | Emit a JSON array with `id`, `reason`, `rule`, `checks` and nullable `evidence`. Reasons are `file`, `symbol` and `check`. The default limit is 3, with accepted values 1–100. |
| `index candidates --project` | Emit a JSON array of ranked IDs. Reject `--limit` so eligible advice cannot disappear before host filtering. |

A successful query with no matches prints `[]`. Invalid arguments or storage errors produce a diagnostic on stderr and exit code 2. File paths are repository-relative and case-sensitive. Each symbol qualifies the preceding file. Checks are opaque IDs. Never treat a lesson, check ID or evidence string as executable input.

The older names `teach`, `validate`, `recall` and `candidates` and the option `--agentsmesh` keep working.

Without `--db` the standalone commands use the nearest `lessons.oncebit` at or above the current folder, but not above the checkout. `index add` makes a new store at the top of the checkout. With `--project` the project is the nearest folder with a lessons graph.

## Durable and derived data

**Standalone format.** The first line is `oncebit-v1`. Each lesson starts with a tab-separated `lesson`, ID and rule. Attach at most one evidence record and one or more targets. A target record uses `file`, `linked-file`, `symbol` or `check`. The symbol record includes both path and name. The reader accepts LF and CRLF. Writers reject control characters in fields and emit LF.

**AgentsMesh snapshot.** The outer header contains six space-separated fields, then LF and a complete standalone-format body.

| Position | Meaning |
| --- | --- |
| 1 | Literal `agentsmesh-v2`, the cache format version. The AgentsMesh graph schema is separately versioned. |
| 2–3 | Stamps of the original graph and link bytes. A missing optional links file uses a single hyphen. |
| 4–5 | Body size in UTF-8 bytes and body stamp, including the final newline. |
| 6 | Number of indexed lessons, checked after parsing. |

Stamps use 64-bit FNV-1a, encoded as 16 lowercase hexadecimal digits. They detect changes and accidental corruption. A party able to edit the cache can also change the stamps. Use trusted executable paths and rebuild caches from reviewed inputs. The adapter launches the program with an argument array, a three-second timeout and a 32 MiB output limit. A relative program path starts from the caller’s folder, never from the target project. A bare name is looked up on PATH. On Windows the adapter does that itself, because the system would look into the project first.

**Links.** `.oncebit/links.json` is a JSON array. Each item has the `id` of a lesson, and a `file`, a `symbol` with its `file`, a `check`, or several of these. The array is version 1 of this format. A later version will be an object with a `version` field. Oncebit refuses it with a clear message and never reads it wrong. `oncebit validate` reports `LINKS_UNREADABLE`, `LINK_INVALID`, `LINK_UNAVAILABLE`, `LINK_FILE_MISSING` and `LINK_SYMBOL_MISSING` as warnings. The lookups leave a malformed link out and name it on standard error. `sync` refuses the file. Only a regular file of at most 32 MiB is read, never a pipe or a device.

**Which graphs `sync` takes.** `sync` reads graphs of version 2 only and checks every field. The Rust reader also takes version 1. Both leave out a lesson that the index cannot hold, and a trigger that does not exist, and `sync` names them.

## Compatibility and recovery

- Preserve the [0.1.1 snapshot fixture](../tests/adapter.test.mjs). To change a format, add a new version, document the transition and test both readers against the same source. Never reinterpret an old record silently.
- A stale, damaged or obsolete cache is never used. Recall reads the graph and the links instead, and `index validate --project` reports the cache. A failed sync leaves the last published bytes intact.
- A standalone write takes the folder `<store>.lock` beside the store, writes `<store>.tmp` and renames it. Two writers wait for each other. The lock of a process that has ended is taken over at once, any other one after a minute, so a crash needs no work by hand. A read-only store is refused before anything is written. A new store gets the mode of every new file (umask), an old one keeps its mode. If `<store>.lock` is a file, an older version of Oncebit made it: delete it when no `oncebit index add` is running. Never rebuild a durable store from an incomplete projection.
- The lessons graph needs no migration between the two programs. An old YAML store is imported once, under the lock, and never over an existing graph. To go back to AgentsMesh, follow [the manual](lessons.md#use-it-with-agentsmesh).
