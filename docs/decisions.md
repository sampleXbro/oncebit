# Oncebit architecture decisions

Decisions 1 to 5 come from 0.1.2. The others are of 24 to 27 December 2026 and belong to 0.5.0. The lessons began in another program, a TypeScript tool for the settings of many coding agents. The texts call it *the first program*. Until [decision 31](#31-oncebit-stands-alone-27-december-2026) both worked with the same files. The texts of 24 to 26 December name the commands of that time, such as `oncebit lessons query`. [Decision 27](#27-oncebit-is-its-own-product-27-december-2026) explains the new names, and the [command reference](commands.md#older-forms) maps the old ones. Revisit them when the evidence below changes. Add a dated decision for a changed boundary and link to the tests that demonstrate the replacement.

## 1. One package with separate library and binary targets

The Rust library owns values, matching and portable text conversion. The CLI and host adapter own side effects. This keeps direct embedding small, works offline and gives every transport one ranking policy. The cost is that internal modules share a build and release cycle.

**Revisit when** a second binding needs its own build dependencies or independent release schedule. Split that binding into a workspace member. Keep the public crate and black-box tests stable. Introduce a port for a second implementation only after both callers need the same operation.

## 2. One shared writer and a disposable projection

> Replaced by [decision 31](#31-oncebit-stands-alone-27-december-2026): Oncebit owns its rules. The projection stays disposable.

The first program owned the file with the rules. Oncebit only read it, together with links reviewed by the repository. This avoided competing writes. The cost was a second representation with limited trigger coverage. A cache miss says nothing about whether an ordinary rule exists.

## 3. In-memory posting lists and query-local state

Exact targets map to offsets in a lesson vector. Readers can share a built index. Per-query state keeps concurrent sessions independent. Frequent matches require temporary memory proportional to the number of unique hits. The current CLI rebuilds its index for each invocation.

**Revisit when** profiling shows input reads or parsing dominate repeated calls. First benchmark a reused index in a trusted, long-lived host. Consider a persistent local index only if rebuild time or memory remains unacceptable. Measure resident memory, cold startup, warm p95 and update cost on the same fixtures.

## 4. Separate ranked retrieval from delivery

Standalone callers own their limit. Integrated callers need all matching reviewed IDs so they can exclude previously delivered or inactive lessons. A fixed overfetch limit fails for large seen sets. Transferring every matching ID can become expensive for heavily shared targets.

The lessons feature keeps the same order inside one program: it removes shown lessons first, then ranks and cuts. The [session tests](../tests/session.rs) hold the case of three matches with two already shown.

**Revisit when** candidate transfer becomes a measured bottleneck. Use an eligibility-aware binding or pages tied to one immutable snapshot and stable ordering. Test exclusions beyond 100 hits, duplicate targets, stale cursors and changes during pagination. Keep delivery state in the host.

## 5. Treat recall as advice

A reviewed link identifies a relevant check. It cannot grant permission to execute commands or change CI policy. This keeps the core usable by local tools without giving lesson authors authority over the runner.

**Revisit automation when** the host can resolve approved check IDs through trusted configuration. Verify repairs against the original failure and a nearby valid case. Track false positives, first-patch failures and completion on held-out tasks before making any policy mandatory.

## 6. Two programs, one graph (24 December 2026)

> Ended by [decision 31](#31-oncebit-stands-alone-27-december-2026).

Oncebit wrote the same file as the first program, with the same lock and the same bytes. The golden tests compared every step, and side-by-side runs let the two programs take turns in one project. So a team could use either one while Oncebit was new.

## 7. A port, not a redesign (24 December 2026)

> Replaced by [decision 27](#27-oncebit-is-its-own-product-27-december-2026).

The lessons feature copied the results of the first program, including odd ones, and proved it with the answers of that program. A better ranking or matcher would have made two programs disagree about one graph. The cost is code that imitates JavaScript, such as key order, number format and text units, kept apart in `src/js`.

**Revisit when** this code is in the way of a change. Then change one behavior at a time, with a new golden file.

## 8. The exact index stays separate (24 December 2026)

`oncebit lessons` does not read `.oncebit/links.json`. Links to functions and checks need a caller that knows them, and agent hooks report only files and commands. The adapter joins both answers for hosts that want them.

**Revisit when** a hook or tool reports functions or failed check IDs.

## 9. Read the sources when the snapshot is old (24 December 2026)

Every captured lesson changes the graph, so the snapshot of the exact index was stale most of the time, and each lookup failed until the next sync. The program reads the graph itself now. It uses the snapshot only while it is current. `index validate --project` stays strict. The [adapter tests](../tests/adapter.test.mjs) check that both ways give the same rows.

**Revisit when** nobody measures a benefit of the snapshot any more. Then remove it together with `sync`.

## 10. One bad record costs one record (24 December 2026)

A retired lesson in the links, a rule the format cannot hold or a file outside the project used to stop the whole lookup. Now that record is left out and reported. Lessons retire every week, and advice that is optional must not depend on perfect data. Malformed links still fail, because they are mistakes of the author. (Since [decision 19](#19-validate-helps-to-repair-and-never-repairs-26-december-2026) this holds only for `sync`.) The [adapter tests](../tests/adapter.test.mjs) cover each case.

**Revisit when** reports are ignored in practice. A check in CI could then ask for clean links.

## 11. No external crates (24 December 2026)

JSON, SHA-1, patterns, the file lock and the MCP protocol are written here. The release stays free of downloads and of supply chain risk, and starts in a few milliseconds. The cost is more code to own. A native Node.js binding needs external crates or unsafe code, so the Node.js entry starts the program instead.

**Revisit when** one of these parts needs features beyond the tested subset.

## 12. The hook entry keeps the words of the first program (24 December 2026)

> Ended by [decision 31](#31-oncebit-stands-alone-27-december-2026). The files of the agents get `oncebit hook`, see [decision 29](#29-init-connects-the-agents-27-december-2026).

Setup wrote a hook into the neutral files of the first program, which made the files of the agents from them. That program recognized its recall hook only by three words of its own command, so the entry kept them.

## 13. Limits for files of a stranger (25 December 2026)

The files of the lessons feature come with a repository, so a stranger may have written them. The first version followed links out of the project, kept every compiled pattern and named every twin of a rule. One of our own tests fed the merge driver its own output again and again, and the text grew until the computer stopped. So there are limits: no text above the size that Node.js can hold, at most 300,000 states of compiled patterns in memory, 300 characters for an id, 20 named twins for each finding, 10,000 listed wrong references, and no write through a link out of the Git checkout. Real projects are far below all of them. The tests are in [limits.rs](../tests/limits.rs) and [links.rs](../tests/links.rs).

An id is cut nowhere: a graph with a longer one is refused as a whole, because a changed id would break the references to it.

**Revisit when** a real project meets one of these limits.

## 14. The hook shows the rule for this file first (25 December 2026)

The first version picked rules for the hook in weak ways. The warning about a failure that came back names the first two rules by ID. The files of a patch use the five places in the order of the patch, so the first file can take them all. And the ranker adds up rank positions, so many broad rules of one topic can push out the only rule that was written for the file.

**The rule that names the file comes first.** When a trigger names this very file, the best such rule takes the first place. It is one rule only, the others keep the order of the ranker. `oncebit lessons query` ranks as before, because a person can ask for more than five rules.

**The files take turns.** They are taken by path, eight at most, and the files of the project itself go before those outside it or in a project nested in it. In each round every file offers its best rule that is not shown yet, and the more specific match comes first. A rule that several files offer takes one place. Each file has the full token budget, and of the files that offer the same rule the one with the shortest list pays, so a file with many rules of its own keeps its budget for them. In 4,353 random patches with small budgets no answer had fewer rules than before.

**The warning takes the rules that name this very file first**, then the ones with the most specific trigger: a narrow one that few rules share. For a command, the rules with a command pattern come first, and of these the pattern that fixes most of its text: `^git commit -m` before `git`. We also tried to sort by narrow triggers alone. That was worse when only patterns match: a rule for `tests/**/*removed*.test.ts` lost to rules that nine lessons share. The warning looks at every file of a patch, not only at the first eight, because it ranks only for files that keep failing.

We replayed 407 commits of a real TypeScript project with two to eight files on its own graph of 807 lessons. In that graph 294 files have a rule for their own path:

| | Before | Now |
| --- | ---: | ---: |
| First edit of a file: a rule for its own path is shown | 280 of 294 | 294 of 294 |
| First edit of a file: that rule has the first place | 218 of 294 | 294 of 294 |
| Files in commits: a rule for their own path is shown | 304 of 442 | 434 of 442 |
| Files in commits: the rule that the ranker puts first is shown | 1007 of 1505 | 1438 of 1505 |
| Files with a rule for their own path that is in the warning | 77 of 115 | 115 of 115 |
| Commits where another order of the files gives other rules | 333 | 0 |

The outcome log is read once for the warning, not once for each file. [Decision 22](#22-the-hook-does-only-the-work-that-its-answer-needs-26-december-2026) has the times.

**A failure is logged for the right file, without secrets.** A failed patch counts for the file that its error names first, else for its own first file. The lines that an error quotes can name other files, so the place counts, not the length of the path. A patch belongs to the project of its first file by path that is in one. Tokens and the values of named secrets (`DB_PASSWORD=…`, `--auth-token …`) are masked before an error goes into the outcome log, and a token is never taken as a program or subcommand. The apostrophe of `can't` is not read as an opening quote, because it hid the words after it and left a quoted password in the text. This is a net for known shapes: a password that looks like a normal word can stay in the log, which is local and ignored by Git.

Two smaller things changed too. Without a session ID the rules of a warning no longer take places from the rules below it. The recall log gets one row for each of the files that are looked at, also for one that shows no rule. The outcome log gets one row for each shown rule, for the file it was shown for.

The [recorded answers](../tests/golden/hook.json) and the [scenarios](../tests/parity/scenarios) hold these cases.

**Revisit when** the outcome log of a real project shows rules that come too late.

## 15. A failure is named by its error line (25 December 2026)

The hook warns when the same action fails again with the same error. For that it reduces a failure to an error class, and a command to a command class. Both were too weak.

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

We compared the classes of 59 failures of common tools: 45 different classes before, 59 now. They are a [recorded table](../tests/golden/error-class.json). In 60 failures of real sessions with a clear error line, that line gave the class 5 times before and 53 times now. In the other 7 an earlier error line of the same output won.

**Numbers.** They are still replaced by `…`, because lines, counts and times change from run to run, and the message tells compiler errors apart. The one exception is an HTTP status right behind `error`, `code`, `status` or `http`: 404 means a wrong address and 503 a server that is down, and nothing else in the line says so.

**The command class.** A flag value with spaces is skipped as a whole, in quotes, in `$( )` or with `\ `. `git -c user.name="Release Bot CI" commit` was `git Bot` and is `git commit`. A comment ends at the end of its line, so the apostrophe of `# Don't …` no longer hides the command below it, and a command inside a comment counts for nothing.

**The cost.** Some classes changed, so records that are already in a log do not count together with new ones. The warning looks back 24 hours only. The lists of words and labels are in English. A tool that fails in another language or in its own way is named by its first line with words. A test that fails again for another reason counts as the same failure.

The patterns have no look-around, because our small regular expression engine has none. The tests are in [error_class.rs](../tests/error_class.rs) and [command.rs](../tests/command.rs), and the [scenarios](../tests/parity/scenarios/hook-classes.mjs) check the hook.

**Revisit when** the log of a real project shows a class that many different failures share. Then add the output to the recorded table first.

## 16. Each agent has its own list, and the texts say what to do (25 December 2026)

We tried the lessons in real sessions of Claude Code and Codex. Three things in the design did not work.

**Two agents shared one list of shown rules.** Without `ONCEBIT_SESSION_ID`, `--session auto` meant one list per project and day. The second agent was told `(no new matches: 1 already shown this session)` for a rule it had never seen, and edited the file without it. Now the session of the agent counts: `CLAUDE_CODE_SESSION_ID` in Claude Code, `CODEX_THREAD_ID` in Codex. If both are set, one agent was started inside the other, and the two ids together name the inner one. Other tools name no session, so they still share the list of the day. A start of a session clears its own list and the list of the day, not the lists of other sessions.

**The list stays apart from the one of the hook.** A shell command of a Claude Code subagent has the session id of its parent, and nothing tells the two apart. With one common list, the agent's own recall would hide each rule that the hook had shown only to the parent. The price: a rule can come twice, once by the hook and once by the agent's own recall. A subagent still shares the list with the recalls that its parent ran itself. The hook has a separate list for each subagent, so the rule comes at the latest with the edit.

**The texts left things out.** The block in the root rule showed only `--trigger-file`, so two of three agents tied a rule about `npm test` to a file, where it did not come back. It did not say how to make a topic, so the first capture was refused in eight sessions. It ended with "No shell: use `lessons_query` / `lessons_add`", and Codex looked for these tools, did not find them and saved nothing, although it had a shell. The block now names the trigger for a command and the flags for a topic, and says that the commands run in the shell. The reminder after a failure names the flags too. The block is in every session of every agent, so it must stay short: it grew from 918 to 1,045 characters, with a limit in the tests.

The tests are in [environment.rs](../tests/environment.rs) and the [scenarios](../tests/parity/scenarios/hook-sessions.mjs).

**Revisit when** a host tells its shell commands which subagent runs them, or when Cursor, Copilot or Gemini CLI export a session id.

## 17. A new context has a new list, and one query takes several files (26 December 2026)

A second test with real sessions found four small problems.

**The list came back too late in the sandbox.** `/compact` and `/clear` take rules out of the context, so the hook clears the lists of the session. In the sandbox of Claude Code the shell has its own temp folder. The hook does not know it, so there the list of the agent's own queries stayed, and a rule that was gone from the context was still hidden. Now the hook does not have to find the list. At each start of a context it writes `ONCEBIT_CONTEXT` with a new value into the file that Claude Code loads before each shell command (`CLAUDE_ENV_FILE`). `--session auto` takes this value into the name of the list, so the shell starts a new one. On `resume` the old value stays. If it is gone, the hook writes a new one, because without a value the shell would find a list from before an earlier `/compact`. A user can set `CLAUDE_ENV_FILE` too, for a script of their own. So the hook writes only when `CLAUDE_CODE_SESSION_ID` is the session that it was called for. In other tools nothing changes. An `ONCEBIT_SESSION_ID` still wins, and its list has the old limits: it ends after 30 minutes without a query, and each rule may come again one hour after it was shown.

**One query takes several files.** Agents wrote `--file a --file b` before a change of two files, and got an error in place of rules. Each file is a query of its own now, and the files share the places as in the hook ([decision 14](#14-the-hook-shows-the-rule-for-this-file-first-25-december-2026)). The limits hold for the whole answer, so many files in one query can leave some without a rule. `--file $A --file $B` with an empty `$A` is refused: before, the parser lost the files in front of a missing value without a word. With one file nothing changed. `--cmd` still takes one value: no session gave two.

**`--session` is accepted everywhere.** The block in the root rule tells agents to add `--session auto` to each query, and they add it to `add` and `topics` too. It changes nothing there. Other unknown flags are still refused, because a typing mistake must not lose a trigger.

**`--topic` stands in each text about a new topic.** `New topic: --new-topic --topic-summary "…"` was read as a replacement for `--topic`. The block is now 1,062 characters long.

The tests are in [environment.rs](../tests/environment.rs), [recall.rs](../tests/recall.rs) and the [scenarios](../tests/parity/scenarios).

**Revisit when** Claude Code no longer loads `CLAUDE_ENV_FILE`, or another host offers such a file. Also when logs show queries with many files where some get no rule.

## 18. After a failure the known rule comes first (26 December 2026)

A second check against the design document of the lessons asked for this: after a failure, show the repair that is known. The hook asked for a new rule instead, although one could be in the graph.

**What the hook does now.** After a failed command or edit it shows up to two rules that this session has not seen, above the request for a new one. First come the rules with a keyword in the lines that name the error. After a failed test these are the name of the test and the line with its error. Then, only when the session has seen no rule for this action yet, the best ones for the file or the command. Before the search, paths are taken out of the line, because a word in a path says nothing about the error. A rule for the error also counts as known when the failure comes back, so the hook does not ask for a second one. Nothing is shown after a tool that a person stopped or that only reads.

**What it brings.** It depends on the triggers. In a real session the hook showed the fix right after `npm test` had failed with `ZoneTableError`, because the lesson had this name as a keyword. We also replayed 60 failures of a real project with 817 lessons. Only three brought a rule, and none of the three was a clear help: hardly any lesson there has the name of an error as a trigger. So the manual for agents now says that a lesson about an error needs this name. When no rule fits, nothing is shown and nothing is lost.

**What we tried and left out.** The hook looks for keywords in the new text of an edit. We also tried the old text, and the lines around a change in a Codex patch, on 1,200 real edits for each. The answer changed for 109 edits and 582 patches. Almost as many rules were lost as won (76 won and 67 lost, 475 won and 441 lost), because they take the same five places. We saw no gain, so the hook reads only what is new.

**Codex does not say that a command failed.** Its event after a command holds only the printed text, without an exit code, and it has no event for a failure ([openai/codex#24907](https://github.com/openai/codex/issues/24907)). Words such as "error" are in many good outputs, so we do not guess. In Codex the rules come before the action, and the root rule asks the agent to save a lesson.

**E-mail addresses stay out of the logs.** The outcome log and the hints mask them now, like tokens.

The tests are in [known_rules.rs](../tests/known_rules.rs) and the [scenarios](../tests/parity/scenarios/hook-known.mjs).

**Revisit when** Codex sends the exit code, or when the outcome log shows that these rules do not stop the next failure.

## 19. `validate` helps to repair, and never repairs (26 December 2026)

A file moves, and its rule is lost without a sound. Two checks were possible only with Node.js, or only by hand.

- **A renamed file.** `lessons validate` already said that a path is gone. Now it also names the new path, when Git shows one that is still there. It follows several renames in the order of time. It says nothing for a glob or after a deletion, because no name is better than a wrong one.
- **The links.** `lessons validate` reads `.oncebit/links.json`, when the project has one. It names links to lessons that are gone or retired, to files that moved, and to functions whose name is no longer in the file. These are warnings: links are advice and must not stop a merge.
- **One bad link costs one link.** This changes a part of [decision 10](#10-one-bad-record-costs-one-record-24-december-2026). A lookup leaves a malformed link out and says so on standard error. `sync` still refuses the whole file, because there the author is present. A file that is no list still stops the lookup.

We do not change the graph by ourselves. A path of the same name can mean another thing after a move, and only a person or an agent who reads the rule can tell.

**What we did not build.** The design document also describes a fingerprint of each function, trusted test selectors and a check that runs against the broken and the repaired version. No agent sends function names or check ids to its hooks today, so nothing could use them. The simple check of the name finds the common case.

Three smaller ideas of that document are left out as well:

- **Evidence as a record** with revision, assertion, input and result. Evidence is a short free text. Of 695 lessons in a real graph 150 had none at all, so more fields would only be more empty fields.
- **A mark for a temporary exception.** `lessons deprecate` ends an exception, and `--rationale` can say why it was made. A mark that nothing reads would change no answer.
- **50 to 150 tokens for each recall.** One rule takes about 90 tokens in a real graph, so one rule meets the target and five do not. The hook shows up to five, because an edit often has more than one rule that fits. On unrelated work it prints nothing. A team that wants less sets `recallMaxTokens`.

**Revisit when** a host sends the name of the function or of the failed test.

## 20. No automatic learning (25 December 2026)

The roadmap planned drafts of lessons from verified repairs for 0.6.0. The owner of the project decided against it. An agent or a person writes each lesson, after the hook has reminded them, and the review of the graph file is the approval. So there is no queue of candidates, no mark for unverified lessons and no text that a program wrote.

**Revisit when** a trial on real tasks shows that many lessons are never written.

## 21. One program for every system, written for people who have only one (26 December 2026)

Oncebit was built and tested on one Mac. The code had branches for Windows and Linux that nobody had read again. A review found faults that a user would meet on the first day, so these rules hold now:

- **One form for each path.** `C:\a`, `\\?\C:\a` and `/C:/a` name one file and are written the same way. Without this a lesson for `src/a.ts` would not match on Windows. The functions of the Rust library take each form too, because a `PathBuf` holds backslashes there.
- **A file that another program holds open** gets a second try for less than half a second on Windows. Elsewhere a refusal is final, so nobody waits.
- **The merge driver never loses a branch.** Its command calls Oncebit when the shell of Git finds it, and else `git merge-file`. Git has no fallback for a driver that does not start: it leaves our side without conflict marks, and the next `git add` drops the other branch. Setup also replaces the older command.
- **The project is found even when the host names a wrong folder.** The hook then looks in `CLAUDE_PROJECT_DIR` and in the working folder.
- **Windows and WSL on one project.** Both have the same computer name and different process numbers. So a lock from the other side counts only by its age. Only Linux writes the start time of a process into the lock, so the lock itself shows its side, and its format did not change.

The rules for Windows are plain functions with the system as an argument, so their tests run on every computer. [check-cfg.sh](../scripts/check-cfg.sh) compiles the program and all tests as on a system that is not Unix, and runs the tests of paths and commands with the rules of Windows. The rest of the code can still be wrong there. Only the [runs on real systems](../.github/workflows/ci.yml) can show that. The tests are in [systems.rs](../tests/systems.rs), [windows.rs](../tests/windows.rs), [hook_folder.rs](../tests/hook_folder.rs) and [merge_driver.rs](../tests/merge_driver.rs).

The first run on real systems (27 December 2026) found one fault of the program: two paths were joined with two slashes at the start, which is the name of a server on Windows, so the Rust library found no lesson there. The other failures were a script that cut a folder name at a space, and tests that expected the answers of Unix or of a fast computer.

**Revisit when** a run on Windows or Linux shows something else.

## 22. The hook does only the work that its answer needs (26 December 2026)

A project that is in use for months has a large graph and thousands of log rows, and the hook runs before every action. So the outcome log is read once per call, and a row is parsed only when a look at the raw line cannot rule it out. A line with a backslash always goes to the parser. The words of the rules are counted only for the words of the query. A glob is parsed only when its first folder and its end fit the path.

Answers, files and the limits for hostile input stay the same: more than 10,000 random calls gave no difference between the program before and after. An edit in a project with 817 lessons and a log of 1.6 MB fell from 42 to 11 ms, see [validation](../VALIDATION.md#how-long-an-agent-waits). A [test](../tests/work.rs) counts the parsed rows, globs and rules in place of the time, so it does not depend on the computer.

The release build still unwinds on a panic, because the hook and the MCP server catch it: a bug here must never stop the agent. The program does not compile with `panic = "abort"`.

**Revisit when** the reading of the graph itself, now the largest part of an edit, becomes too slow.

## 23. A release builds the programs, and Git holds none (26 December 2026)

The repository held a built program for one kind of Mac and a list of checksums. Nobody could check how it was made, and it was old after each change. Now a tag starts a build for six targets, and the result goes into the release with checksums and a proof of its origin. The [guide for releases](releasing.md) has the steps.

- **A release is built like the change that was tested.** `ci.yml` and `release.yml` call the same `build.yml`. The version of the compiler stands there and is raised by hand.
- **Homebrew gets bottles** made from the ready archives. With an archive alone, Homebrew asks for current Command Line Tools even when nothing is compiled, and refuses to install on many Macs. One bottle serves macOS 11 and newer.
- **The Linux programs need no other library** (musl), so they run on Alpine and on old systems too.
- **The install scripts change no settings.** They write one file and print the command that adds its folder to the PATH. Only `-AddToPath` on Windows changes the PATH of the user.

**Revisit when** Oncebit has enough users for Homebrew's own collection.

## 24. Oncebit is free software under the MIT License (26 December 2026)

The owner of the project chose MIT, the license of the first program. [LICENSE](../LICENSE) names "Oncebit Contributors". It also keeps the copyright line of the first program, because the lessons feature is a port and MIT asks for that line in every copy. [NOTICE](../NOTICE) holds the license of the Unicode data in the program too, because that license wants its text next to every copy. Every archive of a release holds both files.

## 25. Only the newest release gets security fixes (26 December 2026)

The owner of the project chose this rule, and [SECURITY.md](../SECURITY.md) says it to users. A fix goes into the next release together with an advisory, and older versions get none. One person can keep this promise, and an update needs no change in a project.

**Revisit when** a new version asks users to change something in their projects.

## 26. The website is built by our own small program (26 December 2026)

A static site needs Markdown, a frame and a list of pages. `website/build.mjs` does that with Node.js alone, so there is no package to update and no supply chain to trust, as in the program itself. The pages load nothing from another host, set no cookies and have no analytics.

- **The manual, the command reference and the changelog are not copied.** The site renders `docs/lessons.md`, `docs/commands.md` and `CHANGELOG.md`.
- **The 3D scene is our own WebGL code.** A 3D library alone is many times larger than the whole page. One small scene with a fixed set of shapes needs about 12 kB, and there is nothing to download or to update.
- **A phone draws nothing by itself.** The scene and the moving parts of the page start paused on a device with a touch screen as its main pointer, and when the system asks for less motion. A button starts them. A still picture costs no battery.
- **The address is an option.** GitHub Pages and an own domain use the same files.
- **The tests know the rules for search engines**: one title, one description and one canonical address per page, no dead link, a true sitemap.

**Revisit when** the site needs a search field, a second language or manuals for several versions.

## 27. Oncebit is its own product (27 December 2026)

The owner of the project decided this: Oncebit is a library and program of its own, and other programs can use it. So the word `lessons` in `oncebit lessons query` said nothing. The lessons are the whole product.

- **Each command stands right behind `oncebit`,** and each option has a short form: `oncebit query -f src/app.ts`.
- **One word means one thing.** `query` and `add` share `--file`, `--cmd`, `--keyword` and `--always`. The MCP tools use the same words, and each field is listed once.
- **A new topic needs one option.** `--topic-summary` makes it. In real sessions agents failed on the pair `--new-topic --topic-summary` again and again.
- **The commands of the exact index are behind `oncebit index`.** They are for programs, and `validate` had two meanings.
- **Every old form still works,** without a message. It stands in rule files, hooks and Git settings of existing projects. The help shows only the form of today. The [command reference](commands.md#older-forms) lists the old ones.
- **One table holds all commands and options** ([commands.rs](../src/cli/commands.rs)). The parser, the checks, the help and the command reference are made from it, so they cannot disagree.

**Oncebit is the specification of the lessons feature now,** not the first program. A change starts here, with a test or a [recorded answer](../tests/golden).

This replaces decision 7. The tests are in [args.rs](../tests/args.rs), [cli.rs](../tests/cli.rs) and [commands_doc.rs](../tests/commands_doc.rs).

## 28. A folder of its own (27 December 2026)

Everything of Oncebit in a project is in `.oncebit/`: the rules, the settings, the ignore lines and the line for the merge driver. The `.gitignore` and the `.gitattributes` of the project stay as they were, so a person sees at once what belongs to Oncebit and can remove it. [place.rs](../src/lessons/graph/place.rs) is the one file that names the folder. The tests are in [place.rs](../tests/place.rs).

## 29. `init` connects the agents (27 December 2026)

Before, a person had to copy three things by hand for each agent. Now `init` finds the agents that the project uses, or takes `--agent <name>`, and writes the hook, the skill and a short marked block into the instructions.

- **The text of the user stays.** Oncebit changes only its own block and its own hook entries. A settings file with comments, a file that is not UTF-8, or one whose `hooks` hold a key twice, is left alone, and the output says what to add by hand. A full disk leaves the old text: the new one takes its place in one step.
- **Entries of the user count.** Two hook entries for different tools are two halves, so both stay. One of ours goes only when another one runs for the same calls and its line does nothing else. The full path of the program stays, too.
- **The block goes where the agent reads it.** Imports with `@` count from the folder of their file, and not in a code block. The names in the settings of Gemini CLI count.
- **A second run changes nothing.**
- **It never writes the settings of a person,** only those of the project. In the home folder it refuses.

The tests are in [init_agents.rs](../tests/init_agents.rs) and [init_hooks.rs](../tests/init_hooks.rs). The entries were compared with the manuals of the five agents on 27 December 2026.

**Revisit when** an agent changes the place or the form of its hooks.

## 30. npm brings the program, and downloads nothing by itself (27 December 2026)

Many people who use coding agents have Node.js and no package manager for programs. So there is an npm package `oncebit` for npm, yarn and pnpm.

- **One small package, and one with the program for each system.** The small one, `oncebit`, names the others (`@oncebit/darwin-arm64` and five more) as optional dependencies, and the package manager installs only the one that fits. There is no install script: pnpm blocks them, and many teams switch them off.
- **A call goes through Node.js.** The command is a short script that starts the program. On an Apple laptop this took 36 ms in place of 3 ms. Hooks run before every action, so the texts name Homebrew, Scoop and the install scripts first.
- **On Windows npm makes `oncebit.cmd` and no `.exe`.** Claude Code starts only an `.exe` without a shell, and so do some MCP clients. `init` then writes the hook for a shell. The texts send Windows users to Scoop or `install.ps1`.
- **No token is stored.** The release workflow publishes with a short login that npm gives to this workflow only, and npm shows a signed proof of origin. This works from the second version on, because npm wants a package that exists.
- **Install it for the whole computer.** Hooks and Git start `oncebit` by its plain name. A package that is only in one project is not on the PATH, and `init` says so.
- **Homebrew does not run on Windows.** Its [documentation](https://docs.brew.sh/Homebrew-on-Linux) names macOS, Linux and WSL 2. On Windows npm, Scoop and `install.ps1` are the native ways.

The [test](../tests/release/npm.test.mjs) installs the packages with npm, pnpm, Yarn 1 and Yarn 4 from a registry on the same computer. It first asks each tool which registry it would use, so that no test can reach the public one.

**Revisit when** npm can put a program on the PATH without a script around it.

## 31. Oncebit stands alone (27 December 2026)

The owner of the project decided this: Oncebit must work without any other program, and nothing in it may know another one. Another program can use Oncebit as a library, and then that program knows Oncebit, never the other way round.

- **One place for the rules,** `.oncebit/`. Oncebit no longer looks into the folder of the first program, reads its settings or takes its variables.
- **No import.** The first program once kept rules in a YAML file. Oncebit could read it. That reader and our own YAML code were 15 % of the source, for a file that new projects never have.
- **The recorded answers belong to this repository.** The last comparison before the cut had no difference: 26 of 26 golden files and 219 of 219 side-by-side scenarios. Since then a change of an answer is written by hand, together with its reason. The [scenarios](../tests/parity) compare two builds of Oncebit.
- **How to move the rules.** The form of the file is the same, so it can be moved by hand: put `lessons.json` into `.oncebit/` and run `oncebit init`.

The cost: a project that used both programs at the same time has to choose one, or wait until the first program starts Oncebit itself.

**Do not revisit** for one host. What a host program needs becomes an option that every host can use.

## 32. What a host program can set (27 December 2026)

A program that brings Oncebit to its own users keeps the rules in its own folder, has its own command and knows the project already. Three options cover this, and they are the same for every host: `--root`, `--folder` and `--as`. [Use Oncebit in your own program](library.md) shows them.

- **Options and no variables.** A hook entry is one line that works in every shell, and nobody has to search the environment for a reason. The host adds them to each call, so nothing is remembered between two runs.
- **`--root` means “start there”.** It is not “use exactly this folder”: the search upwards is the same as for a person in that folder. Only the hook is different. It takes its project from the event of the agent, and with `--root` from the option alone.
- **The rules of a folder are never found by accident.** A project cannot name such a folder itself. A cloned repository would otherwise choose what an agent reads.
- **Texts are built with the command of the host.** They are not changed after they are made, because a rule of a user may name Oncebit too.
- **A folder alone changes the command in the texts** to `oncebit --folder=…`, so that the advice works for whoever reads it.
- **`init` connects no agent for a host.** Its hook entries, the manual and the instructions start `oncebit` by its plain name. A host has its own way to write these files.
- **Letters are missing.** All other options have a short form. These three are written by programs, and `-r` is taken.

The Node.js library got what a host needs around it: any command with input and exit code, errors with stable codes, types that a [test](../tests/answers.test.mjs) compares with real answers, and the tools of the MCP server as data.

**Revisit when** a host wants `init` to connect agents under its own command.

## 33. What the first host needed too (28 December 2026)

A first program used the three settings of [decision 32](#32-what-a-host-program-can-set-27-december-2026) and found gaps. Each answer is again something that every host can use.

- **The first word of `--as` is the name of the program.** A person can upgrade only the host, so “Upgrade oncebit” was wrong advice. All texts with the name take it from [host.rs](../src/host.rs). What belongs to Oncebit keeps its name: the version in `help`, the folder `.oncebit`, the merge driver in the settings of Git, the variables and the name of the MCP server.
- **`--marker` names the file of a project, and rules come first.** In a repository with several packages the first rule went to the top. Now it goes beside the file of the host. A project with rules is found as before, so whoever forgets the option finds the same rules. For the same reason no text needs to name it.
- **`hook --notice` has no store of its own.** The text goes the way of the notice about unreadable rules, and the list of the session remembers it by a hash of the text. A folder without rules stays silent: a hook that is installed for the whole computer must not speak in every folder.
- **`init` says nothing about agents to a host,** because it refuses to connect one there.
- **The package loads its data with a plain `require`.** Bundlers follow only that, and a host that was packed into one file stopped at its start.

The tests are in [host_texts.rs](../tests/host_texts.rs), [marker.rs](../tests/marker.rs), [hook_notice.rs](../tests/hook_notice.rs) and [bundle.test.mjs](../tests/release/bundle.test.mjs).

**Revisit when** a host wants a marked package to start with rules of its own although the top of the repository has some.
