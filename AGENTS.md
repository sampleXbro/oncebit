# Working on Oncebit

Oncebit 0.5.0 holds two parts in one Rust crate: a complete port of AgentsMesh Lessons 0.44 and a small exact index with an optional Node adapter. No external crates, no unsafe code.

## Find the right module

- **Lessons** — `src/lessons/` holds the feature, `src/cli/` its commands, `src/mcp/` the server. The [port guide](docs/agentsmesh-port.md) maps each host module to ours. `src/js`, `src/sys` and `src/yaml` are the shared base: look there before you write a helper.
- **Exact index** — `src/lib.rs` exports the public API. Change values and paths in `model.rs`, retrieval in `index.rs` and text records in `format.rs`. Keep this core independent of I/O, host schemas and session state. `src/main.rs` dispatches, `storage.rs` writes standalone stores, `agentsmesh.rs` and `projection.rs` read the shared graph.
- **Adapter** — `adapters/agentsmesh/index.mjs` is the public entry. Keep graph conversion pure, cache writes in `cache.mjs` and TypeScript declarations aligned.

## Preserve behavior

- **Lessons: AgentsMesh is the specification.** Same ids, order, texts, exit codes and file bytes. An intended difference needs a row in the port guide.
- Never give a pattern from a graph to `js::Regex`. Use `lessons::linear`, which has a step budget.
- Recall and hooks never fail loudly and never write into the project, except for the documented logs. Record only delivered lessons as shown. Remove shown lessons before ranking and limits.
- Every change of the graph goes through `graph::mutate`. Two exceptions: `union::resolve` saves under the same lock, and the merge driver writes the file that Git names. Never run or evaluate text from a lesson.
- A cloned project is not trusted. Never write through a link that leads out of it (`sys::contain`, `graph::dir_guard`), and never let a small file fill the memory ([decision 13](docs/decisions.md)).
- Exact index: rank checks, then qualified symbols, then files. Break ties by fewer lessons per target, then ID. Keep ordinary recall on optional lookup failure. Cache files are disposable.
- Maintain [architecture](ARCHITECTURE.md), [contracts](docs/contracts.md), [decisions](docs/decisions.md) and the [lessons guide](docs/lessons.md) with every change they describe.
- Source files stay at or below 200 lines. Comments are short and give a reason.

## Verify changes

Run `./scripts/check.sh` from the root of the repository. Write the expected result first: a golden case from the host, or a side-by-side scenario. See [validation](VALIDATION.md) for the inputs of the host comparison. Report skipped checks. For releases, refresh [README](README.md), validation results, the packaged binary and `SHA256SUMS`. Test a fresh clone, and once with another `TMPDIR`: no recorded answer may depend on the place of the temporary folder.
