---
name: Questions
title: Oncebit FAQ: questions about agent memory and lessons
description: Answers about Oncebit: old or wrong lessons, tokens, privacy, npm or Homebrew, Windows, CLAUDE.md, auto memory, teams, and how to remove it.
heading: Questions and answers
lead: Short answers first. The links go to the details.
shape: lock
updated: 2026-12-27
next: compare/ Compare it with other ways | install/ Install Oncebit | docs/ The manual
---

## The idea

### What is Oncebit in one sentence?

A free program on your computer that saves what your coding agent learned from a mistake as a short rule in your repository, and shows the rule again when the same file, command or error comes up.

### Why the name?

“Once bitten, twice shy”, and a bit is the smallest piece of information. The logo is a bit with one bite taken out. One small bit stays in the corner and remembers it.

### Do I need this if I have CLAUDE.md or AGENTS.md?

Keep that file. It is the right place for the few things that are true for every task. Oncebit is for the many small rules that matter only in one place. [How to split them](/guides/claude-md-too-long/).

### Claude Code has auto memory. What is the difference?

Auto memory saves notes that Claude writes for itself. [By default](https://code.claude.com/docs/en/memory) it lives in your home folder, and Claude decides which notes to open. Lessons live in the repository, your team reviews them, other agents read them too, and a trigger decides when they come back. You can use both.

## What the agent does

### Does it block my agent?

No. A lesson is advice. If anything goes wrong inside Oncebit, it gives no rules and lets the agent go on.

### Does the agent always follow the rules?

No. In [our small tests](https://github.com/sampleXbro/oncebit/blob/main/VALIDATION.md#sessions-with-real-agents) Claude Code used the saved lessons in 4 of 4 new sessions. A small model in Codex saved nothing by itself, but it used lessons that were already there. For a mistake that must never happen, write a test or a lint rule.

### How many tokens does it cost?

One rule is about 90 tokens. Before an edit or a command the hook adds five matching rules at most, and nothing when no rule fits. The few rules for every task come once, and after a failure there can be a short reminder. The instructions add about 130 words to each session. A query stays below about 1,200 tokens, and the rules for every task can add up to about 600 once in a session. You can [lower the limit](/docs/#settings).

### Who writes the lessons?

The agent, when the instructions or the hook remind it, or you. Oncebit never writes one on its own.

## Old and wrong lessons

### What happens when a lesson is out of date?

`oncebit validate` finds rules whose files are gone and shows the new name of a renamed file. You retire a rule with `oncebit deprecate`, or join two rules with `oncebit merge`.

### What if a lesson is wrong?

Retire it, and point to the correct one. A new lesson is a change in a file in Git, so you can also catch it in the review.

### Can a lesson from a stranger’s repository harm me?

It is text that your agent reads, so review it like code. Oncebit marks each rule as content of the project, never runs anything from it, and limits its length. [More about safety](/docs/#safety).

## Privacy

### Does anything leave my computer?

Not through Oncebit. It has no network code and no account. Your agent sends the text of a rule to its own model, like every other text it reads.

### What do the logs store?

The path of a file or the name of a command, the ids of the rules that were shown, and one short line that names an error. Known kinds of tokens, passwords, addresses and paths are masked. The logs stay on your computer and out of Git, and [one setting](/docs/#settings) switches them off.

## Systems and teams

### Which systems does it run on?

%before
The first release brings programs for macOS, Linux and Windows, for Intel and ARM processors. Until then, [build it from source](/install/). So far it has been tested only on macOS with an Apple chip.
%after
macOS, Linux and Windows, on Intel and ARM processors. [Install it](/install/).
%end

### Homebrew, npm or something else?

On macOS and Linux take Homebrew. On Windows take Scoop, because Homebrew does not run on Windows itself. npm, pnpm and Yarn work on every system, but there each call starts Node.js first, so a hook takes about 36 ms in place of 3 ms on our Apple laptop. [All ways to install it](/install/).

### Do I need Node.js?

Only if you install it with npm, pnpm or Yarn. Oncebit itself is one program without dependencies.

### Do my teammates need it too?

They need it to get the rules automatically. Without it their hooks do nothing, and the rules stay readable text. One case needs care: in Claude Code on Windows without Git Bash, a hook whose program is missing can block an edit. [The Windows notes](/agents/claude-code/#on-windows) show the form that avoids it.

### What about merge conflicts?

Two branches can add rules on the same day. A merge driver joins them. [How it works in a team](/guides/share-agent-memory-with-git/).

### What does AgentsMesh have to do with it?

The idea began there. [AgentsMesh](https://github.com/sampleXbro/agentsmesh) keeps the settings of many coding agents in one place, and it has lessons too. Oncebit is a product of its own and does only this one thing. You do not need AgentsMesh. If your project uses it, both programs work with the same rules. [How that works](/docs/#use-it-with-agentsmesh).

### How do I remove it?

Delete the hooks, the marked block in your instructions and the skill folder, then the program. [All steps](/docs/#take-oncebit-out-of-a-project).
