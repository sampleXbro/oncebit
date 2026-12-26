// How a failure and a command are named: only the same error and the same action count as a repeat.
import { GRAPH, bash, failed, gives, graph, lacks, says, silent } from '../steps.mjs';

const LOG = { sh: 'cat .agentsmesh/lessons/outcome-log.jsonl' };
const seed = {
  [GRAPH]: graph({
    lint: ['Run the linter with --fix first.', 'shell', { commands: ['eslint'] }],
    commit: ['Write a scope.', 'shell', { commands: ['git\\b.*\\bcommit'] }],
  }),
};
const WARNING = 'RECURRENT FAILURE: this action has failed 2×';
const lint = (...lines) => failed({ command: 'npx eslint .' }, ['Exit code 1', ...lines].join('\n'));
const inFile = (file, error) => ['', file, `  3:7   error    ${error}`, '', '✖ 1 problem (1 error, 0 warnings)'];
let calls = 0;
const fresh = () => ({ session_id: `c${(calls += 1)}` });

export default [
  {
    name: 'two errors of one tool are no repeat, the same error in another file is one',
    files: seed,
    steps: [
      says(lint(...inFile('/r/a.js', "'x' is not defined  no-undef")), 'A tool call just failed.'),
      silent(lint(...inFile('/r/a.js', 'Unexpected debugger  no-debugger'))),
      lacks(gives(bash('npx eslint .', fresh()), ['lint']), 'RECURRENT'),
      silent(lint(...inFile('/r/b.js', "'y' is not defined  no-undef"))),
      gives(bash('npx eslint .', fresh()), ['lint'], WARNING),
      says(LOG, '"errorClass":"…:… error … is not defined no-undef"', '"errorClass":"…:… error unexpected debugger no-debugger"'),
    ],
  },
  {
    name: 'the output of a command is searched, the text of another tool is not',
    files: seed,
    steps: [
      says(failed({ command: 'cargo build' }, '   Compiling app v0.1.0 (/r)\nerror[E0425]: cannot find value `x`', fresh()), 'just failed'),
      says(failed({ file_path: 'src/a.ts' }, 'Found 3 matches.\nerror: from the file', fresh()), 'just failed'),
      says(failed({ command: 'curl -f x' }, 'Exit code 22\n % Total\ncurl: (22) The requested URL returned error: 404', fresh()), 'just failed'),
      says(failed({ command: 'curl -f x' }, 'Exit code 22\n % Total\ncurl: (22) The requested URL returned error: 503', fresh()), 'just failed'),
      says(failed({ command: 'npm test' }, `Exit code 1\n> x@1 test\n\nstart\nfatal: bad key ghp_${'x'.repeat(36)} DB_PASSWORD=hunter`, fresh()), 'just failed'),
      lacks(
        says(LOG, '"error[e…]: cannot find value …"', '"found … matches."', 'returned error: 404"', 'returned error: 503"', '"fatal: bad key … db_password=…"'),
        'compiling', 'from the file', 'xxxx', 'hunter'),
    ],
  },
  {
    name: 'a value with spaces and a comment do not hide the command',
    files: seed,
    steps: [
      ...['git -c user.name="Release Bot CI" commit -m x', 'git -C "/My Big Project" commit -m x', 'git -C /My\\ Project commit', "# Don't push\ngit -C a commit"].map((command) =>
        says(failed({ command }, 'Exit code 1\nBoom now', fresh()), "--trigger-cmd '\\\\bgit\\\\b.*\\\\bcommit\\\\b'")),
      gives(bash('git -C "a b" commit', fresh()), ['commit'], 'RECURRENT FAILURE: this action has failed 4×'),
      lacks(says(LOG, '"contextKey":"cmd:git commit"'), 'git Bot', 'git Big', '"cmd:"', '"cmd:git"'),
    ],
  },
];
