---
name: GitHub Copilot
title: GitHub Copilot hooks for project rules | Oncebit
description: Set up Oncebit in GitHub Copilot with one command: AGENTS.md, a skill and a hooks file for macOS, Linux and Windows. For Copilot CLI and VS Code.
heading: Oncebit in GitHub Copilot
lead: Copilot starts with your rules for every task, gets the rules that fit your first task, and is reminded to save a rule after a failure.
shape: logo
updated: 2026-12-27
next: agents/ Compare the agents | compare/ Lessons or built-in memory? | docs/ The manual
---

## Set it up

First [install Oncebit](/install/). Then run this in the top folder of your project:

```sh
oncebit init --agent copilot
```

```terminal What init tells you (shortened)
$ oncebit init --agent copilot
✓ Created .oncebit/lessons.json
✓ Created .github/hooks/oncebit.json
✓ Created .github/skills/oncebit/SKILL.md
✓ Created AGENTS.md
✓ Oncebit is ready for GitHub Copilot. The rules are in .oncebit/lessons.json.
```

Commit the new files, so your team has them too.

## What init adds

| File | What it gets |
| --- | --- |
| `AGENTS.md` | A short marked block. It tells Copilot to ask for rules before an edit or a command, and to save a rule after a failure. |
| `.github/skills/oncebit/` | The manual, as a skill. Copilot opens it only when it needs the details. |
| `.github/hooks/oncebit.json` | Two hooks. One for the start of a session, one for failures. |
| `.oncebit/` | The rules and the settings. All agents and your team share them. |

Your own text and your own hooks stay.

> **Another editor, for example JetBrains or Visual Studio?** There Copilot reads `.github/copilot-instructions.md` and not `AGENTS.md`. Copy the block between `<!-- oncebit:start -->` and `<!-- oncebit:end -->` into that file.

## What comes on its own

- **At the start:** the rules for every task, and the rules whose words are in your first message.
- **After a failure:** a known rule for this error, and the reminder to save a new one.
- **Before an edit:** nothing on its own. The instructions tell the agent to ask.

We tested the hooks with sample events, not with a real agent.

## With the MCP server

Copilot CLI and Copilot in VS Code both read `.mcp.json` in the top folder of your project:

```json
{
  "mcpServers": {
    "oncebit": { "type": "stdio", "command": "oncebit", "args": ["mcp"], "tools": ["*"] }
  }
}
```

An older setup in VS Code uses `.vscode/mcp.json` with the list `servers`. The [documentation](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) says not to use it for new projects, because VS Code removes the part that reads it in February 2027.

## Copilot Memory and lessons

Copilot has [its own memory](https://docs.github.com/en/copilot/concepts/prompting-and-context/copilot-memory) for each repository in the paid plans. It finds facts by itself and shares them with the people who work on the repository. By default a fact disappears after 90 days when nothing confirms it.

Use it: it costs no effort. Lessons are different in three ways:

- **You can review them.** A lesson is a change in a file, so it is part of a pull request.
- **They stay.** Nothing expires. You retire a rule when it is wrong.
- **They work outside Copilot.** Claude Code, Codex, Cursor and Gemini CLI read the same file.

## Add the hooks by hand

You need this only when `init` had to leave your file alone. This belongs into `.github/hooks/oncebit.json`:

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "type": "command", "bash": "oncebit hook", "powershell": "oncebit hook; exit $LASTEXITCODE" }],
    "postToolUseFailure": [{ "type": "command", "bash": "oncebit hook", "powershell": "oncebit hook; exit $LASTEXITCODE" }]
  }
}
```

The `powershell` lines are for Windows. Copilot reads the answer to a failure only with exit code 2, and PowerShell passes this code on only with `exit`.
