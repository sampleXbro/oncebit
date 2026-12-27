---
name: AGENTS.md or CLAUDE.md
title: AGENTS.md or CLAUDE.md? One file for all agents | Oncebit
description: Which coding agent reads AGENTS.md and which reads CLAUDE.md, what happens when a project has both, and how to write your rules in one place.
heading: AGENTS.md or CLAUDE.md? One file for all your agents
lead: Two names for the same idea: a file that tells your coding agent how to work in the project. You can write it once.
shape: copies
published: 2026-12-26
updated: 2026-12-27
type: article
next: guides/claude-md-too-long/ When the file is too long | agents/ Compare the agents | guides/share-agent-memory-with-git/ Share memory with your team
---

## The short answer

Write `AGENTS.md`. Claude Code, Codex, Cursor, Copilot CLI and Copilot in VS Code read it as it is, and Gemini CLI needs one setting. Create a `CLAUDE.md` only if Claude Code needs something extra, and then let it import `AGENTS.md`.

One thing surprises people: **a new `CLAUDE.md` makes Claude Code stop reading `AGENTS.md`.**

## Which agent reads which file

| Agent | `AGENTS.md` | `CLAUDE.md` | Its own files |
| --- | --- | --- | --- |
| [Claude Code](https://code.claude.com/docs/en/memory) | Yes, while there is no `CLAUDE.md` | Yes | `.claude/rules/*.md` |
| [Codex](https://learn.chatgpt.com/docs/agent-configuration/agents-md) | Yes | No, but you can add the name in its settings | `AGENTS.override.md` |
| [Cursor, now Grok Build](https://docs.grok.com/build/agents-window/help/customization/rules) | Yes | Yes | `.cursor/rules/*.mdc` |
| [Gemini CLI](https://geminicli.com/docs/cli/gemini-md/) | After one setting | After one setting | `GEMINI.md` |
| [GitHub Copilot](https://docs.github.com/en/copilot/reference/custom-instructions-support) | In Copilot CLI, VS Code, the cloud agent and code review on GitHub.com. Not in the chat of GitHub.com, Visual Studio, JetBrains, Eclipse and Xcode | In Copilot CLI, the cloud agent and code review on GitHub.com. Not in the chat of VS Code | `.github/copilot-instructions.md` |

We read these pages on December 26, 2026. Agents change quickly, so check the page of your agent when something looks wrong.

## What Claude Code does with both files

Claude Code reads `AGENTS.md` on its own since version 2.1.277. The documentation describes three cases:

| Your project has | Claude Code reads |
| --- | --- |
| Only `AGENTS.md` | `AGENTS.md` |
| Both files | Only `CLAUDE.md` |
| Both, and `CLAUDE.md` imports `AGENTS.md` | Both |

A `CLAUDE.local.md` counts as a `CLAUDE.md` here. So one small personal file can switch off the rules of the team, and there is no error. Each person can change this in `/config`, under Project instructions, but a file that works for everybody is safer.

To see what is loaded, type `/context all` and look at the list “Memory files”.

## One file for all agents

**1. Put the rules into `AGENTS.md`** in the top folder of the project.

**2. Do you need a `CLAUDE.md` too?** Then its first line imports the other file:

```markdown
@AGENTS.md

## Only for Claude Code

- Use plan mode for changes in src/billing.
```

Cursor and some Copilot products read `CLAUDE.md` too, so say in the heading for whom these lines are.

**3. Tell Gemini CLI the name,** in `.gemini/settings.json`:

```json
{ "context": { "fileName": ["AGENTS.md", "GEMINI.md"] } }
```

**4. Copilot in another editor?** Its chat reads `.github/copilot-instructions.md` and not `AGENTS.md`. Put only the few rules there that it must know.

**5. Remove all other copies.** Two files with the same rules drift apart. After a month nobody knows which one is right.

A link in place of the import works too: `ln -s AGENTS.md CLAUDE.md`. On Windows Git often writes such a link as a plain text file, so the import is the safer way for a team.

## What belongs in the file

Every line of it is loaded in every session. So keep only what is always true:

- the commands to build, test and check the code
- where things are, in a few lines
- rules that hold for every change

A rule for one folder, one command or one error is not such a line. [Sort a long file line by line](/guides/claude-md-too-long/), and give the rest a better place: a test, a path-scoped rule, or a lesson.

## And the lessons?

[Oncebit](/how-it-works/) keeps the small rules in a file of their own, `.oncebit/lessons.json`, and all agents read the same one. Your `AGENTS.md` or `CLAUDE.md` gets only a short text that tells the agent to ask for them. So the file stays short, whatever its name is.
