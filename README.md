<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/public/brand/oncebit-logo-dark.svg">
  <img alt="Oncebit" src="website/public/brand/oncebit-logo-light.svg" width="320">
</picture>

# Oncebit

**Teach a fix once. Recall it where it matters.**

Your coding agent makes a mistake, you correct it, and next week it makes the same mistake again. Oncebit saves the correction as one short rule in your repository. It shows the rule again when it fits: for the file, the command, the task or the error.

- **Works with** Claude Code, Codex, Cursor, Gemini CLI and GitHub Copilot, and with every client that speaks MCP.
- **One file in Git.** Your team reviews and shares the rules like code. Two branches with new rules merge without a conflict.
- **Only what fits.** The agent gets a few rules at the right moment, not a long file at the start of each session.
- **Local.** One small Rust program. No account, no network, no model calls.

```sh
npm install --global oncebit   # or Homebrew, Scoop, a script: see below
cd your-project
oncebit init                   # connects the agents that the project uses
```

Save a rule, and get it back:

```sh
oncebit add "Normalize paths in command output to forward slashes" \
  --topic windows-paths --topic-summary "Paths on all systems" \
  --file "src/cli/*.ts"

oncebit query --file src/cli/print.ts
```

The last command prints the rule. With the hooks in place your agent gets it without asking. After a failure most agents also get a reminder to save a new one. A rule is advice: Oncebit never blocks your agent and never runs anything from a rule.

## Read more

| Page | For |
| --- | --- |
| [Manual](docs/lessons.md) | Set up a project, daily use, hooks, MCP server, teams, settings, Windows |
| [Command reference](docs/commands.md) | Every command, option and short form, and the older forms |
| [Use it in your own program](docs/library.md) | Settings for a host program, Node.js functions, errors, hooks and the MCP server |
| [Changelog](CHANGELOG.md) | What is new |
| [Architecture](ARCHITECTURE.md), [contracts](docs/contracts.md), [decisions](docs/decisions.md) | How it is built, what stays stable, and why |
| [Validation](VALIDATION.md), [roadmap](ROADMAP.md) | What was tested, what was not, and what is open |

## Install

