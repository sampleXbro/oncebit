---
name: How it works
title: How Oncebit gives coding agents a memory for mistakes
description: A failure becomes a rule, a rule gets triggers, and a trigger brings it back. See each step with real output, and what the agent reads at which moment.
heading: From a failure to a rule that comes back
lead: Four steps, all on your computer. You can read and change the result at any time, because it is one text file in your repository.
shape: field
updated: 2026-12-27
next: agents/ What each agent supports | guides/claude-code-keeps-making-the-same-mistake/ When Claude Code repeats a mistake | docs/ The manual
---

## 1. Something goes wrong

A command fails, or you correct your agent. In Claude Code, Cursor and GitHub Copilot a hook notices the failure. First it looks for a rule that names this error. If there is one, the agent gets it at once. Then the hook reminds the agent to save a new rule if it learned something:

```terminal What the agent gets after a failure
# npm test failed, and no rule knows the error yet
A tool call just failed. If this surfaced a reusable rule
(a wrong assumption, a non-obvious fix, a regression, or
repeated friction), capture it now — otherwise continue:
  oncebit add "<imperative rule>" --topic <id>
    --cmd '\bnpm test\b'
  New topic: --topic <new-id> --topic-summary "<text>"
  Rule shape: cite the symptom, and say why the obvious
  fix is wrong.
```

Oncebit never writes a rule on its own. The agent or a person does, and you see it in the next pull request.

## 2. The fix becomes one rule

A good rule is one or two sentences long. It says what to do, and which symptom shows that you forgot it.

```terminal The agent saves the rule (shortened)
$ oncebit add "Run npm run seed before npm test. Without it the zone table is empty and every price test fails with ZoneTableError." \
  --topic test-setup --topic-summary "What the tests need" \
  --cmd "\bnpm (run )?test\b" --keyword ZoneTableError
✓ Added lesson: test-setup-run-npm-run-seed-before
```

If the rule exists already, the new triggers are added to it. A trigger that matches everything is refused:

```terminal A trigger that is too wide (shortened)
$ oncebit add "Be careful" --topic test-setup --file "**/*"
✗ File glob "**/*" matches every file, so the lesson would be recalled on every edit.
```

## 3. The triggers wait

Each rule has at least one trigger. It says when the rule matters:

| Trigger | The rule comes when | Example |
| --- | --- | --- |
| File | the agent edits a matching file | `--file "src/cli/*.ts"` |
| Command | the agent runs a matching command | `--cmd "\bgit commit\b"` |
| Word | the task or the error mentions it | `--keyword ZoneTableError` |
| Always | every task, for the few rules that are always true | `--always` |

So a project can have hundreds of rules, and your agent still reads only the few that fit.

## 4. The rule comes back

There are two ways, and they work together.

**The agent asks.** The block that `oncebit init` writes into `CLAUDE.md` or `AGENTS.md` tells the agent to ask Oncebit before it edits a file or runs a command. Then it knows the rule before it starts.

```terminal The agent asks before a command
$ oncebit query --cmd "npm test" --session auto
› Run npm run seed before npm test. Without it the zone table is empty and every price test fails with ZoneTableError.
```

**The hook adds it.** An agent can forget to ask. The hook is the safety net: your tool calls Oncebit at each event, and Oncebit answers with the rules that fit. The same rule is not shown twice in a session, unless the context is cleared or the same failure comes back.

> **When does the agent read it?** In Claude Code and Codex the hook starts before an edit or a command, but the agent reads the added text on its next step, together with the result. So the hook cannot change the edit that is already on its way. It helps the agent to correct it at once. Only a rule that the agent asked for is there before the edit.

## Which rules come first

If many rules fit, the best ones win, and a budget keeps the answer short:

- In the hook, a rule that names the edited file always comes first.
- After that, the order depends most on how specific the trigger is.
- The hook shows five matching rules at most. The rules for every task, and a warning when the same action keeps failing, come on top. A query shows ten matching rules at most, in about 1,200 tokens. With `--always` the rules for every task come on top, in about 600 tokens.
- Rules that were shown and did not help move down.

## Keep the rules fresh

Code moves, and rules get old. `oncebit validate` names rules whose files are gone. When Git shows that a file was renamed, it tells you the new name. `oncebit deprecate` retires a rule and can point to the better one.

## What it cannot do

- It cannot force an agent to follow a rule. A test or a lint rule can stop a mistake every time, so [use them where you can](/compare/).
- It does not see failures that the shell hides. In `npm test | tail` the exit code comes from `tail`, so no hook fires.
- Codex does not tell its hooks that a command failed, so there the reminder is missing. See [what each agent supports](/agents/).
