---
name: From lessons.md to triggers
title: lessons.md for Claude Code: when the list gets long | Oncebit
description: A lessons.md file for your coding agent works until it has a hundred lines. Turn each line into a rule that comes back for the right file or command.
heading: Your lessons.md works, until it has a hundred lines
lead: “After each correction, write the lesson into lessons.md.” Many people have this line in their instructions, and it helps. Here is how to keep it helpful when the list grows.
shape: field
published: 2026-12-26
updated: 2026-12-27
type: article
next: guides/share-agent-memory-with-git/ Share rules with your team | agents/ Connect your agent | how-it-works/ How it works
---

## Why the file is a good idea

A file with lessons does three things right. The agent writes the lesson when it is fresh. The text is plain, so you can correct it. And it is in the repository, so the team has it too.

Start with it. For a small project it is enough, and you need no program.

## Where it stops helping

The weak point is not the writing. It is the reading.

- **The agent must read all of it.** With 100 lessons that is a lot of text for a task that needs two of them.
- **Or it reads nothing.** If the instructions only say that the file exists, the agent has to remember to open it.
- **It is read once.** The lesson about `git push` was read an hour ago, at the start. When the agent pushes, it is far away.
- **Nobody notices old lines.** The file name in lesson 34 changed in spring.

You notice it when you see a mistake that is already in the list.

## What a trigger changes

A trigger is a second piece of information for each lesson: **when is this important?** You nearly always know the answer at the moment you write it.

| Lesson | When it matters |
| --- | --- |
| Export prices as cents. | Editing `src/export/*.ts` |
| Fetch the tags before a release. | Running `npm version` |
| `ZoneTableError` means the seed is missing. | That error |
| Write the changelog for users, not for developers. | Editing `CHANGELOG.md` |

With this, a program can look for the right lesson. The agent does not have to read the rest.

## Do it without a program

You can go halfway by hand. Split the list by topic, and write into `CLAUDE.md` or `AGENTS.md` when each file is needed:

```markdown
- Before you change src/export, read lessons/export.md.
- Before a release, read lessons/release.md.
```

Claude Code can do more: files in `.claude/rules/` with `paths` load for matching files. [See the guide about CLAUDE.md](/guides/claude-md-too-long/). It does not work for commands and errors.

## Do it with Oncebit

[Install Oncebit](/install/) and run `oncebit init`. It [connects your agents](/agents/). Then let the agent move the list:

```text
Read tasks/lessons.md. For each lesson that is still true:
1. Find out when it matters: which files, which command,
   which error.
2. Save it with "oncebit add", with the most precise
   trigger. Prefer --file.
Do not use --always for more than three lessons.
Leave out what a test or a lint rule already checks.
Show me the list of what you left out, and why.
```

One of the commands then looks like this:

```sh
oncebit add "Export prices as cents. The importer cuts everything after the dot." \
  --topic export --topic-summary "Export files" \
  --file "src/export/*.ts" --keyword "price export"
```

Look at the result before you delete the old file:

```sh
oncebit list
oncebit validate
```

Finally, remove the line about `lessons.md` from your instructions. Two places for the same thing confuse people and agents.

## Precise triggers are most of the work

If a trigger is too wide, the rule comes all the time and nobody reads it. If it is too narrow, it never comes. Some tips:

- **Name the folder, not the project.** `src/export/*.ts` is good, `src/**` is too wide.
- **Name the command with its action.** `\bgit push\b` is good, `git` is too wide.
- **Use the name of the error** as a word. An error name is rare and exact.
- **Test it.** `oncebit query --cmd "git push origin main"` shows what the agent gets.

Oncebit refuses a trigger that matches everything, and says what to write instead:

```terminal Too wide (shortened)
$ oncebit add "Be careful" --topic test-setup --cmd ".*"
✗ Command pattern ".*" matches nearly every command, so it would fire on every recall. Key it on the action instead — a word-bounded program + subcommand (e.g. "\bgit commit\b", "\brm\b").
```

## Keep the habit

The good part stays the same: after a correction, write the lesson. Now the agent also says when it matters. In Claude Code, Cursor and Copilot a hook reminds it after a failure: once in a session, and once more when the same failure comes back. In the others the instructions do.
