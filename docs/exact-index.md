# The exact index

A rule of the exact index belongs to exact files, named functions or failing checks. It is for programs that know which function changed or which test failed. For the daily work with an agent you do not need it: `oncebit add` and `oncebit query` are in the [manual](lessons.md).

Use it with a small store of its own, or let it add reviewed links to the rules of your project.

Run this in a checkout of this repository, in the unpacked archive of a release, or in `$(brew --prefix oncebit)/share/oncebit`:

```sh
oncebit index query --db examples/checkout.oncebit --file src/checkout.ts --symbol total
```

The first JSON result is `checkout-tax` because it applies to the function. The file-wide currency rule follows it. Replace `total` with `pay` to see only the currency rule.

## Save a rule

The example uses a fictional checkout project.

```sh
oncebit index add --db demo.oncebit \
  --id checkout-tax --file src/checkout.ts --symbol total \
  --check checkout.sum-before-rounding \
  --rule "Round the total after summing line items." \
  --evidence "checkout.test.ts, fractional line items"

oncebit index validate --db demo.oncebit
oncebit index query --db demo.oncebit --check checkout.sum-before-rounding
```

Without `--db` the program uses the nearest `lessons.oncebit` at or above your folder, or makes one at the top of the checkout. Use a new ID for a new rule. `index add` fails on duplicate IDs, missing evidence, malformed stores or empty scope. Several writers at once wait for each other, and a program that crashed leaves nothing to repair: the store is replaced in one step, and the lock of an ended process is taken over. Commit reviewed standalone stores to Git if you want to share them. Add `*.oncebit.lock` and `*.oncebit.tmp` to `.gitignore`.

A file plus a symbol is a scoped target. To include a separate file-only fallback, pass another `--file` without `--symbol`. A named check is a separate matching signal. Use unique, repository-qualified check IDs. Check names and evidence are opaque data. Oncebit neither executes the tests nor verifies that a repair caused them to pass.

### How a rule is chosen

1. Build one query for the entire edit. Repeat `--file PATH [--symbol NAME]` and `--check ID` as needed.
2. Prefer an exact failed check, then a symbol in its defining file, then an exact file. For equal match types, the least shared target wins. ID breaks remaining ties.
3. Return a lesson once, with its strongest reason, before applying the limit. `index query` defaults to three rows and accepts limits from 1 to 100. A successful no-match prints `[]`. An error is reported on stderr with exit code 2.

Matching is case-sensitive. Supply repository-relative paths. Backslashes are normalized and traversal is rejected. No filename inference, AST parsing or automatic relocation is performed. The caller must supply symbol names. The in-memory index holds a posting list for each target, so repeated queries need only visit matching lists. Standalone files use the tab-separated `oncebit-v1` format illustrated by [checkout.oncebit](../examples/checkout.oncebit). Stores and input files are limited to 32 MiB each.

## Links for the rules of a project

The rules that you save with `oncebit add` can get links to functions and checks, too. The index reads them from the file with the rules (`.oncebit/lessons.json`, or `.agentsmesh/lessons/lessons.json` in a project of AgentsMesh) and never writes it.

