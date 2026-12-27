# Oncebit

**Teach a fix once. Recall it where it matters.**

Oncebit saves what your coding agent learned as short rules in your repository. It shows each rule again when it fits: for the file, the command or the task. It works with Claude Code, Codex, Cursor, Gemini CLI and GitHub Copilot. No account, no network, no model calls.

```sh
npm install --global oncebit        # or: pnpm add --global oncebit
cd your-project
oncebit init                        # connects your agents
```

Save a rule, and get it back:

```sh
oncebit add "Run the type check before a commit" --topic checks --topic-summary "Before a commit" --cmd "\bgit commit\b"
oncebit query --cmd "git commit -m wip"
```

- [Manual](https://github.com/sampleXbro/oncebit/blob/main/docs/lessons.md)
- [All commands](https://github.com/sampleXbro/oncebit/blob/main/docs/commands.md)
- [Changes](https://github.com/sampleXbro/oncebit/blob/main/CHANGELOG.md)

## Good to know

- **Install it for the whole computer,** not only in one project. Hooks and Git start `oncebit` by its name.
- The program is written in Rust. This package brings the one for your system: macOS, Linux or Windows, Intel or ARM. It runs no install script and downloads nothing by itself.
- With npm each call starts Node.js first. [Homebrew and the install scripts](https://github.com/sampleXbro/oncebit#install) give you the program alone, which is faster.
- **On Windows with hooks or the MCP server** take Scoop or `install.ps1` from the same page. npm makes a script and no `.exe`, and some agents cannot start a script.

## Use it from Node.js

```js
import { lessons } from 'oncebit';

const { lessons: rules } = await lessons(['query', '--file', 'src/app.ts']);
```

`lessons` runs one command and gives you the data of its `--json` answer. `run` gives you the output and the exit code of any command, `status` says where the rules are, and every failure has a stable `code`.

A tool can bring Oncebit to its own users, with the rules in its own folder and under its own command: [Use Oncebit in your own program](https://github.com/sampleXbro/oncebit/blob/main/docs/library.md).

MIT License.
