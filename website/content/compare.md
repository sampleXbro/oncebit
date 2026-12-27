---
name: Compare
title: CLAUDE.md, auto memory or lessons: when to use which | Oncebit
description: Five ways to stop a coding agent from repeating a mistake: tests, rules files, built-in memory, session memory and lessons. When to use which one.
heading: Which kind of memory does your coding agent need?
lead: Oncebit is one of five good ways to stop a repeated mistake. Often another one is better, and they work well together.
shape: copies
updated: 2026-12-27
next: guides/claude-md-too-long/ When CLAUDE.md is too long | how-it-works/ How Oncebit works | install/ Install Oncebit
---

## The short answer

| Your problem | Best way |
| --- | --- |
| A program can check it | A test, a type or a lint rule |
| It is true for every task | `CLAUDE.md` or `AGENTS.md`, kept short |
| It is about you and not about the project | The built-in memory of your agent |
| You want to find old conversations | A session memory tool |
| It matters only for some files, commands or errors, and the team should know it | A lesson in Oncebit |

## Side by side

| | Tests and lint rules | Rules files | Built-in memory | Lessons |
| --- | --- | --- | --- | --- |
| Works when | the check runs | the session starts | the agent opens the note | a trigger fits |
| Can stop the mistake | Yes | No | No | No |
| Uses context | Only when it fails | In every session | An index in every session | Short instructions in every session, a rule only when it fits |
| Lives in the repository | Yes | Yes | Usually not | Yes |
| Works in several agents | Yes | Partly | No | Yes |
| Can explain why | Hardly | Yes | Yes | Yes |

## Tests and lint rules

Start here. A check that fails is stronger than any advice, because it does not depend on the attention of a model. If your agent formats dates wrong, add a test for the format.

Some mistakes have no useful check: a script that must run first, an API that answers in a strange way, a fix that looks right and breaks something else three days later. That is the place for a lesson.

## CLAUDE.md, AGENTS.md and other rules files

These files are read at the start of each session. This is good for the few rules that always matter. It is bad for a long list. The [documentation of Claude Code](https://code.claude.com/docs/en/memory) recommends staying below 200 lines, because longer files use more context and may be followed less.

Claude Code also has path-scoped rules: a rule file that loads when Claude opens or edits matching files with its own tools. If you use only Claude Code and your rules are only about files, this may be enough for you. Lessons add triggers for commands and errors, and they work in other agents too.

## Built-in memory

Several agents have a memory of their own:

- **Claude Code** has [auto memory](https://code.claude.com/docs/en/memory). It saves corrections, and by default it stays in your home folder.
- **Codex** has [local memories](https://learn.chatgpt.com/docs/customization/memories). They are off by default, and the documentation says to keep required team rules in checked-in files.
- **GitHub Copilot** has [a memory for each repository](https://docs.github.com/en/copilot/concepts/prompting-and-context/copilot-memory) in its paid plans. People who work on the repository share it, and unused facts expire.

They need no extra program and little or no setup, and that is their strength. Their limit is that each one belongs to one product. Lessons are a file in your repository that five agents read.

## Session memory tools

Tools such as [claude-mem](https://github.com/thedotmack/claude-mem) record what happened in your sessions and bring parts of it back later. They answer the question “What did we do last week?”. Oncebit answers a smaller question: “What must I not forget here?” It stores no conversations.

[projectmem](https://github.com/riponcm/projectmem) is closer to Oncebit. It keeps failed attempts, fixes and decisions of a project as files and shows the history of a file before an edit. Look at it if you want a project history. Oncebit keeps only short rules, and it has triggers for commands and errors and a merge driver for Git.

## What nobody can promise

More memory is not always better. A [study from October 2026](https://arxiv.org/abs/2610.27524) found that memory can help agents to change the right code, and that it can also make them fail at tasks they could solve, most of all when the memory has nothing to do with the task. The study did not test Oncebit. But it is one more reason to show few rules, and only when they fit.

We did not measure how many mistakes Oncebit saves you. We publish [what we tested](https://github.com/sampleXbro/oncebit/blob/main/VALIDATION.md), including the parts that went wrong.