**The ready files exist only after the first release.** Until then [build from source](#from-source).

| Your computer | Command |
| --- | --- |
| macOS or Linux with [Homebrew](https://brew.sh) | `brew install sampleXbro/tap/oncebit` |
| macOS or Linux without it | `curl -fsSL https://github.com/sampleXbro/oncebit/releases/latest/download/install.sh \| sh` |
| Windows with [Scoop](https://scoop.sh) | `scoop install https://github.com/sampleXbro/oncebit/releases/latest/download/oncebit.json` |
| Windows, in PowerShell | `irm https://github.com/sampleXbro/oncebit/releases/latest/download/install.ps1 \| iex` |
| Windows with WSL 2 | One of the first two commands, inside WSL. Homebrew does not run on Windows itself. |
| Every system with Node.js 18 or newer | `npm install --global oncebit`, `pnpm add --global oncebit` or `yarn global add oncebit` |

There are programs for Intel and ARM processors, from macOS 11 and Windows 10 on. The Linux program needs no other library, so it also runs on Alpine and on old systems. Then check it:

```sh
oncebit --version
```

`oncebit` must be on your PATH, because hooks and Git start it by its plain name. So install it for the whole computer, not as a package of one project.

### npm, pnpm and Yarn

The package `oncebit` brings the program for your system in a second package. It runs no install script and downloads nothing by itself. Two things to know:

- **Each call starts Node.js first.** On an Apple laptop a call takes 36 ms in place of 3 ms, and a hook runs before every action of your agent. The other ways give you the program alone.
- **On Windows npm makes a script and no `oncebit.exe`.** Claude Code can start it only through Git Bash or PowerShell, and some MCP clients cannot start it. Take Scoop or `install.ps1` there.

The package is also a [Node.js module](#from-nodejs). Yarn 2 and newer has no global packages: use it there for the module only.

### The two install scripts

They need no administrator rights. Each one finds your system, checks the SHA-256 of the archive and replaces an older program in one step. `install.sh` writes to `~/.local/bin` and `install.ps1` to `%LOCALAPPDATA%\Programs\oncebit`. If that folder is not on your PATH, they print the command that adds it and change nothing themselves.

| Setting | Meaning |
| --- | --- |
| `ONCEBIT_VERSION` | A version such as `0.5.0` instead of the newest one. |
| `ONCEBIT_INSTALL_DIR` | Another folder. |

In PowerShell the option `-AddToPath` adds the folder to the PATH of your account:

```powershell
& ([scriptblock]::Create((irm https://github.com/sampleXbro/oncebit/releases/latest/download/install.ps1))) -AddToPath
```

### From source

You need stable Rust 1.85 or newer. There are no other dependencies.

```sh
cargo install --locked --git https://github.com/sampleXbro/oncebit   # writes ~/.cargo/bin/oncebit
```

### Download by hand

Each [release](https://github.com/sampleXbro/oncebit/releases) has one archive per system with the program, the Node adapter and the guides, and `SHA256SUMS`. GitHub signs where the files were built. The [GitHub CLI](https://cli.github.com) checks that:

```sh
gh attestation verify oncebit-0.5.0-x86_64-unknown-linux-musl.tar.gz --repo sampleXbro/oncebit
```

The programs have no certificate of Apple or Microsoft. This matters only when you download an archive with a browser, because the system then blocks the program. Unblock it after you checked it: `xattr -d com.apple.quarantine oncebit` on macOS, `Unblock-File oncebit.exe` in PowerShell. The commands above do not have this problem.

### Update and remove

| Installed with | Update | Remove |
| --- | --- | --- |
| Homebrew | `brew upgrade oncebit` | `brew uninstall oncebit` |
| Install script | Run it again. | Delete the program. |
| Scoop | `scoop update oncebit` | `scoop uninstall oncebit` |
| npm | `npm install --global oncebit@latest` | `npm uninstall --global oncebit` |
| pnpm | `pnpm add --global oncebit@latest` | `pnpm remove --global oncebit` |
| Yarn 1 | `yarn global add oncebit@latest` | `yarn global remove oncebit` |
| Cargo | Run it again. | `cargo uninstall oncebit` |

An update needs no change in your projects. Run `oncebit init` there again when you want the newest texts for your agents. Before you remove the program for good, [take it out of your projects](docs/lessons.md#take-oncebit-out-of-a-project). Without it the hooks give no rules, and Git makes a normal merge. In Claude Code on Windows without Git Bash, a hook whose program is missing can block an edit.

## From Node.js

```js
import { lessons } from 'oncebit';

const { lessons: rules } = await lessons(['query', '--file', 'src/app.ts']);
```

`lessons` runs one command in the current folder, or in `root`, and gives you the data of its `--json` answer. The package brings its types.

Your own tool can bring Oncebit to its users, with the rules in its own folder and under its own command. [Use Oncebit in your own program](docs/library.md) shows the settings, the errors, hooks and the MCP server.

In Rust, add `oncebit = { git = "https://github.com/sampleXbro/oncebit" }` to your dependencies and read [the example](examples/lessons.rs).

## Build and test

The library, the program and `cargo test` need only Rust. The tests of the adapter and the installers need Node.js 22 or newer. `./scripts/check.sh` runs all checks. These are the single steps:

```sh
cargo test --offline --locked
cargo build --offline --locked --release    # writes target/release/oncebit
sh scripts/smoke.sh target/release/oncebit  # the first day of a new user, in a temporary project
node --test "tests/*.test.mjs"
node --test "tests/release/*.test.mjs"
sh scripts/package.sh                       # packs an archive for this computer into dist/
```

Set `ONCEBIT_BIN` to the absolute path of the program if it is not in `target/release`.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to propose a change, [SECURITY.md](SECURITY.md) how to report a security problem, and [docs/releasing.md](docs/releasing.md) how a release is made.

## The exact index

A second, smaller part for programs that know more than an agent hook does. A rule can belong to one function or to one failing check, not only to files and commands. [Its guide](docs/exact-index.md) shows a store of its own, links for the rules of a project, and the Node.js functions.

```sh
oncebit index query --db examples/checkout.oncebit --file src/checkout.ts --symbol total
```

## Limits

- A rule is advice. It gives no right to run a command or to change CI.
- A rule comes back only when its trigger fits. `oncebit validate` finds triggers for files that are gone.
- Only macOS on Apple Silicon has been tested. The code for Linux and Windows is there and has not run yet.
- [Validation](VALIDATION.md) says what was tested. Nobody has measured yet how many mistakes the rules save.

## License

Oncebit is free software under the [MIT License](LICENSE). [NOTICE](NOTICE) names the work of others in it. The name plays on “once bitten” and on a bit of knowledge that stays in the repository.
