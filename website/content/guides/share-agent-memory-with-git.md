---
name: Share memory in Git
title: Share AI agent memory with your team in Git | Oncebit
description: What your coding agent learns often stays on your computer. Put it into the repository: what to commit, how to review it, and how to merge without conflicts.
heading: Share what your agent learned, with Git
lead: You correct your agent on Monday. On Tuesday the agent of your teammate makes the same mistake. The knowledge exists, but on the wrong computer.
shape: merge
published: 2026-12-26
updated: 2026-12-27
type: article
next: guides/lessons-md-to-triggers/ From lessons.md to triggers | docs/#work-in-a-team The team section of the manual | agents/ Compare the agents
---

## Where agents keep their memory

| Memory | Where it is | Who has it |
| --- | --- | --- |
| [Claude Code auto memory](https://code.claude.com/docs/en/memory) | By default in your home folder | You, on this computer |
| [Codex memories](https://learn.chatgpt.com/docs/customization/memories) | In the home folder of Codex, off by default | You, on this computer |
| [Copilot Memory](https://docs.github.com/en/copilot/concepts/prompting-and-context/copilot-memory) | At GitHub, in the paid plans | People on the repository, only in Copilot |
| `CLAUDE.md`, `AGENTS.md` | In the repository | The team |

Personal memory is right for personal things: how you like your answers, or where your test database runs. But “the importer cuts everything after the dot” is about the project. It belongs to the project.

## Why the repository is a good place

- **It has the same version as the code.** On an old branch you have the old rules.
- **Somebody reviews it.** A wrong rule can do damage, so a second pair of eyes is good.
- **It has a history.** `git blame` shows who added a rule, and when.
- **It needs no new service.** Anyone who can read the code can read the rules.

## What to commit, and what to leave out

Commit the rules, the settings and the hooks. Do not commit logs, notes about a person, or anything secret. A rule is text that everybody with access to the repository can read, and in a public project that is everybody.

If you use Oncebit, `oncebit init` prepares this for you. The folder `.oncebit` has its own `.gitignore`, so the logs stay out of Git. The rules are in one file:

```text
.oncebit/lessons.json     commit
.oncebit/config.json      commit
.oncebit/*-log.jsonl      stays on your computer
```

## Review a rule like code

A new rule is a small change in a pull request:

```diff
+    "dates-use-the-shared-date-helper": {
+      "createdAt": "2026-12-26",
+      "rule": "Use the shared date helper in invoices. A local
+               toISOString shows the wrong day east of London.",
+      "topics": ["dates"],
```

*Shortened, with a line break for reading.*

Ask three questions in the review:

1. Is it true, and will it be true in three months?
2. Does it come at the right moment? Look at the triggers.
3. Could a test do this better?

Be careful with rules from people you do not know. Your agent reads them as advice about your project. This is true for every file with instructions, and not only for lessons.

## Two branches, one file

A shared file has one classic problem. Anna adds a rule on her branch, Ben adds one on his, and both change the same place. Git sees a conflict, although both rules are fine.

Git has a solution for this: a merge driver, which is a program that merges one kind of file. Oncebit has one for its rules. This is a real merge of two branches that both added a lesson:

```terminal Two branches, two new rules, no conflict
$ git merge feature-a
Auto-merging .oncebit/lessons.json
Merge made by the 'recursive' strategy.
$ oncebit topics
ci  Pipelines
database  Schema and migrations
dates  Dates and zones
test-setup  What the tests need
```

Git never takes a command from a repository, for good reasons. So each person runs `oncebit init` once in their clone. If somebody forgets it, there is a normal conflict, and `oncebit resolve` joins both sides later.

Merge buttons on GitHub [do not use your merge driver](https://github.com/orgs/community/discussions/9288). If GitHub shows a conflict, merge the main branch into your branch on your computer and push again.

For a plain text file such as `AGENTS.md` there is a small trick: with `AGENTS.md merge=union` in `.gitattributes` Git keeps the lines of both sides. Read the result, because the order can be wrong. This also works only when you merge on your computer. The merge button of GitHub ignores it.

## Start with a team in one afternoon

1. One person [installs Oncebit](/install/) and runs `oncebit init` in the project. It [connects the agents](/agents/) that the team uses.
2. They commit the new files and open a pull request.
3. The others install the program and run `oncebit init` once after the merge.
4. Save the first five rules together. Take the five sentences that you type into the chat most often.

You need no special day to clean up. When code moves, `oncebit validate` names the rules whose files are gone. Put it into your pipeline if you like: it ends with an error when the file is damaged.
