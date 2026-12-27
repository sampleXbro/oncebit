---
name: Agents
title: Which coding agents work with Oncebit?
description: Claude Code, Codex, Cursor, Gemini CLI and GitHub Copilot side by side: which one brings rules back on its own, and what each one cannot do.
heading: What each agent can do
lead: The rules are the same for every agent. How they get into the session depends on the tool, and the differences are big.
shape: copies
updated: 2026-12-27
next: install/ Install Oncebit | how-it-works/ How it works | guides/share-agent-memory-with-git/ Share rules with your team
---

## Side by side

| | Claude Code | Codex | Cursor | Gemini CLI | GitHub Copilot |
| --- | --- | --- | --- | --- | --- |
| The agent can ask for rules | Yes | Yes | Yes | Yes | Yes |
| Rules for every task come | With your first message | With your first message | At the start | With your first message | At the start |
| Rules that fit your message | Yes | Yes | No | Yes | First message |
| Rules for each edit and command | Yes | Yes | No | No | No |
| Reminder after a failure | Yes | No | Yes | No | Yes |
| MCP server | Yes | Yes | Yes | Yes | Yes |

“No” means that the hook does not bring it. The agent can still ask, because the instructions tell it to.

We ran real sessions only in Claude Code and Codex. For Cursor, Gemini CLI and GitHub Copilot we tested the hooks with sample events, not with a real agent. [What we tested](https://github.com/sampleXbro/oncebit/blob/main/VALIDATION.md).

## Connect your agent

The command is the same for all of them. `oncebit init` finds the agents that your project uses, and `--agent` names one yourself:

```sh
oncebit init --agent claude --agent codex
```

- [Claude Code](/agents/claude-code/) has the most complete support: rules for each edit and command, and a reminder after a failure.
- [Codex](/agents/codex/) gets rules for each edit and command too. It asks you to trust the hooks first.
- [Cursor](/agents/cursor/), now called Grok Build, starts with the rules for every task and reminds the agent after a failure.
- [Gemini CLI](/agents/gemini-cli/) gets the rules that fit each task.
- [GitHub Copilot](/agents/github-copilot/) works like Cursor, and the first task brings its rules too.

## Another tool?

If it can start an MCP server, it can use Oncebit. The server has five tools to ask for rules, save them and look at them. [Set up the MCP server](/agents/mcp-server/).

If it can run shell commands, it can use the program directly. Tell it in its instructions to run `oncebit query` before an edit and `oncebit add` after a failure.

## Why the instructions matter in every tool

A hook is a safety net. It does not replace the instructions. In Claude Code and Codex the agent reads the answer of the hook on its next step, together with the result of the edit. Only an agent that asks first has the rule before it starts. That is why `oncebit init` writes both, the instructions **and** the hooks.

## Several agents in one project

All of them read the same file. A rule that Claude Code saved in the morning is there when a teammate opens Cursor in the afternoon. We tested one such switch: a small Codex model did not save lessons on its own, but in a project with two lessons from Claude Code it followed both, in 2 of 2 sessions. [See the test](https://github.com/sampleXbro/oncebit/blob/main/VALIDATION.md#sessions-with-real-agents).
