# Changelog

This file lists what changed for people who use Oncebit. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org/). Before 1.0.0 a new minor version may change commands or files, and its entry then says how to move.

## [0.5.0] - Unreleased

The first public version. Versions 0.1.0 to 0.1.2 were private prototypes with the exact index only.

### Added

- **Rules for coding agents.** Save what your agent learned with `oncebit add`, and get it back with `oncebit query` for a file, a command or a task. `list`, `topics`, `show`, `validate`, `prune`, `deprecate`, `merge` and more keep the rules in order. See the [manual](docs/lessons.md) and the [command reference](docs/commands.md).
- **A short form for each option,** such as `-f` for `--file`. A typing mistake gets “Did you mean …?”, a switch takes no value but `true` and `false`, and `oncebit help query` shows one command with an example.
- **`oncebit init` connects your agents.** It finds Claude Code, Codex, Cursor, Gemini CLI and GitHub Copilot in the project, or takes `--agent`. It writes the hooks, the manual for the agent and a short block into its instructions. Your own text and hooks stay, and a file that it cannot change without a loss is left alone.
- **Agent hooks.** `oncebit hook` answers the events of these five agents.
- **The known rule after a failure.** When a command or an edit fails, the hook first shows the rules that name this error, then it asks for a new one.
- **MCP server** with five tools: query, add, topics, show and deprecate. The ones that only read say so. `oncebit mcp --root PATH` serves a project from any folder. An error text hides where your folders lie, also when a name holds a space.
- **One folder,** `.oncebit/`. The rules in it are part of your repository, and logs stay out of Git.
- **Git merges.** Rules from two branches are joined without a conflict. On a computer without Oncebit, Git makes a normal merge.
- **Works alone.** Oncebit needs no other program and no account.
- **Help with old rules.** `oncebit validate` names the new path of a file that Git shows as renamed, and it checks the links of the exact index without Node.js.
- **Packages for npm, pnpm and Yarn** with the program for macOS, Linux and Windows on Intel and ARM processors. The package is a Node.js module too.
- **A library for other programs.** With `--root`, `--folder` and `--as` a host program keeps the rules in its own folder and shows its own command and name in every text. With `--marker` the first rule goes to the project that a file of the host marks, and `hook --notice` tells each agent one line of the host. The Node.js package also works inside a program that is one single file. In Node.js there are `run`, `lessons`, `status`, `commandLine`, `checkProgram`, the tools of the MCP server as data, typed answers, and an `OncebitError` with stable codes. See [Use Oncebit in your own program](docs/library.md).
- **`oncebit status`** says where the rules are and whether they can be read.
- **Ready programs** with a Homebrew formula, install scripts, a Scoop manifest, checksums and a proof of their origin.
- **A website** with a setup page for each agent, guides, the manual and the command reference.
- A license (MIT), this changelog, and guides for contributors and security reports.

### Changed

- **The commands of the exact index stand behind `oncebit index`:** `index add`, `index query`, `index candidates` and `index validate`. The older names `teach`, `recall`, `candidates` and `validate --db` still work.
- **`index add` waits for other writers.** It takes over the lock of a program that crashed, and replaces the store in one step. The lock is now a folder. If an old lock file is there, the message says what to do.
- **A malformed link costs only that link** in `index query` and `index candidates`. `sync` still refuses the file.
- **`augment` returns a `warning`** for a broken link or a damaged snapshot, next to a good answer.
- **`index validate` and `index query` without a store** say what to do.
- **`sync` reports `partial`**, the number of rules that the exact index holds only in part.
- **No stale index.** `index query --project` and `index candidates --project` read the rules and the links directly when the snapshot is missing, old or damaged. `index validate --project` still reports it.
- **A link to a retired rule costs only that link.** `sync` leaves out links to retired or missing rules and reports them. Before, one such link stopped the whole sync.
- **Sub-folders work.** The program finds the project, and the standalone store of the checkout, from any folder in it.
- **`augment`** keeps every host row when you give no `limit`, ignores files outside the project, accepts absolute paths inside it, and says what really failed.

### Removed

- The built program and the list of checksums in the repository. Both belong to the release now. `scripts/package.sh` builds them.
- **The tie to one host program.** The exact index of a project reads `.oncebit/lessons.json` only. The option is `--project`, the folder with the Node.js files is `adapters/node`, and the snapshot is `.oncebit/cache/project.idx`.

### Upgrade from 0.1.2

Replace the program and the whole adapter folder together. Rust imports, commands and the standalone stores stay compatible. The option for the rules of a project is now `--project`. Put your `lessons.json` into `.oncebit/`, import the Node.js functions from the package `oncebit` or from `adapters/node/index.mjs`, and run `sync` again.

[0.5.0]: https://github.com/sampleXbro/oncebit/releases/tag/v0.5.0
