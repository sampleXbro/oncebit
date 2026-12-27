---
name: Gemini CLI
title: Gemini CLI memory with hooks: set up Oncebit
description: Give Gemini CLI the project rules that fit each task. One command sets up GEMINI.md, a skill and two hooks. And see who can still use Gemini CLI.
heading: Oncebit in Gemini CLI
lead: Gemini CLI gets the rules that fit each task, together with your message. Before each edit, the agent asks for more.
shape: logo
updated: 2026-12-27
next: agents/ Compare the agents | how-it-works/ How it works | docs/ The manual
---

> **Who can use Gemini CLI?** Since June 18, 2026, Google [serves it only](https://github.com/google-gemini/gemini-cli/discussions/27274) to organizations with Gemini Code Assist Standard or Enterprise, and to people with a paid API key. For the free plan, Pro and Ultra, Google points to Antigravity CLI. We tested the hooks with sample events of Gemini CLI, not with a real agent, and we did not test Antigravity CLI.

## Set it up

First [install Oncebit](/install/). Then run this in the top folder of your project:

```sh
oncebit init --agent gemini
```

```terminal What init tells you (shortened)
$ oncebit init --agent gemini
✓ Created .oncebit/lessons.json
✓ Created .gemini/settings.json
✓ Created .gemini/skills/oncebit/SKILL.md
✓ Created GEMINI.md
✓ Oncebit is ready for Gemini CLI. The rules are in .oncebit/lessons.json.
```

Gemini CLI warns you about new and changed hooks of a project. `/hooks panel` lists them. Commit the new files, so your team has them too.

## What init adds

| File | What it gets |
| --- | --- |
| `GEMINI.md` | A short marked block. It tells the agent to ask for rules before an edit or a command, and to save a rule after a failure. |
| `.gemini/skills/oncebit/` | The manual, as a skill. The agent opens it only when it needs the details. |
| `.gemini/settings.json` | Two hooks. One brings rules with your message, one starts each session with a clean list. |
| `.oncebit/` | The rules and the settings. All agents and your team share them. |

Your own text and your own hooks stay.

## Words are the best trigger here

`BeforeAgent` starts after you send a message and before the agent plans its work. Oncebit compares your message with the trigger words of each rule. So give a rule words that people really write in a task:

```sh
oncebit add "Export prices as cents. The importer cuts everything after the dot." \
  --topic export --topic-summary "Export files" \
  --file "src/export/*.ts" --keyword "price export"
```

If you write “fix the price export”, the rule comes with your message.

## Why not before each edit?

The [reference](https://geminicli.com/docs/hooks/reference/) lists no way to add text before a tool runs: `BeforeTool` can only allow, block or change a call. Blocking your agent for a reminder would be too much, so Oncebit leaves this event alone. The instructions tell the agent to ask before an edit or a command.

## Add the hooks by hand

You need this only when `init` had to leave your settings alone, for example because the file has comments. This belongs into `.gemini/settings.json`, and the last line adds the MCP server:

```json
{
  "hooks": {
    "BeforeAgent": [{ "hooks": [{ "name": "oncebit", "type": "command", "command": "oncebit hook" }] }],
    "SessionStart": [{ "hooks": [{ "name": "oncebit-start", "type": "command", "command": "oncebit hook" }] }]
  },
  "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } }
}
```
