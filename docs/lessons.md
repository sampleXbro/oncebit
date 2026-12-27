# The Oncebit manual

A lesson is one short rule that your coding agent should remember, for example "Run the type check before a commit". Oncebit shows it again at the right moment: when the agent edits a matching file, runs a matching command or starts a matching task. After a failure the agent writes a new lesson.

All lessons of a project live in one file, `.oncebit/lessons.json`. It is part of your repository, so your team shares and reviews it like code.

You need the `oncebit` program on your PATH. Node.js is not needed. For Windows and WSL read [the notes at the end](#windows-and-wsl) too. All commands with all their options are in the [command reference](commands.md).

## Set up a project

Run this in the top folder of the project:

```sh
oncebit init
```

It finds the agents that your project uses and connects them. If there are no traces of an agent yet, name yours:

```sh
oncebit init --agent claude --agent codex
```

The names are `claude`, `codex`, `cursor`, `gemini` and `copilot`. With `--agent none` it connects no agent. The output lists each file that it created or changed:

| File | Purpose |
| --- | --- |
| `.oncebit/lessons.json` | The lessons. Empty at first. |
| `.oncebit/config.json` | Settings, see [Settings](#settings). |
| `.oncebit/.gitignore`, `.oncebit/.gitattributes` | Keep logs out of Git, and name the merge driver for the lessons. |
| The instructions of the agent | A short marked block that tells the agent to ask for lessons and to save new ones. |
| The settings of the agent | The hooks that show lessons without being asked. |
| A skill named `oncebit` | The full manual for agents. |

| Agent | Instructions | Hooks | Skill |
| --- | --- | --- | --- |
| Claude Code | `CLAUDE.md` | `.claude/settings.json` | `.claude/skills/oncebit/` |
| Codex | `AGENTS.md` | `.codex/hooks.json` | `.agents/skills/oncebit/` |
| Cursor | `AGENTS.md` | `.cursor/hooks.json` | `.cursor/skills/oncebit/` |
| Gemini CLI | `GEMINI.md` | `.gemini/settings.json` | `.gemini/skills/oncebit/` |
| GitHub Copilot | `AGENTS.md` | `.github/hooks/oncebit.json` | `.github/skills/oncebit/` |

Your own text and your own hooks stay. **The block is written once for all agents that read the same file.** Claude Code reads `AGENTS.md` too (from version 2.1.277 on), but only while there is no `CLAUDE.md`. So the block for Claude Code goes into `AGENTS.md` when there is no `CLAUDE.md`, or when `CLAUDE.md` imports the other file with `@AGENTS.md`. The same is true for `GEMINI.md`. If your settings of Gemini CLI name another file in `context.fileName`, the block goes there. Next to a personal `CLAUDE.local.md` Claude Code reads no `AGENTS.md` either, so `init` then adds a `CLAUDE.md` that only imports it.

**Then commit these files.** Each teammate installs Oncebit and runs `oncebit init` once, because Git never takes a [merge driver](#work-in-a-team) from a repository.

Good to know:

- Run `init` yourself in a normal terminal. The sandbox of an agent can refuse changes to `.git/config` and `.claude/settings.json`.
- You can run it again at any time, for example after an update. A second run changes nothing that is up to date.
- Do not run it in a folder below your project: that folder would get rules of its own. The output warns you when a folder above has rules already.
- A file that it cannot change safely, such as settings with comments or a text that is not UTF-8, is left alone. The output says why, and you can [add the lines by hand](#connect-an-agent-by-hand).
- It does nothing in your home folder. The settings there belong to all your projects.
- Your agent is not in the list? Use the [MCP server](#use-the-mcp-server).
- A project with an `agentsmesh.yaml` is set up in another way, see [AgentsMesh](#use-it-with-agentsmesh).

## Daily use

**Recall** before an edit or a command:

```sh
oncebit query --file src/app.ts
oncebit query --file src/app.ts --file tests/app.test.ts
oncebit query --cmd "git commit -m wip"
oncebit query --keyword "update the installer" --always
```

You get at most 10 rules and about 1200 tokens, best match first. `--all` shows every match. With several files each one gets its best rule before any gets a second one. `--session auto` leaves out what this session has seen already. It knows the sessions of Claude Code and Codex, so two agents in one project do not hide rules from each other. With the hook in Claude Code, the rules come back after `/clear` and `/compact`. A subagent of Claude Code has the session of its parent: add `--no-dedup` there to see every rule. `--ids` prints the ids, `--format json` prints the scores.

**Capture** after a failure, a correction or a surprise:

```sh
oncebit add "Normalize paths in command output to forward slashes" \
  --topic windows-paths --topic-summary "Paths on all systems" \
  --file "src/cli/*.ts" --evidence commit:abc1234
```

A lesson needs a topic and at least one trigger. A **topic** is a group of lessons, such as `windows-paths`: small letters, digits and hyphens. `--topic` is always required. Add `--topic-summary` when the topic does not exist yet. A **trigger** says when the rule is shown. `--evidence` is optional and says where the rule comes from, for example a commit or a review.

| Trigger | Fires when |
| --- | --- |
| `--file "src/cli/*.ts"` | the agent edits a matching file. Prefer this one. |
| `--cmd "\bgit commit\b"` | the agent runs a matching command. The value is a regular expression. |
| `--keyword "installer"` | the task text or an error line contains it. For a lesson about an error, use the name of that error, such as `ZoneTableError`: the hook then shows the rule right after the next failure. |
| `--always` | with every task. Use it rarely. |

A trigger that matches everything or nothing is refused, with a text that says what to do instead. If the rule exists already, the new triggers are added to it.

**Curate** when code moves on:

```sh
oncebit list                                     # all lessons, the oldest first
oncebit topics                                   # all topics
oncebit show windows-paths                       # one topic, or one lesson by id
oncebit deprecate OLD_ID --superseded-by NEW_ID  # retire a lesson
oncebit merge DUPLICATE_ID KEEPER_ID             # join two lessons
oncebit untrigger LESSON_ID TRIGGER_ID           # remove a bad trigger
oncebit prune                                    # show dead and surplus triggers; --apply removes them
oncebit validate                                 # check all lessons
oncebit stats                                    # what recall costs and which lessons help
```

Most options have a short form: `oncebit query -f src/app.ts` is the same as `oncebit query --file src/app.ts`. `oncebit help query` shows them.

A change that would break the file with the lessons is refused, and the old file stays as it was. Add `--json` to any command for machine-readable output. Exit code 2 means a missing or malformed argument, or a change that would break the file. Exit code 1 means any other failure, for example an id that does not exist. For a script, read `code` in the `--json` answer.

## Use the MCP server

`oncebit mcp` serves five tools: `lessons_query`, `lessons_add`, `lessons_topics`, `lessons_show` and `lessons_deprecate`. It needs no setup in the project. The first saved lesson creates the file. `lessons_query`, `lessons_topics` and `lessons_show` only read, and the server says so, so your client can allow them without a question.

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } } }
```

Each tool has its own file for it. If the file is there already, add only the `oncebit` entry:

| Tool | File in the project |
| --- | --- |
| Claude Code | `.mcp.json` |
| Cursor | `.cursor/mcp.json` |
| Gemini CLI | `.gemini/settings.json` |
| Copilot CLI, Copilot in VS Code | `.mcp.json`, with `"type": "stdio"` and `"tools": ["*"]` in the entry |
| Codex | `.codex/config.toml`, in another form, see below |

```toml
[mcp_servers.oncebit]
command = "oncebit"
args = ["mcp"]
```

The server looks for the project in this order:

1. The folder of `--root`, for a client that starts servers somewhere else: `"args": ["mcp", "--root", "/path/to/project"]`.
2. The working folder, when it or a folder above it has lessons.
3. The folder in the variable `CLAUDE_PROJECT_DIR`, which Claude Code sets, when that is in a project.

Outside any project, reads are empty and writes are refused. A project is a folder with lessons, or a Git repository.

**With the server alone, no lesson comes by itself.** The server tells the agent to ask before each edit, but a client may leave that text out. Where hooks exist, let `oncebit init` connect them.

## Connect an agent by hand

`oncebit init` does all of this. Do it by hand only when it had to leave a file alone, or to see what it does. Every agent needs three things:

1. **The instructions.** The text between `<!-- oncebit:start -->` and `<!-- oncebit:end -->` belongs into the file with instructions that your agent reads. Do not leave this step out. Claude Code shows the rule of a hook together with the result of the edit or command, which means after it. The instructions make the agent ask for the rules before it starts, and save a lesson after a failure.
2. **The manual,** the skill `oncebit`, in the folder with skills of your agent.
3. **The hook.** It is a safety net: it brings the rules that the agent did not ask for.

To get the first two as files, run `oncebit init --agent codex` in an empty folder. It writes `AGENTS.md` and `.agents/skills/oncebit/SKILL.md`.

`oncebit hook` reads one hook event as JSON from standard input and prints the answer for the agent. It understands the events of Claude Code, Codex, Gemini CLI, Cursor and Copilot.

### Claude Code

`.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      { "matcher": "Edit|Write|NotebookEdit|Bash|PowerShell", "hooks": [{ "type": "command", "command": "oncebit hook" }] }
    ],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "PostToolUseFailure": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }]
  }
}
```

**On Windows** every entry has `args` instead, and `init` writes it like this there, when `oncebit.exe` is on your PATH:

```json
{ "type": "command", "command": "oncebit", "args": ["hook"] }
```

Claude Code then starts `oncebit.exe` itself. With the short form it uses Git Bash, or PowerShell when there is no Git Bash. In that last case a hook that fails before an edit can **block the edit**, for example on the computer of a teammate without `oncebit`. If your team works on different systems, both forms are fine: `init` changes neither into the other.

The hook shows at most five matching rules per call and never the same rule twice in a session unless the context is cleared. A warning, and the rules that always apply, come on top. After a failure it first shows up to two known rules that fit the error, then it reminds the agent to capture a lesson. When the same failure comes back, it shows the rule again, or asks for a better one. If many rules fit that failure, it repeats at most two for each file or command: first the ones that name this file or have a pattern for this command, then the ones with the most specific trigger. A rule that names the edited file always comes first. The files of a patch take turns, so each one gets its best rule before any gets a second one. It never blocks your agent: on any problem it gives no rules and lets the agent go on.

### Codex

`.codex/hooks.json`. Its hooks do not learn that a command failed, so there is no reminder to save a lesson.

```json
{
  "hooks": {
    "PreToolUse": [{ "matcher": "Bash|apply_patch", "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }]
  }
}
```

### Cursor

`.cursor/hooks.json`. Cursor is now called Grok Build. A session starts with the rules for every task (`--always`), and a failure brings the reminder to save a lesson. Before an edit only the instructions help.

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "command": "oncebit hook" }],
    "postToolUseFailure": [{ "command": "oncebit hook" }]
  }
}
```

### Gemini CLI

`.gemini/settings.json`. Rules come with each task.

```json
{
  "hooks": {
    "BeforeAgent": [{ "hooks": [{ "name": "oncebit", "type": "command", "command": "oncebit hook" }] }],
    "SessionStart": [{ "hooks": [{ "name": "oncebit-start", "type": "command", "command": "oncebit hook" }] }]
  }
}
```

### GitHub Copilot

`.github/hooks/oncebit.json`. It works as in Cursor, and the rules for the first task come too. Copilot reads the answer to a failure only with exit code 2, and PowerShell passes that code on only with `exit`.

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "type": "command", "bash": "oncebit hook", "powershell": "oncebit hook; exit $LASTEXITCODE" }],
    "postToolUseFailure": [{ "type": "command", "bash": "oncebit hook", "powershell": "oncebit hook; exit $LASTEXITCODE" }]
  }
}
```

### Hooks do not fire?

1. Send an event by hand in the top folder of the project: `echo '{"hook_event_name":"UserPromptSubmit","prompt":"WORDS OF A TRIGGER"}' | oncebit hook`. No output means that no lesson fits. An error means that the shell does not find `oncebit`.
2. Editors and other apps often have a shorter PATH than your terminal. Start the tool from a terminal, or write the full path of the program into the hook. `init` keeps that path.
3. Tools ask you first, because a hook runs a program:
   - **Codex** runs project hooks only in a trusted project, and each hook only after you accept it in `/hooks`. A changed command counts as a new hook, even when `oncebit init` changed it.
   - **Cursor** may need the workspace to be trusted.
   - **Gemini CLI** warns about new and changed project hooks. `/hooks panel` lists them.
   - **Claude Code** lists its hooks in `/hooks`. `claude --debug` logs what each one did.
4. When the tool names a folder that does not exist, the hook takes `CLAUDE_PROJECT_DIR`, then the folder it was started in. On Windows it also does this when the named folder has no lessons.

## Work in a team

Two branches often add lessons at the same time. The merge driver joins both sides, so there is no conflict. `oncebit init` sets it up for your clone. Every teammate runs it once, because Git never takes a command from a repository. When Git cannot find `oncebit` later, for example because a Git app has a shorter PATH than your terminal, it merges the lines of the file itself: you see normal conflict marks and lose nothing. Then run `oncebit resolve`.

If a conflict still gets through:

```sh
oncebit resolve
git add .oncebit/lessons.json
```

`resolve` works in a merge, a rebase, a cherry-pick and a revert, even when the file already holds conflict markers.

## Settings

`.oncebit/config.json` is shared by the team:

| Setting | Default | Meaning |
| --- | --- | --- |
| `recallLimit` | 10 | Maximum number of rules per query. You can set up to 50. |
| `recallMaxTokens` | 1200 | Maximum number of tokens per query. You can set up to 8000. |
| `autoPrune` | false | Remove dead triggers after a capture. |
| `telemetry` | false | Log recalls and captures for `stats`. |
| `outcomeLog` | true | Remember which lessons were shown and which actions failed, to rank useless rules lower. |

A recall in a project with many long rules takes 500 to 800 tokens. If that is too much for each edit, lower `recallMaxTokens`: the best rules stay.

**What the outcome log stores:** the path of the file or the name of the command, the ids of the rules that were shown, and one line of at most 120 characters that names the error. Tokens, passwords after a known name, e-mail addresses, paths and numbers are masked. A secret in plain words cannot be recognized. Set `outcomeLog` to `false` to store nothing. Then useless rules are not ranked lower, and a failure that comes back is not noticed.

The logs stay on your machine and out of Git. `ONCEBIT_TELEMETRY` and `ONCEBIT_OUTCOME_LOG` (`1` or `0`) override the file. `ONCEBIT_SESSION_ID` names the session for `--session auto`. Without it the session of Claude Code or Codex counts, and in other tools one list per day. With several agents of another tool in one project, give each its own `ONCEBIT_SESSION_ID`.

## Use it with AgentsMesh

[AgentsMesh](https://github.com/sampleXbro/agentsmesh) writes the files of many coding agents from one source. Its command `agentsmesh lessons` is this same feature, and `agentsmesh lessons query` takes the same options as `oncebit query`. Both programs take the same lock, write the same bytes and share the session files, so they can work in one project at the same time.

**The lessons stay where they are.** A project with an `agentsmesh.yaml`, or with lessons in `.agentsmesh/lessons/`, keeps them there. Read `.agentsmesh/lessons/lessons.json` in place of `.oncebit/lessons.json` in this manual then. If both files exist, `.oncebit/lessons.json` counts, and `oncebit validate` warns you.

**With an `agentsmesh.yaml`,** `oncebit init` does not touch the files of your agents. It writes the neutral source: `.agentsmesh/rules/_root.md`, `.agentsmesh/skills/lessons/SKILL.md` and `.agentsmesh/hooks.yaml`. Then `agentsmesh generate` brings them to every tool that `agentsmesh.yaml` names. A few things differ:

- In `.agentsmesh/hooks.yaml` the command is written `oncebit agentsmesh lessons hook`. Every version of AgentsMesh finds its recall hook by the last three words. It adds the hook only to events whose answer an agent reads. So there is no hook before an edit in Cursor or Copilot.
- `agentsmesh generate` writes the short form of a hook on Windows too, so install Git for Windows there. For Copilot it writes no `powershell` line yet.
- To use the MCP server, put the `oncebit` entry into `.agentsmesh/mcp.json` and generate again. The `agentsmesh` entry there starts the server of AgentsMesh, which has lessons tools too, and tools for the other parts of AgentsMesh. Remove it if you want only Oncebit.
- Do not keep the hooks of both programs for one event. The second one finds the rules already shown, but every edit waits for both programs.

An old store of AgentsMesh, with an `index.yaml`, is imported by `init` or by `oncebit import`. Links that lead out of its folder are not followed.

**Back to AgentsMesh alone.** The lessons need no conversion, but three places still name Oncebit:

1. In `.agentsmesh/hooks.yaml` change `oncebit agentsmesh lessons hook` to `agentsmesh lessons hook`. If you added the `oncebit` server to `.agentsmesh/mcp.json`, take it out too. If you removed the `agentsmesh` server there, put it back: `"agentsmesh": { "type": "stdio", "command": "npx", "args": ["-y", "agentsmesh", "mcp"] }`.
2. Run `git config --remove-section merge.agentsmesh-lessons`. Git keeps the merge driver in each clone, and AgentsMesh never replaces one that it did not set. **Every teammate does this step in their clone.**
3. Run `agentsmesh init --lessons` and `agentsmesh generate`. They write the texts and the merge driver of AgentsMesh. For a teammate `agentsmesh generate` is enough.

## Take Oncebit out of a project

The lessons are plain text and stay readable. Take out what points to the program, then nobody needs it any more:

1. The hook entries with `oncebit` in the files of [this table](#set-up-a-project).
2. The text between `<!-- oncebit:start -->` and `<!-- oncebit:end -->` in `CLAUDE.md`, `AGENTS.md` or `GEMINI.md`. It tells the agent to run `oncebit` before each edit.
3. The skill folders named `oncebit`, and the `oncebit` entry of the MCP server.
4. The merge driver: `git config --remove-section merge.oncebit` in each clone, and the file `.oncebit/.gitattributes`.

Delete the folder `.oncebit` too if you do not want to keep the lessons.

## Safety

- Lessons from a stranger's repository are their text. Review it like code. Oncebit never runs anything from a lesson. It prints a rule as one line of at most 2000 characters.
- Patterns from the lessons run in a matcher whose time grows only with the length of the text, and each query has a fixed budget. A hostile pattern cannot hang your agent.
- Nothing is written through a link that leads out of the Git checkout.
- A file that a newer version wrote is never changed. The program asks you to update it.

## Windows and WSL

- **Quotes in PowerShell.** Windows PowerShell 5.1 takes the double quotes inside a value away. `--cmd 'git commit -m "fix the bug"'` arrives as three words and is refused, and a saved rule loses its quotes without a message. Leave inner double quotes out, use PowerShell 7.3 or newer, or use the [MCP server](#use-the-mcp-server), which needs no shell. A long command goes on one line: the `\` at the end of a line in this guide is for other shells.
- **Paths in Git Bash.** Git Bash turns a value that begins with `/` into a Windows path. Write `MSYS_NO_PATHCONV=1` in front of a command whose value must stay: `MSYS_NO_PATHCONV=1 oncebit add … --cmd "/deploy"`.
- **Read-only file.** Where the program says that the graph is read-only, run `attrib -r .oncebit\lessons.json`.
- **WSL is a second computer.** It needs its own `oncebit` for Linux. In a folder that you use from both sides both programs share the lessons and the merge driver. They cannot see each other's processes, so after a crash on one side the other side waits up to a minute for the lock.
