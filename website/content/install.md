---
name: Install
title: Install Oncebit with Homebrew, npm, Scoop or a script
description: Install Oncebit on macOS, Linux and Windows with Homebrew, npm, pnpm, Yarn, Scoop, a script or Cargo. Then one command connects your coding agents.
heading: Install Oncebit
lead: One small program, no account. Choose the way that fits your computer. Then one command connects your agents.
shape: rule
updated: 2026-12-27
next: agents/ What each agent supports | docs/ The manual | docs/commands/ All commands
---

%before
> **The ready programs come with the first release.** Until then, build Oncebit from source. The commands for Homebrew, npm, Scoop and the scripts start to work on the day of the release. Everything after the installation works now.

## Build from source now

You need stable Rust 1.85 or newer. Nothing else is downloaded, because Oncebit uses no other packages.

```sh
cargo install --locked --git https://github.com/sampleXbro/oncebit   # writes ~/.cargo/bin/oncebit
```

So far Oncebit has been tested only on macOS with an Apple chip. Before the first release, all tests will also run on Linux, Windows and Intel Macs.
%after
Each release is tested on macOS, Linux and Windows, on Intel and ARM processors, before it is published.
%end

## macOS and Linux

With [Homebrew](https://brew.sh):

```sh
brew install sampleXbro/tap/oncebit
```

Without Homebrew, this script finds your system, checks the SHA-256 of the archive and writes one file to `~/.local/bin`:

```sh
curl -fsSL https://github.com/sampleXbro/oncebit/releases/latest/download/install.sh | sh
```

You need macOS 11 or newer. The Linux program needs no other library, so it should also run on Alpine and on old systems.

## Windows

With [Scoop](https://scoop.sh), on Windows 10 or newer:

```powershell
scoop install https://github.com/sampleXbro/oncebit/releases/latest/download/oncebit.json
```

Or with a script in PowerShell:

```powershell
irm https://github.com/sampleXbro/oncebit/releases/latest/download/install.ps1 | iex
```

Neither way needs administrator rights.

**Homebrew does not run on Windows itself,** but it runs in WSL 2. WSL counts as a second computer. If your agent works there, install Oncebit inside WSL with one of the commands for Linux.

## npm, pnpm and Yarn

One command for every system with Node.js 18 or newer. Take the one of your package manager:

```sh
npm install --global oncebit
```

```sh
pnpm add --global oncebit
```

```sh
yarn global add oncebit
```

The package brings the same program, and it runs no install script. Two things to know:

- **It starts a little slower.** Each call starts Node.js first. On our Apple laptop that takes 36 ms in place of 3 ms, and a hook runs before each action of your agent. If you can choose, take Homebrew or the script.
- **On Windows take Scoop or the script.** There npm makes a script and no `oncebit.exe`. Claude Code can start it only through Git Bash or PowerShell, and some MCP clients cannot start it.

Yarn 2 and newer has no global packages, so the last command is for Yarn 1. Install Oncebit for the whole computer and not inside one project: agents and Git start it by its plain name.

%before
%after
## From source

On any system with stable Rust 1.85 or newer. Nothing else is downloaded, because Oncebit uses no other packages:

```sh
cargo install --locked --git https://github.com/sampleXbro/oncebit   # writes ~/.cargo/bin/oncebit
```

%end

## Check the program

```sh
oncebit --version
```

If your shell does not find it, the folder of the program is not on your PATH. The install scripts print the line that adds it and change no settings on their own. Agents and Git start `oncebit` by its name, so this step matters.

## Connect your agents

Run this in the top folder of your project, in a normal terminal and not inside an agent:

```sh
oncebit init
```

```terminal What init tells you (shortened)
$ oncebit init
✓ Created .oncebit/lessons.json
✓ Created .claude/settings.json
✓ Created .claude/skills/oncebit/SKILL.md
✓ Updated CLAUDE.md
✓ Oncebit is ready for Claude Code. The rules are in .oncebit/lessons.json.
```

It finds the agents that the project uses. If it finds none, name yours:

```sh
oncebit init --agent claude --agent codex
```

The names are `claude`, `codex`, `cursor`, `gemini` and `copilot`. Your own text and your own hooks stay. Read what it does for [Claude Code](/agents/claude-code/), [Codex](/agents/codex/), [Cursor](/agents/cursor/), [Gemini CLI](/agents/gemini-cli/) and [GitHub Copilot](/agents/github-copilot/).

Then commit the new files. Each teammate installs Oncebit and runs `oncebit init` once.

## Teach it one thing

Save the last thing you had to explain to your agent twice:

```sh
oncebit add "Normalize paths in command output to forward slashes" \
  --topic windows-paths --topic-summary "Paths on all systems" \
  --file "src/cli/*.ts"
```

Now ask for it, as your agent will do:

```sh
oncebit query --file src/cli/print.ts
```

It prints the rule. That is all you need for the start. The [manual](/docs/) explains the rest, and [the command reference](/docs/commands/) has every option with its short form.

## Update and remove

| Installed with | Update | Remove |
| --- | --- | --- |
| Homebrew | `brew upgrade oncebit` | `brew uninstall oncebit` |
| Install script | Run it again. | Delete the program. |
| Scoop | `scoop update oncebit` | `scoop uninstall oncebit` |
| npm | `npm install --global oncebit@latest` | `npm uninstall --global oncebit` |
| pnpm | `pnpm add --global oncebit@latest` | `pnpm remove --global oncebit` |
| Yarn 1 | `yarn global add oncebit@latest` | `yarn global remove oncebit` |
| Cargo | Run it again. | `cargo uninstall oncebit` |

An update needs no change in your projects. Run `oncebit init` there again when you want the newest texts for your agents. Before you remove the program for good, [take it out of your projects](/docs/#take-oncebit-out-of-a-project). Your rules are plain text and stay readable.

## Check where a file was built

Each release has a list of checksums and a proof, signed by GitHub, of where the files were built. The [GitHub CLI](https://cli.github.com) checks this proof:

```sh
gh attestation verify oncebit-0.5.0-x86_64-unknown-linux-musl.tar.gz --repo sampleXbro/oncebit
```
