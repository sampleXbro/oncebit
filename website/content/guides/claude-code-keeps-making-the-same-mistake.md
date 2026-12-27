---
name: The same mistake
title: Claude Code keeps making the same mistake: 5 fixes | Oncebit
description: Why Claude Code repeats a mistake you already corrected, and five ways to stop it: a check, a better project, CLAUDE.md, a path rule, or a lesson.
heading: Claude Code keeps making the same mistake. What helps?
lead: Yesterday you explained it. Today a new session does it again. This is normal, and you can fix it. Start with the strongest fix that is possible.
shape: fail
published: 2026-12-26
updated: 2026-12-27
type: article
next: guides/claude-md-too-long/ When CLAUDE.md is too long | agents/claude-code/ Set up Oncebit in Claude Code | compare/ Which kind of memory?
---

## Why it happens

There are three common reasons. It is worth finding the right one first.

- **The session is new.** Your correction was part of a conversation that ended. A new session starts with an empty context. It reads `CLAUDE.md` and the index of its own notes, and nothing else from yesterday.
- **The rule is there, but it is lost in the crowd.** `CLAUDE.md` is context, not a command. The [documentation](https://code.claude.com/docs/en/memory) says so itself, and it adds that long files may be followed less.
- **The project invites the mistake.** If ten files do it the old way, the agent copies the old way.

Type `/context all` in Claude Code and look at the list “Memory files”. It shows which files the session has loaded. If your rule is not in one of them, it is the first reason.

## Fix 1: make the mistake fail

If a program can find the mistake, let a program find it. Then the fix does not depend on the attention of a model.

- A wrong import? A lint rule.
- A wrong date format? A test.
- A push to `main`? A protected branch.
- A command that must never run? A `PreToolUse` [hook that stops it](https://code.claude.com/docs/en/hooks).

The agent sees the error, reads the message and corrects itself. So write the message like a good colleague: “Use formatDate() from src/dates.ts. toISOString() can change the date.”

## Fix 2: remove the trap

Ask why the mistake is so easy. Say that your tests need `npm run seed` first, and the agent forgets it each time. You can write a rule about it. Or you let `npm test` run the seed itself, and the problem is gone for people too.

## Fix 3: write it into CLAUDE.md, if it is always true

“Use pnpm, not npm” matters in every session. It belongs in `CLAUDE.md`. Make it short and concrete:

```diff
- Please make sure to always write clean code and to follow our conventions.
+ Use pnpm, not npm. The lockfile of npm breaks the build.
```

The second line says what to do, and what happens if you do not.

## Fix 4: use a rule for a path

Some rules are only about one part of the project. Claude Code can load them only there. It calls them path-scoped rules. Save a file such as `.claude/rules/migrations.md`:

```markdown
---
paths:
  - "migrations/*.sql"
---

Never edit a migration that is already on main. Add a new one.
```

It loads when Claude opens or edits a matching file with its own tools. This works well if your team uses only Claude Code and the rule is about files.

## Fix 5: save a lesson with a trigger

Many mistakes are not about one file. They are about a command, or about an error that nobody understands the first time. We made Oncebit for these. You save the rule once and say when it matters:

```sh
oncebit add "Run npm run seed before npm test. Without it every price test fails with ZoneTableError." \
  --topic test-setup --topic-summary "What the tests need" \
  --cmd "\bnpm (run )?test\b" --keyword ZoneTableError
```

From now on, the rule comes back at two moments:

- **The agent asks before the command.** A short text in `CLAUDE.md` tells it to.
- **The command fails.** The hook sees `ZoneTableError` and shows the rule right next to the error.

The second moment is strong, because the agent is looking for the reason right then. In our tests the agent named the fix at once in 3 of 3 runs, even without the instructions in `CLAUDE.md`. These are only a few runs in a small project, so take them as a hint, not as proof.

The rule is in your repository. Your teammates get it with the next `git pull`, even if they use [another agent](/agents/).

## Which fix for which mistake?

| The mistake | Best fix |
| --- | --- |
| Can be checked by a program | 1. A check |
| Happens because of a trap in the project | 2. Remove the trap |
| Matters in every session | 3. `CLAUDE.md` |
| Is about files, and everyone uses Claude Code | 4. A rule for a path |
| Is about a command or an error, or you use several agents | 5. A lesson |

## How to write a rule that works

- **One rule, one mistake.** Two sentences are enough.
- **Name the symptom.** `ZoneTableError` finds the rule again. “Tests are strange” does not.
- **Say why the easy fix is wrong.** Otherwise the agent tries it first.
- **Say what to do, and not only what to avoid.**

```diff
- Be careful with the tests.
+ Run npm run seed before npm test. Do not mock the zone table: the price tests then pass with wrong prices.
```

## If it still happens

No text can force a model. If a rule was there and the agent did not follow it, do not write it again in capital letters. Use a stronger fix from this list: a check, or a project without the trap.

Look at the shell too. `npm test | tail` ends without an error, even if the tests fail, because the exit code comes from `tail`. Then no hook starts, and the agent may think that all is well.
