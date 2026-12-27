# Oncebit roadmap

Status on 27 December 2026, version 0.5.0. The [validation notes](VALIDATION.md) show what was tested.

## Done

| Release | What it has |
| --- | --- |
| 0.1.0 to 0.1.2 | The exact index: rules for one file, function or failing check. Private prototypes. |
| 0.2.0 | The file with the rules: IDs, topics, evidence and history. File globs, command patterns, keywords and rules for every task. Add, merge, retire and clean up. |
| 0.3.0 | The ranking by words, triggers and topics, with token limits and a list of shown rules for each session. |
| 0.4.0 | Failures and outcomes: the known rule after a failure, a warning when it comes back, and numbers about each rule. |
| 0.5.0 | Commands with short forms, agent hooks, the MCP server, `oncebit init` for five agents, packages for npm, Homebrew and Scoop, and the Node.js module. |

0.2.0 to 0.5.0 were built in one step, and 0.5.0 is the first public version.

## Open

- **0.5.0:** a native Node.js binding. The Node.js module starts the program instead, see [decision 11](docs/decisions.md#11-no-external-crates-24-december-2026).
- **0.6.0:** follow a function through a refactoring. A part is done: `oncebit validate` names the new path of a renamed file and a linked function that is gone ([decision 19](docs/decisions.md#19-validate-helps-to-repair-and-never-repairs-26-december-2026)). Drafts of rules that a program writes are dropped ([decision 20](docs/decisions.md#20-no-automatic-learning-25-december-2026)).
- **1.0.0:** a trial in a real team, and the comparison below.
- **Later:** crates.io, winget, a Scoop bucket, and certificates of Apple and Microsoft.

## How to measure learning

Nobody has measured yet how many mistakes the rules save. This is the plan for it.

Replay 30 to 50 historical tasks in fresh sessions with the same model, tools and budget. Compare three runs: without any rules, with the rules of the project, and with rules that also have reviewed links. The run without rules is needed, else the comparison cannot show that rules help at all. Hide later fixes and the tests that give the score. Count how often the first patch repeats a known mistake, how many tasks are completed, false warnings, and the cost of each solved task.

The rules help when fewer first patches repeat a known mistake and not fewer tasks are completed. A check that can block a merge needs its own decision by the owner of the project.
