---
name: Cursor
title: Cursor (Grok Build) memory and hooks: set up Oncebit
description: Keep what Cursor, now called Grok Build, learned from mistakes as rules in your repository. One command sets up AGENTS.md, a skill and two hooks.
heading: Oncebit in Cursor, now Grok Build
lead: Cursor starts each session with your rules for every task, and a failure reminds the agent to save what it learned. For the rest the agent asks.
shape: logo
updated: 2026-12-27
next: agents/ Compare the agents | guides/lessons-md-to-triggers/ From lessons.md to triggers | docs/ The manual
---

> **Cursor has a new name.** Since November 30, 2026, the app is called [Grok Build](https://grok.com/news/cursor-is-now-grok-build). The folder `.cursor` and all files on this page keep their names. This page is about the desktop app. We tested the hooks with sample events, not with a real agent.

## Set it up

First [install Oncebit](/install/). Then run this in the top folder of your project:

```sh
oncebit init --agent cursor
```

```terminal What init tells you (shortened)
$ oncebit init --agent cursor
✓ Created .oncebit/lessons.json
✓ Created .cursor/hooks.json
✓ Created .cursor/skills/oncebit/SKILL.md
✓ Created AGENTS.md
✓ Oncebit is ready for Cursor. The rules are in .oncebit/lessons.json.
```

Cursor may ask you to trust the workspace before it runs the hooks. Commit the new files, so your team has them too.

## What init adds

| File | What it gets |
| --- | --- |
| `AGENTS.md` | A short marked block. It tells the agent to ask for rules before each edit and command. In Cursor this part carries most of the weight. |
| `.cursor/skills/oncebit/` | The manual, as a skill. The agent opens it only when it needs the details. |
| `.cursor/hooks.json` | Two hooks. One for the start of a session, one for failures. |
| `.oncebit/` | The rules and the settings. All agents and your team share them. |

Your own text and your own hooks stay.

## What comes on its own, and what does not

| Moment | What Cursor gets |
| --- | --- |
| A session starts | The rules for every task, saved with `--always` |
| A tool fails | A known rule for this error, and the reminder to save a new one |
| Before an edit or a command | Nothing on its own. The agent asks, because the instructions say so. |

People at Cursor [say in the forum](https://forum.cursor.com/t/pretooluse-additional-context-works-but-isnt-documented-is-it-officially-supported/166969) that a hook can also add text before a tool runs. The documentation did not describe it when we wrote this page, so Oncebit does not use it yet.

## With the MCP server

Cursor works well with MCP tools, and then the agent needs no shell command to ask for a rule. Add this to `.cursor/mcp.json`:

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } } }
```

## Lessons or Cursor rules?

[Project rules](https://docs.grok.com/build/agents-window/rules) in `.cursor/rules` can load for matching files too. They are a good place for the style of your code, but Claude Code, Codex and Copilot do not read them.

Lessons are for what went wrong once. They also have triggers for commands and errors, and your teammates with Claude Code, Codex or Copilot read the same file.

## Add the hooks by hand

You need this only when `init` had to leave your file alone. This belongs into `.cursor/hooks.json`:

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "command": "oncebit hook" }],
    "postToolUseFailure": [{ "command": "oncebit hook" }]
  }
}
```

## When Cursor does not find the program

An app that you start from the Dock or the Start menu often has a shorter PATH than your terminal. Start the app from a terminal once, or write the full path of `oncebit` into the hook. `init` keeps that path.
