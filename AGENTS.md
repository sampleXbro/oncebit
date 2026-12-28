# Working on Oncebit

Oncebit 0.5.0 gives coding agents the rules that a team has learned. One Rust crate holds two parts: the lessons, which are the product, and a small exact index for programs, with an optional Node.js library. No external crates, no unsafe code.

## Find the right module

- **Commands** — one table in `src/cli/commands.rs` holds every command, option, short form and older form. The parser, the checks and the help read it, and `tests/commands_doc.rs` compares it with [docs/commands.md](docs/commands.md).
- **Lessons** — `src/lessons/` holds the feature, `src/cli/lessons/` its commands, `src/mcp/` the server. `graph/place.rs` alone names the folder `.oncebit/`, and `src/host.rs` the command: write `{ME} init` in a text and never `oncebit init`, and `{NAME}` for the program itself, because a host program can set both. `init/agents.rs` lists the agents that `init` connects. `src/js` and `src/sys` are the shared base: look there before you write a helper. `src/js` follows JavaScript, because the recorded answers do.
- **Exact index** — `src/lib.rs` exports the public API. Change values and paths in `model.rs`, retrieval in `index.rs` and text records in `format.rs`. Keep this core independent of I/O, host schemas and session state. `src/exact.rs` runs the `index` commands, `storage.rs` writes standalone stores, `project_index.rs` and `projection.rs` read the rules of a project.
- **Node.js library** — `adapters/node/index.mjs` is the public entry, `packaging/npm/index.mjs` the one of the package, and [docs/library.md](docs/library.md) the guide for host programs. A changed answer of a command changes `answers.d.mts` too. Keep graph conversion pure, cache writes in `cache.mjs` and TypeScript declarations aligned.
- **Install and release** — `install.sh` and `install.ps1` for people, `packaging/` for npm, Homebrew and Scoop, `scripts/` for packing and publishing, `.github/workflows/` for the runs on every system. `tests/release_files.rs` keeps their names in line. [docs/releasing.md](docs/releasing.md) explains the steps.
- **Website** — `website/`. Read its [README](website/README.md) before you change a text: it names three sentences that are wrong and must not come back. A new command, agent or limit changes the pages too. `tests/pages.rs` checks each command on a page.

## Preserve behavior

- **Oncebit stands alone** ([decision 31](docs/decisions.md#31-oncebit-stands-alone-27-december-2026)). It works without any other program and names none. What a host program needs is an option that every host can use. `tests/alone.rs` looks for the name of the program where the lessons began: only `LICENSE` may hold it.
- **Oncebit is the specification** ([decision 27](docs/decisions.md#27-oncebit-is-its-own-product-27-december-2026)). `tests/golden/` holds recorded answers, and we change them by hand: ids, order, texts, exit codes and file bytes change only with a reason in the changelog or a decision.
- **An older form never breaks.** Old commands, options, MCP fields, variables and files stand in projects of other people. The help shows only the form of today.
- Never give a pattern from a graph to `js::Regex`. Use `lessons::linear`, which has a step budget.
- Recall and hooks never fail loudly and never write into the project, except for the documented logs. Record only delivered lessons as shown. Remove shown lessons before ranking and limits.
- Every change of the graph goes through `graph::mutate`. Two exceptions: `union::resolve` saves under the same lock, and the merge driver writes the file that Git names. Never run or evaluate text from a lesson.
- A cloned project is not trusted. Never write through a link that leads out of it (`sys::contain`, `graph::dir_guard`), and never let a small file fill the memory ([decision 13](docs/decisions.md)).
- Exact index: rank checks, then qualified symbols, then files. Break ties by fewer lessons per target, then ID. Keep ordinary recall on optional lookup failure. Cache files are disposable.
- Maintain [architecture](ARCHITECTURE.md), [contracts](docs/contracts.md), [decisions](docs/decisions.md) and the [manual](docs/lessons.md) with every change they describe.
- Source files stay at or below 200 lines. Comments are short and give a reason.

## Verify changes

Run `./scripts/check.sh` from the root of the repository. Write the expected result first: a test, a golden case or a scenario in `tests/parity`. Without a Windows computer run `./scripts/check-cfg.sh` too: it finds a test that would not compile there. For a change that nobody may see, compare the old and the new build: `node tests/parity/run.mjs OLD NEW` and `node tests/parity/builds.mjs OLD NEW`. Report skipped checks. A change that a user can see needs a line in [CHANGELOG.md](CHANGELOG.md). Git holds no built program: a release builds them. Test a fresh clone, and once with another `TMPDIR`: no recorded answer may depend on the place of the temporary folder.
