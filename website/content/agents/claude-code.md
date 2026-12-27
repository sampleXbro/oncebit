---
name: Claude Code
title: Claude Code memory for mistakes: set up Oncebit
description: Give Claude Code rules that come back for the right file, command or error. One command sets up CLAUDE.md, a skill and hooks. With notes for Windows.
heading: Oncebit in Claude Code
lead: Claude Code has the hooks that Oncebit needs, so it gets the full set: rules for each edit and command, and a reminder after a failure.
shape: logo
updated: 2026-12-27
next: guides/claude-code-keeps-making-the-same-mistake/ Stop a repeated mistake | guides/claude-md-too-long/ When CLAUDE.md is too long | agents/ Compare the agents
---

## Set it up

First [install Oncebit](/install/). Then run this in the top folder of your project, in a normal terminal and not inside Claude Code:

```sh
oncebit init --agent claude
```

```terminal What init tells you (shortened)
$ oncebit init --agent claude
✓ Created .oncebit/lessons.json
✓ Created .claude/settings.json
✓ Created .claude/skills/oncebit/SKILL.md
✓ Created CLAUDE.md
✓ Oncebit is ready for Claude Code. The rules are in .oncebit/lessons.json.
```

Start a new session and type `/hooks`. Four entries with `oncebit hook` are in the list. Then commit the new files, so your team has them too.

## What init adds

| File | What it gets |
| --- | --- |
| `CLAUDE.md` | A short marked block. It tells Claude to ask for rules before an edit or a command, and to save a rule after a failure. |
| `.claude/skills/oncebit/` | The manual, as a skill. Claude opens it only when it needs the details, so it costs almost no context. |
| `.claude/settings.json` | Four hooks. They bring the rules that Claude did not ask for. |
| `.oncebit/` | The rules and the settings. All agents and your team share them. |

Your own text and your own hooks stay. You can run the command again at any time.

> **Your project has an `AGENTS.md` and no `CLAUDE.md`?** Then the block goes into `AGENTS.md`. Claude Code [reads that file only while there is no `CLAUDE.md`](https://code.claude.com/docs/en/memory), so a new `CLAUDE.md` would switch off your other instructions. [More about the two files](/guides/agents-md-or-claude-md/).

## What each hook does

| Event | What Oncebit adds |
| --- | --- |
| `SessionStart` | Nothing to read. Oncebit forgets what it has shown, also after `/clear` and `/compact`, so rules can come back. |
| `UserPromptSubmit` | The rules for every task, once in a session, and the rules whose words are in your message. |
| `PreToolUse` | Rules for the file or the command. |
| `PostToolUseFailure` | A known rule for this error, and the reminder to save a new one: once in a session, and once more when the same failure comes back. |

## When Claude reads the rule

The name `PreToolUse` sounds as if Claude reads the rule before the edit. It does not. The [documentation](https://code.claude.com/docs/en/hooks) says that added context is placed next to the result of the tool. So Claude sees the rule right after the edit and can correct it at once.

That is why the block in `CLAUDE.md` is important. An agent that asks Oncebit first has the rule before it writes a single line.

Oncebit could stop the edit instead and give the rule as the reason. We decided against it: a reminder should never block your work.

## Add the hooks by hand

You need this only when `init` left your settings alone, for example because the file has comments. This belongs into `.claude/settings.json`:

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

## On Windows

Install Oncebit with [Scoop or the script](/install/#windows). Then `init` finds `oncebit.exe` and writes each hook with `args`:

```json
{ "type": "command", "command": "oncebit", "args": ["hook"] }
```

Claude Code then starts `oncebit.exe` directly. With the short form it needs Git Bash. Without Git Bash it uses PowerShell, and there a missing program can block the edit, for example on the computer of a teammate who did not install Oncebit.

## With the MCP server

Claude can use tools in place of shell commands. Add this to `.mcp.json`:

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } } }
```

## Next to CLAUDE.md, path rules and auto memory

- **CLAUDE.md** loads in every session. Use it for the few rules that are always true.
- **Path-scoped rules** in `.claude/rules/` load when Claude opens or edits a matching file with its own tools. A change through the shell does not load them.
- **Auto memory** saves notes for you, by default in your home folder. The team does not see them.
- **Rules in Oncebit** are for the team, and they also have triggers for commands and errors.

The [documentation of Claude Code](https://code.claude.com/docs/en/memory) describes the first three. [Our comparison](/compare/) says when to use which one.

## When a rule does not come

1. Ask by hand: `oncebit query --file src/app.ts`. If nothing comes, no trigger fits.
2. Open `/hooks`. If the entries are missing, run `oncebit init` again and read what it says about `.claude/settings.json`.
3. If the shell does not find `oncebit`, write the full path of the program into the hook. `init` keeps that path.
4. `claude --debug` logs what each hook did.
5. A pipe such as `npm test | tail` hides the failure, so the hook for failures does not start.
