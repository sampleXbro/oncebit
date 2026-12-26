# Lessons for coding agents

A lesson is one short rule that your coding agent should remember, for example "Run the type check before a commit". Oncebit shows it again at the right moment: before the agent edits a matching file, runs a matching command or starts a matching task. After a failure the agent writes a new lesson.

All lessons live in one file, `.agentsmesh/lessons/lessons.json`. It is part of your repository, so your team shares and reviews it like code. **Oncebit and AgentsMesh 0.44 read and write the same file in the same way.** You can use one program or both.

You need the `oncebit` program on your PATH. Node.js is not needed.

## Set up a project

Run this in the top folder of the project:

```sh
oncebit init --lessons
```

It creates or updates these files and tells you what it did:

| File | Purpose |
| --- | --- |
| `.agentsmesh/lessons/lessons.json` | The lessons. Empty at first. |
| `.agentsmesh/lessons/config.json` | Settings, see [Settings](#settings). |
| `.agentsmesh/skills/lessons/SKILL.md` | The full manual for agents. |
| `.agentsmesh/rules/_root.md` | A short block that tells agents to recall and capture. Your own text around it stays. |
| `.agentsmesh/hooks.yaml` | The hooks that recall lessons without being asked. Your own hooks stay. |
| `.gitignore`, `.gitattributes` | Keep logs out of Git, and name the merge driver for the graph. |

You can run it again at any time. A second run changes nothing that is up to date. An old `index.yaml` store is imported on the way.

These files are the neutral source. **They do nothing until your tools know them.** There are two ways:

- **With AgentsMesh**, for Claude Code, Cursor, Copilot and others: run `agentsmesh generate`. It needs an `agentsmesh.yaml`. In a project without one, first run `agentsmesh init --targets claude-code` with the names of your tools. Without `--targets` it switches on every tool it finds on your computer. It also adds example files, which you can delete.
- **Without AgentsMesh**: [connect your agent yourself](#connect-your-agent-yourself), or use only the [MCP server](#use-the-mcp-server).

## Daily use

**Recall** before an edit or a command:

```sh
oncebit lessons query --file src/app.ts
oncebit lessons query --file src/app.ts --file tests/app.test.ts
oncebit lessons query --cmd "git commit -m wip"
oncebit lessons query --keyword "update the installer" --always
```

You get at most 10 rules and about 1200 tokens, best match first. `--all` shows every match. With several files each one gets its best rule before any gets a second one. `--session auto` leaves out what this session has seen already. It knows the sessions of Claude Code and Codex, so two agents in one project do not hide rules from each other. With the [hook](#connect-your-agent-yourself) in Claude Code, the rules come back after `/clear` and `/compact`. A subagent of Claude Code has the session of its parent: add `--no-dedup` there to see every rule. `--ids` prints the ids, `--format json` prints the scores.

**Capture** after a failure, a correction or a surprise:

```sh
oncebit lessons add "Normalize paths in command output to forward slashes" \
  --topic windows-paths --new-topic --topic-summary "Paths on all systems" \
  --trigger-file "src/cli/*.ts" --evidence commit:abc1234
```

A lesson needs a topic and at least one trigger. `--topic` is always there: `--new-topic` and `--topic-summary` only say that it may be created.

| Trigger | Fires when |
| --- | --- |
| `--trigger-file "src/cli/*.ts"` | the agent edits a matching file. Prefer this one. |
| `--trigger-cmd "\bgit commit\b"` | the agent runs a matching command. The value is a regular expression. |
| `--trigger-kw "installer"` | the task text mentions it. |
| `--scope always` | with every task. Use it rarely. |

A trigger that matches everything or nothing is refused, with a text that says what to do instead. If the rule exists already, the new triggers are added to it.

**Curate** when code moves on:

```sh
oncebit lessons topics                                   # all topics
oncebit lessons show windows-paths                       # one topic, or one lesson by id
oncebit lessons deprecate OLD_ID --superseded-by NEW_ID  # retire a lesson
oncebit lessons merge DUPLICATE_ID KEEPER_ID             # join two lessons
oncebit lessons untrigger LESSON_ID TRIGGER_ID           # remove a bad trigger
oncebit lessons prune                                    # show dead and surplus triggers; --apply removes them
oncebit lessons validate                                 # check the whole graph
oncebit lessons stats                                    # what recall costs and which lessons help
```

A change that would break the graph is refused, and the old file stays as it was. Add `--json` to any command for machine-readable output. Exit code 2 means wrong input or a refused change, 1 means another failure.

## Use the MCP server

`oncebit mcp` serves five tools: `lessons_query`, `lessons_add`, `lessons_topics`, `lessons_show` and `lessons_deprecate`. It needs no setup in the project. The first saved lesson creates the graph.

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } } }
```

**If you use `agentsmesh generate`,** put the `oncebit` entry into `.agentsmesh/mcp.json` and generate again. The `agentsmesh` entry that `agentsmesh init` writes there starts the server of AgentsMesh through `npx`. It has lessons tools too, and tools for the other parts of AgentsMesh. Remove it if you want only Oncebit.

The server finds the project from its working folder. Outside any project reads are empty and writes are refused.

## Connect your agent yourself

Claude Code needs three things. `oncebit init --lessons` has already written the files that they use.

**1. The instructions.** Add this line to `CLAUDE.md` in the top folder of the project:

```markdown
@.agentsmesh/rules/_root.md
```

Do not leave this out. Claude Code shows the rule of a hook together with the result of the edit or command, so after it. The instructions make the agent ask for the rules before it starts, and save a lesson after a failure.

**2. The manual,** as a skill:

```sh
mkdir -p .claude/skills
cp -R .agentsmesh/skills/lessons .claude/skills/
```

**3. The hook.** It is a safety net: it brings the rules that the agent did not ask for.

`oncebit lessons hook` reads one hook event as JSON from standard input and prints the answer for the agent. It understands the events of Claude Code, Gemini CLI, Cursor and Copilot. For Claude Code add this to `.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      { "matcher": "Edit|Write|NotebookEdit|Bash|PowerShell", "hooks": [{ "type": "command", "command": "oncebit lessons hook" }] }
    ],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "oncebit lessons hook" }] }],
    "PostToolUseFailure": [{ "hooks": [{ "type": "command", "command": "oncebit lessons hook" }] }],
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "oncebit lessons hook" }] }]
  }
}
```

In `.agentsmesh/hooks.yaml` the same command is written `oncebit agentsmesh lessons hook`. AgentsMesh finds its recall hook by the last three words. It then adds the hook only to the events whose answer an agent reads, for example not before an edit in Cursor or Copilot.

The hook shows at most five matching rules per call and never the same rule twice in a session, until the context is cleared. A warning, and the rules that always apply, come on top. After a failure it reminds the agent to capture a lesson. When the same failure comes back, it shows the rule again, or asks for a better one. If many rules fit, it repeats two for each file or command: first the ones that name this file or have a pattern for this command, then the ones with the most specific trigger. A rule that names the edited file always comes first. The files of a patch take turns, so each one gets its best rule before any gets a second one. It never blocks your agent: on any problem it gives no rules and lets the agent go on.

## Work in a team

Two branches often add lessons at the same time. The merge driver joins both sides, so there is no conflict. `oncebit init --lessons` sets it up for your clone. Every teammate runs it once, because Git never takes a command from a repository.

If a conflict still gets through:

```sh
oncebit lessons resolve
git add .agentsmesh/lessons/lessons.json
```

`resolve` works in a merge, a rebase, a cherry-pick and a revert, also when the file already holds conflict markers.

## Settings

`.agentsmesh/lessons/config.json` is shared by the team:

| Setting | Default | Meaning |
| --- | --- | --- |
| `recallLimit` | 10 | Most rules per query, up to 50. |
| `recallMaxTokens` | 1200 | Most tokens per query, up to 8000. |
| `autoPrune` | false | Remove dead triggers after a capture. |
| `telemetry` | false | Log recalls and captures for `stats`. |
| `outcomeLog` | true | Remember which lessons were shown and which actions failed, to rank useless rules lower. |

The logs stay on your machine and out of Git. `AGENTSMESH_LESSONS_TELEMETRY` and `AGENTSMESH_LESSONS_OUTCOME_LOG` (`1` or `0`) win over the file. `AGENTSMESH_SESSION_ID` names the session for `--session auto`. Without it the session of Claude Code or Codex counts, and in other tools one list per day. With several agents of another tool in one project, give each its own `AGENTSMESH_SESSION_ID`.

## Use it beside AgentsMesh, and go back

Both programs take the same lock, write the same bytes and share the session files, so they can work in one project at the same time.

- **Try it:** run `oncebit init --lessons`. The recall hook in `.agentsmesh/hooks.yaml` then calls Oncebit instead of AgentsMesh. Run `agentsmesh generate` to bring that into your tools.
- **Go back:** the graph needs no conversion, but three places still name Oncebit:
  1. In `.agentsmesh/hooks.yaml` change `oncebit agentsmesh lessons hook` to `agentsmesh lessons hook`. If you added the `oncebit` server to `.agentsmesh/mcp.json`, take it out too. If you removed the `agentsmesh` server there, put it back: `"agentsmesh": { "type": "stdio", "command": "npx", "args": ["-y", "agentsmesh", "mcp"] }`.
  2. Run `git config --remove-section merge.agentsmesh-lessons`. Git keeps the merge driver in each clone, and AgentsMesh never replaces one that it did not set. **Every teammate does this step in their clone.**
  3. Run `agentsmesh init --lessons` and `agentsmesh generate`. They write the texts and the merge driver of AgentsMesh. For a teammate `agentsmesh generate` is enough.
- Do not keep both hooks for the same event. The second one finds the rules already shown, but every edit waits for both programs.
- Teammates need `oncebit` on their PATH, else their hooks do nothing. `init` prints a hint about this.

## Safety

- A graph from a stranger's repository is their text. Review it like code. Oncebit never runs anything from a lesson. It prints a rule as one line of at most 2000 characters.
- Patterns from the graph run in a matcher whose time grows only with the length of the text, and each query has a fixed budget. A hostile pattern cannot hang your agent.
- Nothing is written through a link that leads out of the Git checkout. An old store with links out of the lessons folder is not imported.
- A graph that a newer version wrote is never changed. The program asks you to update it.
