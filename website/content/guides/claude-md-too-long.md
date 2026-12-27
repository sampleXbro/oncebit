---
name: CLAUDE.md is too long
title: CLAUDE.md too long? Sort it line by line | Oncebit
description: A long CLAUDE.md uses context in every session and may be followed less. Sort each line into one of five groups: delete, check, keep, path rule or lesson.
heading: Your CLAUDE.md is too long. Sort it line by line.
lead: It grew by one line after each mistake. Now it has 400 lines, and Claude overlooks the important ones. Here is a way back.
shape: open
published: 2026-12-26
updated: 2026-12-27
type: article
next: guides/claude-code-keeps-making-the-same-mistake/ When a mistake comes back | guides/lessons-md-to-triggers/ From lessons.md to triggers | compare/ Which kind of memory?
---

## How long is too long?

The [documentation of Claude Code](https://code.claude.com/docs/en/memory) names a target: under 200 lines for each `CLAUDE.md`. Longer files use more context, and Claude may follow them less well. The file in the top folder loads completely at the start of each session, also when only one line of it matters.

You can see it yourself:

```sh
wc -l CLAUDE.md
```

In Claude Code `/context all` shows which files are loaded and how much of the context they use. `/memory` opens them for editing.

> **Imports do not help here.** A line such as `@docs/rules.md` makes the file tidy, but Claude Code loads the imported file at the start too. The context is the same.

## The question for each line

Go through the file from top to bottom. Ask about each line: **When does somebody need this?**

| Answer | What to do with the line |
| --- | --- |
| Never. The agent does it anyway, or it is old. | Delete it. |
| Always, and a program can check it. | Make it a lint rule or a test, and delete it. |
| In every session. | Keep it. |
| Only when somebody works on certain files. | Move it to a rule for a path, or to a lesson. |
| Only with a certain command or error. | Move it to a lesson. |

Most lines are quick to sort. Be strict with the first group: “Write clean code” and “Use good names” change nothing.

## An example

Eight lines from a project with an online shop:

| Line in CLAUDE.md | Goes to |
| --- | --- |
| Write clean, readable code. | Deleted |
| Use pnpm, not npm. | Stays |
| `src/api` holds the server, `src/web` the shop. | Stays |
| Always end files with a newline. | The formatter |
| Never use `any`. | The lint rule `no-explicit-any` |
| Do not edit old migrations. | A rule for `migrations/*.sql` |
| Run the seed before the tests. | A lesson for `npm test` |
| If you see ZoneTableError, the seed is missing. | The same lesson, with the word `ZoneTableError` |

Two of eight lines stay. The others are not lost. They are now where they work.

## Move a line to a rule for a path

Claude Code reads `.claude/rules/`. The documentation calls these files path-scoped rules. A rule with `paths` loads only when Claude works on a matching file:

```markdown
---
paths:
  - "migrations/*.sql"
---

Never edit a migration that is already on main. Add a new one.
```

Without `paths` the rule loads in every session, and you gain nothing. Two limits: most other agents do not read this folder, and a change through the shell, such as `sed -i`, does not load the rule.

## Move a line to a lesson

A lesson can wait for a file, a command or a word. It is a good place for the lines that begin with “If you see…” or “Before you run…”:

```sh
oncebit add "Run npm run seed before npm test. Without it every price test fails with ZoneTableError." \
  --topic test-setup --topic-summary "What the tests need" \
  --cmd "\bnpm (run )?test\b" --keyword ZoneTableError
```

You need [Oncebit](/install/) for this. `oncebit init` adds a block of about 130 words to your `CLAUDE.md`. So it pays off when you have more than a handful of such lines. With three of them, just keep them in the file.

## Let the agent do the first draft

This prompt works well as a start:

```text
Read CLAUDE.md. Make a table with one row for each rule:
the rule, when somebody needs it (always, for some files,
with a command, with an error, never), and where it should go.
Do not change any file yet.
```

Then read the table yourself. The agent does not know which rule cost you a weekend.

## Keep it short

The file grows because it is the only place for a new rule. Give new rules another way: first ask if a check is possible, then if it is true for every session. Only then does it go into `CLAUDE.md`.

The same is true for `AGENTS.md`, for `GEMINI.md`, and for rules of other tools that load in every session. All of them cost context. If you have more than one of these files, read [which agent reads which file](/guides/agents-md-or-claude-md/).
