# Oncebit architecture decisions

Decisions 1 to 5 come from 0.1.2. The others are of 24 to 26 December 2026 and belong to 0.5.0. Revisit them when the evidence below changes. Add a dated decision for a changed boundary and link to the tests that demonstrate the replacement.

## 1. One package with separate library and binary targets

The Rust library owns values, matching and portable text conversion. The CLI and host adapter own side effects. This keeps direct embedding small, works offline and gives every transport one ranking policy. The cost is that internal modules share a build and release cycle.

**Revisit when** a second binding needs its own build dependencies or independent release schedule. Split that binding into a workspace member. Keep the public crate and black-box tests stable. Introduce a port for a second implementation only after both callers need the same operation.

## 2. One shared writer and a disposable projection

> Replaced by decision 6 for the graph. The projection stays disposable.

AgentsMesh owns its lesson graph. Oncebit sync reads it and links reviewed by the repository. This avoids competing writes during partial migration. The cost is a second representation with limited trigger coverage. A cache miss says nothing about whether an ordinary host rule exists.

**Revisit when** the graph can make a lossless round trip and lifecycle, migration and rollback tests pass. Start with read-only comparisons. Transfer write authority explicitly, one repository at a time. Stop if older readers lose any relationships.

## 3. In-memory posting lists and query-local state

Exact targets map to offsets in a lesson vector. Readers can share a built index. Per-query state keeps concurrent sessions independent. Frequent matches require temporary memory proportional to the number of unique hits. The current CLI rebuilds its index for each invocation.

**Revisit when** profiling shows input reads or parsing dominate repeated calls. First benchmark a reused index in a trusted, long-lived host. Consider a persistent local index only if rebuild time or memory remains unacceptable. Measure resident memory, cold startup, warm p95 and update cost on the same fixtures.

## 4. Separate ranked retrieval from delivery

Standalone callers own their limit. Integrated callers need all matching reviewed IDs so they can exclude previously delivered or inactive lessons. A fixed overfetch limit fails for large seen sets. Transferring every matching ID can become expensive for heavily shared targets.

The lessons feature keeps the same order inside one program: it removes shown lessons first, then ranks and cuts, as AgentsMesh does. The [session tests](../tests/session.rs) hold the case of three matches with two already shown.

**Revisit when** candidate transfer becomes a measured bottleneck. Use an eligibility-aware binding or pages tied to one immutable snapshot and stable ordering. Test exclusions beyond 100 hits, duplicate targets, stale cursors and changes during pagination. Keep delivery state in the host.

## 5. Treat recall as advice

A reviewed link identifies a relevant check. It cannot grant permission to execute commands or change CI policy. This keeps the core usable by local tools without giving lesson authors authority over the runner.

**Revisit automation when** the host can resolve approved check IDs through trusted configuration. Verify repairs against the original failure and a nearby valid case. Track false positives, first-patch failures and completion on held-out tasks before making any policy mandatory.

## 6. Two programs, one graph (24 December 2026)

Oncebit writes `.agentsmesh/lessons/lessons.json`. Decision 2 asked for a lossless round trip and for lifecycle, migration and rollback tests before that. The [golden tests](../tests/golden) compare every step with AgentsMesh. The [side-by-side runs](../tests/parity) let the two programs take turns in one project and compare all files. Both take the same lock and write the same bytes, so a team can use either program, and going back needs no conversion.

