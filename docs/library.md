# Use Oncebit in your own program

Another program can give its users the whole of Oncebit: the rules, recall, hooks, the MCP server and Git merges. It starts the Oncebit program and gets data back. Oncebit knows nothing about your program. What a host needs is an option that every host can use.

This guide is for people who build a tool. To use Oncebit in a project, read the [manual](lessons.md).

## Four settings of a host

| Option | What it is for |
| --- | --- |
| `--root <path>` | Work in this folder, as if the program had been started there. |
| `--folder <path>` | The folder of the rules in the project, when it is not `.oncebit`. For example `.tool/rules`. |
| `--as <command>` | The command that your users type, for example `tool rules`. Texts then say “Run `tool rules validate`” and “Upgrade tool”. |
| `--marker <file>` | The file that marks a project of your program, for example `tool.yaml`. The first rule goes beside it. |

They work with every command and may stand in front of it:

```sh
oncebit --root ../shop --folder .tool/rules --as "tool rules" query --file src/cart.ts
```

- **Everything about the rules lies in your folder:** the graph, the settings, the logs, the lock, `.gitignore` and `.gitattributes`. A project can have rules in `.oncebit` too. The two never mix.
- **`--root` is where the search starts.** Oncebit takes the nearest folder with rules from there up to the top of the Git repository, as always. Ask `oncebit status` when you want to know which one it found.
- **`--marker` counts only while there are no rules.** Then the nearest folder with this file is the project, else the top of the Git repository. So in a repository with several packages the first rule goes to the package with your `tool.yaml`. Without Git the marker makes a folder a project too. The search ends at the top of the repository and at the home folder, and a marker in the home folder does not count.
- **Each value is simple.** The folder is inside the project, with letters, digits, dots, `-` and `_`. A command may also have spaces and `/ : @ = +`. The marker is the name of a file, without a folder. Anything else is refused with exit code 2.
- **The first word of the command is the name of your program.** Texts about the program use it, such as “newer than this tool can read”, and it stands in front of messages on standard error. Only `help` still names the version of Oncebit.
- **The text of a rule never changes,** also when it names Oncebit.
- With `--folder` alone the texts name `oncebit --folder=.tool/rules`, which works as it stands.

## From Node.js

```sh
npm install oncebit
```

The package brings the program for macOS, Linux and Windows, and its types. It needs Node.js 18 or newer. It is on npm from the first release on. Until then import [the same functions](../adapters/node/index.mjs) from a checkout and name the program you built with `binary`.

```js
import { lessons, run, status } from 'oncebit';

const host = { root: projectFolder, folder: '.tool/rules', command: 'tool rules', marker: 'tool.yaml' };

const { state, message } = await status(host);                       // 'ready', 'none' or 'unreadable'
const { lessons: rules } = await lessons(['query', '--file', path], host);
const { exitCode, stdout, stderr } = await run(['validate'], host);
```

| Function | What it does |
| --- | --- |
| `lessons(args, options)` | Runs a command and gives you the data of its `--json` answer. The type follows from the name of the command. |
| `run(args, options)` | Runs any command. You get `exitCode`, `stdout` and `stderr`, also when the command failed. |
| `status(options)` | Where the rules are and whether they can be read. It does not fail for unreadable rules: `message` has the next step. |
| `commandLine(args, options)` | `{ file, args }`, when you want to start the program yourself. |
| `checkProgram(options)` | The version of a program that you chose with `binary`. Fails when it does not fit the package. |
| `version`, `tools`, `programPath()` | The version, the tools of the MCP server as data, and where the program is. |
| `recall`, `augment`, `project`, `sync` | The [exact index](exact-index.md), for a program that knows which function or test a change touches. |

| Option | Meaning |
| --- | --- |
| `root`, `folder`, `command`, `marker` | The four settings from above. Without `root` a command works in the current folder. |
| `input` | The text for standard input, for example the event of a hook. |
| `timeout` | Milliseconds until the program is stopped. Default: 30,000. |
| `binary` | Another program. A relative path starts from the current folder, never from `root`. |
| `onNotice` | A function for what the program tells people beside a good answer. Only for `lessons` and `status`. |

**When something goes wrong** you get an `OncebitError`. Its `code` stays the same between versions. The message is for people and may change.

| `code` | What happened |
| --- | --- |
| `PROGRAM_MISSING` | The program cannot be started, for example because optional dependencies were not installed or because the system refuses it. |
| `TIMEOUT` | No answer in time. |
| `WRONG_VERSION` | The program has another minor version than the package. |
| A code such as `UNKNOWN_LESSON` | The command was refused. `exitCode`, `stderr` and `data` say more. |
| `FAILED` | Every other failure, with the same fields. |

**Your program can be one single file.** Bundlers such as esbuild and `bun build` find everything that the package needs, but not the Oncebit program itself. Bring it beside your file and name it with `binary`. Without that `programPath()` and `commandLine()` fail with `PROGRAM_MISSING`, and the other functions try the `oncebit` on the PATH.

## A hook of your own

Agents start a hook before and after each action. Let the agent start your program, and pass the event on:

```js
import { spawnSync } from 'node:child_process';
import { commandLine } from 'oncebit';

const { file, args } = commandLine(['hook'], { folder: '.tool/rules', command: 'tool rules' });
process.exitCode = spawnSync(file, args, { stdio: 'inherit' }).status ?? 0;
```

- **Without `root` the event names the project.** Give `root` only when you know better. Then nothing in the event leads to another project.
- **Load as little as you can before this line.** The agent waits for each hook. Oncebit itself needs a few milliseconds, and the start of Node.js takes much longer.
- A hook never fails: on any problem it prints nothing and ends with 0. With a wrong setting it is silent too, so try your settings with `status` first.
- **Your program can tell the agent something too.** Add `--notice=<text>` behind `hook`, for example “tool 1.0 is older than the one this project uses. Upgrade tool.” Each agent context gets the text once, before an edit or a command or with a prompt, also when no rule fits. A changed text is shown again. It is one line of at most 500 characters, and only a project with rules or settings shows it. An empty text is no notice, so you can pass the option always.

## An MCP server of your own

Start `commandLine(['mcp'], host)` and let the client talk to it. When your server has tools of its own, take the list from `tools`, and pass each call on to that process. It speaks one JSON message per line on standard input and output.

## Set up a project

```sh
oncebit init --agent none --root ../shop --folder .tool/rules --as "tool rules"
```

This makes the files of the rules and tells Git how to merge them. It connects no agent: with `--folder` or `--as` that is the work of your program, and `init` refuses another choice. `init` works in exactly this folder, so `--marker` changes nothing there. Your command must be on the PATH, because Git starts `tool rules merge-driver` by its name.

## From another language

Start the program with a list of arguments, never through a shell. Read the answer of `--json` from standard output: `{"success":true,"command","data"}` or `{"success":false,"command","error","code","data"}`. The [contracts](contracts.md) say what stays the same between versions. Rust programs can use the crate itself, see [the example](../examples/lessons.rs).
