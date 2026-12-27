---
name: Codex
title: Codex hooks and shared memory: set up Oncebit
description: Bring project rules back in Codex before a patch or a command. One command sets up AGENTS.md, a skill and hooks. Then trust the hooks, and it works.
heading: Oncebit in Codex
lead: Codex gets rules for each patch and command. Its hooks do not learn that a command failed, so the instructions in AGENTS.md do more of the work.
shape: logo
updated: 2026-12-27
next: agents/ Compare the agents | guides/share-agent-memory-with-git/ Share rules with your team | docs/ The manual
---

## Set it up

First [install Oncebit](/install/). Then do these two steps.

### 1. Connect Codex

Run this in the top folder of your project, in a normal terminal. The sandbox of Codex can refuse the changes to `.git/config`.

```sh
oncebit init --agent codex
```

```terminal What init tells you (shortened)
$ oncebit init --agent codex
✓ Created .oncebit/lessons.json
✓ Created .codex/hooks.json
✓ Created .agents/skills/oncebit/SKILL.md
✓ Created AGENTS.md
✓ Oncebit is ready for Codex. The rules are in .oncebit/lessons.json.

Codex runs a new hook only after you accept it: open /hooks there.
```

### 2. Trust the hooks

Codex runs the hooks of a project only when you trust the project, and each hook only after you accept it. Type `/hooks` and accept the three entries. If the command changes later, Codex [asks again](https://learn.chatgpt.com/docs/hooks).

This step is easy to forget. Until you do it, Codex skips the hooks. At the start it only prints a warning that tells you to open `/hooks`.

## What init adds

| File | What it gets |
| --- | --- |
| `AGENTS.md` | A short marked block. It tells Codex to ask for rules before an edit or a command, and to save a rule after a failure. |
| `.agents/skills/oncebit/` | The manual, as a skill. Codex opens it only when it needs the details. |
| `.codex/hooks.json` | Three hooks. They bring the rules that Codex did not ask for. |
| `.oncebit/` | The rules and the settings. All agents and your team share them. |

Your own text and your own hooks stay. Commit the new files, so your team has them too.

## A patch with many files

Codex often changes several files with one patch. Oncebit reads the file names from the patch. Each file gets its best rule before any file gets a second one, with five rules at most in total.

## What Codex does not do

Codex has no hook only for failures. Its `PostToolUse` hook also runs after a failed command, but it gets the output without the exit code, so Oncebit cannot know that the command failed. Nothing reminds the agent to save a rule after a failure, and a known rule does not come back right after the error. Two things help:

- **Use a large model for work with many surprises.** In our tests the large model saved both lessons in its one round. The small model saved nothing in two rounds.
- **Say it yourself.** “Save this as a lesson” is enough. The instructions and the skill tell Codex how.

Reading worked with both models in our three test sessions. The small model that never saved a lesson still followed the lessons that were there.

## Codex memories and lessons

Codex can keep [memories](https://learn.chatgpt.com/docs/customization/memories) on your computer. They are off by default, and the documentation says to keep required team rules in `AGENTS.md` or in checked-in documents. A lesson is such a checked-in rule, and it comes only when it fits.

## Add the hooks by hand

You need this only when `init` had to leave your file alone. This belongs into `.codex/hooks.json`:

```json
{
  "hooks": {
    "PreToolUse": [{ "matcher": "Bash|apply_patch", "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }],
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "oncebit hook" }] }]
  }
}
```

## With the MCP server

Add this to `.codex/config.toml`:

```toml
[mcp_servers.oncebit]
command = "oncebit"
args = ["mcp"]
```