**Revisit when** AgentsMesh changes the graph version or the lock. Follow the steps in the [port guide](agentsmesh-port.md#follow-a-newer-agentsmesh) before anyone runs the new version next to this one.

## 7. A port, not a redesign (24 December 2026)

The lessons feature copies the results of the host, including odd ones, and proves it with the host's own answers. A better ranking or matcher would make two programs disagree about one graph. The cost is code that imitates JavaScript, such as key order, number format and text units, kept apart in `src/js`.

**Revisit when** Oncebit becomes the only program for a project. Then change one behavior at a time, with a new golden file.

## 8. The exact index stays separate (24 December 2026)

`oncebit lessons` does not read `.oncebit/links.json`. Links to functions and checks need a caller that knows them, and agent hooks report only files and commands. Mixing the links in would also break decision 7. The adapter joins both answers for hosts that want them.

**Revisit when** a hook or tool reports functions or failed check IDs.

## 9. Read the sources when the snapshot is old (24 December 2026)

Every captured lesson changes the graph, so the snapshot of the exact index was stale most of the time, and each lookup failed until the next sync. The program reads the graph itself now. It uses the snapshot only while it is current. `validate --agentsmesh` stays strict. The [adapter tests](../tests/adapter.test.mjs) and the [host comparison](../tests/agentsmesh.integration.mjs) check that both ways give the same rows.

**Revisit when** nobody measures a benefit of the snapshot any more. Then remove it together with `sync`.

## 10. One bad record costs one record (24 December 2026)

A retired lesson in the links, a rule the format cannot hold or a file outside the project used to stop the whole lookup. Now that record is left out and reported. Lessons retire every week, and advice that is optional must not depend on perfect data. Malformed links still fail, because they are mistakes of the author. The [adapter tests](../tests/adapter.test.mjs) cover each case.

**Revisit when** reports are ignored in practice. A check in CI could then ask for clean links.

## 11. No external crates (24 December 2026)

JSON, YAML, SHA-1, patterns, the file lock and the MCP protocol are written here. The release stays free of downloads and of supply chain risk, and starts in a few milliseconds. The cost is more code to own. A native Node.js binding needs external crates or unsafe code, so the Node.js entry starts the program instead.

**Revisit when** one of these parts needs features beyond the tested subset, for example a full YAML writer.

## 12. The hook entry keeps the words of AgentsMesh (24 December 2026)

`oncebit init --lessons` writes `oncebit agentsmesh lessons hook` into `.agentsmesh/hooks.yaml`. The program ignores the second word. AgentsMesh 0.44 takes a command for its recall hook only when it holds `agentsmesh lessons hook`. It then leaves the hook out of events whose answer the agent never reads. With the short form, a test project got nine such useless entries for Cursor, Copilot, Gemini CLI and Windsurf, and nine lint warnings. Worse, a lesson printed there counts as shown, so the agent would not get it later. The [setup scenarios](../tests/parity/scenarios) hold the entry.

**Revisit when** AgentsMesh recognizes `oncebit lessons hook`. Then write the short form.

## 13. Limits where the host has none (25 December 2026)

The files of the lessons feature come with a repository, so a stranger may have written them. AgentsMesh follows links out of the project, and it keeps every compiled pattern and names every twin of a rule. One of our own tests fed the merge driver its own output again and again, and the text grew until the computer stopped. So there are limits: no text above the size that Node.js can hold, at most 300,000 states of compiled patterns in memory, 300 characters for an id, 20 named twins for each finding, 10,000 listed wrong references, 2 MB for a YAML file, 16 MB of copies from its aliases, 64 MB for the lessons of an old store, and no write through a link out of the Git checkout. Real projects are far below all of them. The tests are in [limits.rs](../tests/limits.rs) and [links.rs](../tests/links.rs).

An id is cut nowhere: a graph with a longer one is refused as a whole, because a changed id would break the references to it.

**Revisit when** a real project meets one of these limits, or AgentsMesh gets limits of its own. Then use the same ones.

## 14. The hook shows the rule for this file first (25 December 2026)

AgentsMesh 0.44.0 picks rules for the hook in weak ways. The warning about a failure that came back names the first two rules by ID. The files of a patch use the five places in the order of the patch, so the first file can take them all. And the ranker adds up rank positions, so many broad rules of one topic can push out the only rule that was written for the file.

**The rule that names the file comes first.** When a trigger names this very file, the best such rule takes the first place. It is one rule only, the others keep the order of the ranker. `oncebit lessons query` ranks as before, because a person can ask for more than five rules.

**The files take turns.** They are taken by path, eight at most, and the files of the project itself go before those outside it or in a project nested in it. In each round every file offers its best rule that is not shown yet, and the more specific match comes first. A rule that several files offer takes one place. Each file has the full token budget, and of the files that offer the same rule the one with the shortest list pays, so a file with many rules of its own keeps its budget for them. In 4,353 random patches with small budgets no answer had fewer rules than before.

**The warning takes the rules that name this very file first**, then the ones with the most specific trigger: a narrow one that few rules share. For a command, the rules with a command pattern come first, and of these the pattern that fixes most of its text: `^git commit -m` before `git`. We also tried to sort by narrow triggers alone. That was worse when only patterns match: a rule for `tests/**/*removed*.test.ts` lost to rules that nine lessons share. The warning looks at every file of a patch, not only at the first eight, because it ranks only for files that keep failing.

We replayed 407 commits of AgentsMesh with two to eight files on its own graph of 807 lessons. In that graph 294 files have a rule for their own path:

| | Before | Now |
| --- | ---: | ---: |
| First edit of a file: a rule for its own path is shown | 280 of 294 | 294 of 294 |
| First edit of a file: that rule has the first place | 218 of 294 | 294 of 294 |
| Files in commits: a rule for their own path is shown | 304 of 442 | 434 of 442 |
| Files in commits: the rule that the ranker puts first is shown | 1007 of 1505 | 1438 of 1505 |
| Files with a rule for their own path that is in the warning | 77 of 115 | 115 of 115 |
| Commits where another order of the files gives other rules | 333 | 0 |
| AgentsMesh, one file | 14 ms | 14 ms |
| AgentsMesh, eight files | 14 ms | 27 ms |
| AgentsMesh, eight files, full outcome log, four that keep failing | 48 ms | 44 ms |

The times are for one call in a running process. Eight files cost more now, because all of them are looked at. The outcome log is read once for the warning, not once for each file. As a new process, with a full log and a patch of 200 files of which 20 keep failing, the hook takes 50 ms here and 337 ms in AgentsMesh.

**A failure is logged for the right file, without secrets.** A failed patch counts for the file that its error names first, else for its own first file. The lines that an error quotes can name other files, so the place counts, not the length of the path. A patch belongs to the project of its first file by path that is in one. Tokens and the values of named secrets (`DB_PASSWORD=…`, `--auth-token …`) are masked before an error goes into the outcome log, and a token is never taken as a program or subcommand. The apostrophe of `can't` is not read as an opening quote, because it hid the words after it and left a quoted password in the text. This is a net for known shapes: a password that looks like a normal word can stay in the log, which is local and ignored by Git.

Two smaller things changed too. Without a session ID the rules of a warning no longer take places from the rules below it. The recall log gets one row for each of the files that are looked at, also for one that shows no rule. The outcome log gets one row for each shown rule, for the file it was shown for.

The same change was made in AgentsMesh on the same day, so decision 7 still holds: both programs give the same answers. AgentsMesh has not released it yet. The [recorded answers](../tests/golden/hook.json) and the [side-by-side scenarios](../tests/parity/scenarios) come from the changed AgentsMesh.

**Revisit when** AgentsMesh releases the change in another form.

## 15. A failure is named by its error line (25 December 2026)

The hook warns when the same action fails again with the same error. For that it reduces a failure to an error class, and a command to a command class. Both were too weak in AgentsMesh and here.

**The error class.** It was the first line behind `Exit code N`. Most tools print a banner or a bare path there, so all failures of eslint, vitest, jest, pytest or cargo had one class, and the warning counted different errors as one. Now the output is searched, in this order:

1. a failed test,
2. a line with an error label, such as `error[E0425]: …` or `fatal: …`,
3. a fixed phrase, such as `command not found`,
4. a loose word, such as `cannot`,
5. a line that only says that another program failed,
6. the first line with words.

A failed test goes first, because the text of most assertions is the same when its values are gone. A line without words, such as a path, never names an error. Lines that pass or warn are skipped, and so are most lines of printed source code. Only the output of a command is searched. The text of a failed edit can hold the content of a file, so there the first line still counts.

| Tool | Before | Now |
| --- | --- | --- |
| eslint | `…` | `…:… error … is assigned a value but never used no-unused-vars` |
| vitest | `run v….….… …` | `fail … > math > adds numbers` |
| pytest | `====== test session starts ======` | `failed …::testsum::test_add - assert … == …` |
| cargo build | `compiling app v….….… …` | `error[e…]: cannot find value … in this scope` |
| Python | `traceback (most recent call last):` | `keyerror: …` |
| curl | `% total % received % xferd …` | `curl: (…) the requested url returned error: 404` |

We compared the classes of 59 failures of common tools: 45 different classes before, 59 now. They are a [recorded table](../tests/golden/error-class.json) that comes from the tests of AgentsMesh. In 60 failures of real sessions with a clear error line, that line gave the class 5 times before and 53 times now. In the other 7 an earlier error line of the same output won.

**Numbers.** They are still replaced by `…`, because lines, counts and times change from run to run, and the message tells compiler errors apart. The one exception is an HTTP status right behind `error`, `code`, `status` or `http`: 404 means a wrong address and 503 a server that is down, and nothing else in the line says so.

**The command class.** A flag value with spaces is skipped as a whole, in quotes, in `$( )` or with `\ `. `git -c user.name="Release Bot CI" commit` was `git Bot` and is `git commit`. A comment ends at the end of its line, so the apostrophe of `# Don't …` no longer hides the command below it, and a command inside a comment counts for nothing.

**The cost.** Some classes changed, so records that are already in a log do not count together with new ones. The warning looks back 24 hours only. The lists of words and labels are in English. A tool that fails in another language or in its own way is named by its first line with words. A test that fails again for another reason counts as the same failure.

The same change was made in AgentsMesh on the same day ([decision 7](#7-a-port-not-a-redesign-24-december-2026)). Both use the same patterns, without look-around, because our small regular expression engine has none. About 40,000 random outputs and 24,000 random commands gave the same classes in both programs. The tests are in [error_class.rs](../tests/error_class.rs) and [command.rs](../tests/command.rs), and the [side-by-side scenarios](../tests/parity/scenarios/hook-classes.mjs) check the hook.

**Revisit when** the log of a real project shows a class that many different failures share. Then add the output to the table of AgentsMesh first.

## 16. Each agent has its own list, and the texts say what to do (25 December 2026)

We tried both programs with real sessions of Claude Code and Codex. Three things in the shared design did not work.

**Two agents shared one list of shown rules.** Without `AGENTSMESH_SESSION_ID`, `--session auto` meant one list per project and day. The second agent was told `(no new matches: 1 already shown this session)` for a rule it had never seen, and edited the file without it. Now the session of the agent counts: `CLAUDE_CODE_SESSION_ID` in Claude Code, `CODEX_THREAD_ID` in Codex. If both are set, one agent was started inside the other, and the two ids together name the inner one. Other tools name no session, so they still share the list of the day. A start of a session clears its own list and the list of the day, not the lists of other sessions.

**The list stays apart from the one of the hook.** A shell command of a Claude Code subagent has the session id of its parent, and nothing tells the two apart. With one common list, the agent's own recall would hide each rule that the hook had shown only to the parent. The price: a rule can come twice, once by the hook and once by the agent's own recall. A subagent still shares the list with the recalls that its parent ran itself. The hook has a separate list for each subagent, so the rule comes at the latest with the edit.

**The texts left things out.** The block in the root rule showed only `--trigger-file`, so two of three agents tied a rule about `npm test` to a file, where it did not come back. It did not say how to make a topic, so the first capture was refused in eight sessions. It ended with "No shell: use `lessons_query` / `lessons_add`", and Codex looked for these tools, did not find them and saved nothing, although it had a shell. The block now names the trigger for a command and the flags for a topic, and says that the commands run in the shell. The reminder after a failure names the flags too. The block is in every session of every agent, so it must stay short: it grew from 918 to 1,045 characters, with a limit in the tests of AgentsMesh.

The same change was made in AgentsMesh on the same day ([decision 7](#7-a-port-not-a-redesign-24-december-2026)). The tests are in [environment.rs](../tests/environment.rs) and the [side-by-side scenarios](../tests/parity/scenarios/hook-sessions.mjs).

**Revisit when** a host tells its shell commands which subagent runs them, or when Cursor, Copilot or Gemini CLI export a session id.

## 17. A new context has a new list, and one query takes several files (26 December 2026)

A second test with real sessions found five small problems in both programs.

**The list came back too late in the sandbox.** `/compact` and `/clear` take rules out of the context, so the hook clears the lists of the session. In the sandbox of Claude Code the shell has its own temp folder. The hook does not know it, so there the list of the agent's own queries stayed, and a rule that was gone from the context was still hidden. Now the hook does not have to find the list. At each start of a context it writes `AGENTSMESH_LESSONS_CONTEXT` with a new value into the file that Claude Code loads before each shell command (`CLAUDE_ENV_FILE`). `--session auto` takes this value into the name of the list, so the shell starts a new one. On `resume` the old value stays. If it is gone, the hook writes a new one, because without a value the shell would find a list from before an earlier `/compact`. A user can set `CLAUDE_ENV_FILE` too, for a script of their own. So the hook writes only when `CLAUDE_CODE_SESSION_ID` is the session that it was called for. In other tools nothing changes. An `AGENTSMESH_SESSION_ID` still wins, and its list has the old limits: it ends after 30 minutes without a query, and each rule may come again one hour after it was shown.

**One query takes several files.** Agents wrote `--file a --file b` before a change of two files, and got an error in place of rules. Each file is a query of its own now, and the files share the places as in the hook ([decision 14](#14-the-hook-shows-the-rule-for-this-file-first-25-december-2026)). The limits hold for the whole answer, so many files in one query can leave some without a rule. `--file $A --file $B` with an empty `$A` is refused: before, the parser lost the files in front of a missing value without a word. With one file nothing changed. `--cmd` still takes one value: no session gave two.

**`--session` is accepted everywhere.** The block in the root rule tells agents to add `--session auto` to each query, and they add it to `add` and `topics` too. It changes nothing there. Other unknown flags are still refused, because a typing mistake must not lose a trigger.

**`--topic` stands in each text about a new topic.** `New topic: --new-topic --topic-summary "…"` was read as a replacement for `--topic`. The block is now 1,062 characters long.

**The way back names the merge driver.** AgentsMesh never replaces a driver that it did not set, so after going back Git still called Oncebit. AgentsMesh now prints the command that sets its own driver, or the reason why Git could not start it, and our [guide](lessons.md#use-it-beside-agentsmesh-and-go-back) has the step. We did not teach AgentsMesh the command of Oncebit: a value that a user set must stay.

The same changes were made in AgentsMesh on the same day ([decision 7](#7-a-port-not-a-redesign-24-december-2026)). The tests are in [environment.rs](../tests/environment.rs), [recall.rs](../tests/recall.rs) and the [side-by-side scenarios](../tests/parity/scenarios).

**Revisit when** Claude Code no longer loads `CLAUDE_ENV_FILE`, or another host offers such a file. Also when logs show queries with many files where some get no rule.
