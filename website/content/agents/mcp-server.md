---
name: MCP server
title: MCP server for project rules and agent memory | Oncebit
description: Oncebit has an MCP server with five tools, so any MCP client can ask for the rules of your project and save new ones. Set it up in one file, without a key.
heading: Use Oncebit as an MCP server
lead: Your agent has no hooks, or cannot run shell commands? With the MCP server it can still ask for rules and save new ones.
shape: open
updated: 2026-12-27
next: agents/ Compare the agents | docs/commands/#mcp-tools All fields of the tools | docs/#use-the-mcp-server The manual
---

## Set it up

First [install Oncebit](/install/). Then add this entry to the MCP settings of your tool:

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp"] } } }
```

There is no key and no account. The server runs on your computer as a small program that your tool starts and stops. The project needs no setup: the first saved rule creates `.oncebit/lessons.json`.

## Which file is it?

| Tool | File in the project |
| --- | --- |
| Claude Code | `.mcp.json` |
| Cursor | `.cursor/mcp.json` |
| Gemini CLI | `.gemini/settings.json` |
| Copilot CLI, Copilot in VS Code | `.mcp.json`, see [the entry for Copilot](/agents/github-copilot/#with-the-mcp-server) |
| Codex | `.codex/config.toml`, see [the entry for Codex](/agents/codex/#with-the-mcp-server) |

If the file is there already, add only the `oncebit` entry. Other tools have the same words, “command” and “arguments”, in their settings.

## What the agent can do with it

| Tool | What it does |
| --- | --- |
| `lessons_query` | Gives the rules for a file, a command or words of the task |
| `lessons_add` | Saves a rule with its triggers |
| `lessons_topics` | Lists the topics |
| `lessons_show` | Shows one topic or one rule |
| `lessons_deprecate` | Retires a rule |

The first, third and fourth tool only read. The server says so, and your tool can allow them without a question each time.

## Tell the agent to use it

An MCP server waits until somebody calls it. **It never brings a rule by itself.** Oncebit tells the agent to ask before each edit, but some tools do not pass this text on. So put two sentences into the file with your instructions:

```text
Before you edit a file or run a command that changes something, call lessons_query.
After a failure or a correction, save what you learned with lessons_add.
```

Do you use Claude Code, Codex, Cursor, Gemini CLI or Copilot? Then run `oncebit init` as well. It writes these instructions and adds [hooks](/agents/), and a hook brings rules without being asked.

## When the server finds the wrong project

The server looks in the folder where your tool starts it. Some tools start servers somewhere else. Then name the project yourself:

```json
{ "mcpServers": { "oncebit": { "command": "oncebit", "args": ["mcp", "--root", "/path/to/project"] } } }
```

Outside any project, reads are empty and writes are refused. A project is a folder with rules, or a Git repository.

If the tool cannot start the server at all, write the full path of `oncebit` in place of the name. Apps that you start from the Dock or the Start menu often have a shorter PATH than your terminal.