**Scope matters.** The exact index holds the literal paths of active rules and the reviewed links. Globs, command patterns, keywords, rules for every task, ranking, sessions and token limits belong to `oncebit query` and the hook. A miss in the exact index says nothing about them. They in turn do not read the links ([decision 8](decisions.md#8-the-exact-index-stays-separate-24-december-2026)).

### 1. Add reviewed links

Create or extend `.oncebit/links.json` in the target project. The following example is specific to the [AgentsMesh snapshot](https://github.com/sampleXbro/agentsmesh/tree/a79e3c032f52a99a4997a9d332109f44edef707d). Other projects should use their own active lesson IDs and real symbols.

```json
[
  {
    "id": "link-rebaser-rule-27",
    "file": "src/core/reference/link-token-context.ts",
    "symbol": "shouldRewritePathToken",
    "check": "reference.quoted-paths"
  }
]
```

The check ID is a proposed label. The host must associate it with the relevant test result. The [full example](../examples/agentsmesh-links.json) also attaches the rule to the classifier tests. A link to an unknown or retired rule, or to one for every task, is left out, and sync reports it together with links to files that are gone. Correct such links when you see the report. A malformed link stops the sync. `oncebit validate` checks the links too, without Node.js: it names links to retired lessons, missing files and functions that are gone.

Commit the links if approved. The folder `.oncebit/cache/` is disposable: it only saves the time to read the graph. `oncebit init` keeps it out of Git. In a project of AgentsMesh add it to `.gitignore`.

### 2. Query

```sh
oncebit index query --project --file src/core/reference/link-token-context.ts --symbol shouldRewritePathToken
```

This works at once. In a large project a snapshot saves some time. Set `ONCEBIT_HOME` to the folder with the Node.js files: your checkout, the unpacked archive of a release, `$(brew --prefix oncebit)/share/oncebit` or `$(npm root --global)/oncebit`. Run from the top folder of the project:

```sh
node "$ONCEBIT_HOME/adapters/agentsmesh/sync.mjs" .
oncebit index validate --project
```

`sync` writes only to `.oncebit/cache/agentsmesh.idx`. It reports the counts of active, indexed, explicitly linked and deferred lessons. A lesson with both literal and wildcard triggers can be indexed for only its literal portion. Sync validates the complete v2 input, including topics and records outside the index, before publishing a new snapshot. The bundled offline validator targets the 0.44 graph schema. The integration example also passes the installed host’s `parseGraph` to `sync(root, parseGraph)`. A rejected graph leaves the previous snapshot intact.

Recall uses the snapshot only while it fits both sources and is undamaged. Else it reads the graph and the links directly, with the same result. `index validate --project` tells you when a new sync is due. The checks find changes and accidental damage. They do not authenticate the content, so never take a cache from a stranger.

### 3. Add the links to your own results

This is for a Node.js program that builds the final answer for the agent, such as AgentsMesh. [Run the example](../examples/agentsmesh.mjs) (the npm package does not have it) in a checkout with the example links and the installed AgentsMesh package. You can provide the path to its built `dist/lessons.js` as a second argument.

```sh
node "$ONCEBIT_HOME/examples/agentsmesh.mjs" "$(command -v oncebit)"
```

The example shows the top IDs before and after enrichment using the actual AgentsMesh query and ranking functions. It writes no session or delivery state. In a program of your own, use the package `oncebit`, or [the same functions](../adapters/agentsmesh/index.mjs) from a checkout with their [types](../adapters/agentsmesh/index.d.mts). There `binary` is required.

```js
import { augment } from 'oncebit';

const { lessons, warning } = await augment(normalCandidates, validatedGraph, {
  root: repositoryRoot,
  files: [{ file: changedPath, symbol: changedFunction }],
  failedChecks: failedCheckIds,
  seen: alreadyShownIds,
  limit: 5,
})
```

Call before committing session state. Supply compact, already filtered `{ id, rule }` candidates. Failed checks rank first, then file-qualified symbols, then explicit file links from `.oncebit/links.json`. Literal paths copied from the graph keep their normal host ranking. A link with a symbol applies only to that symbol. Add a separate file-only link for file-wide advice.

Without `limit` all ordinary rows stay, and up to three promoted rows come before them. The adapter asks `oncebit index candidates --project` for ranked IDs only. This command accepts the same file, symbol and check targets as `index query`, without a display limit. The Rust equivalent is `Index::linked_candidates`. The host filters unavailable, retired, always-on and seen IDs before taking the requested number of rows. It fills free slots from ordinary candidates, preserving order and removing duplicates. Promoted text comes from the current host graph. The supplied `seen` set is read-only.

If the lookup fails, the adapter returns the ordinary candidates with a `warning` that names the cause. A broken link or a damaged snapshot gives a `warning` too, next to a good answer. It comes with each call, so show it once. Apply the host's final size budget, escaping and trust rules, then record only emitted IDs.
