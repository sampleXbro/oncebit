// Flags, help texts, errors and colours.
import { GRAPH, cli, graph, has, lessons } from '../steps.mjs';

const seed = { [GRAPH]: graph({ one: ['First rule.', 'alpha', { files: ['src/a.ts'], keywords: ['first'] }] }) };
const names = ['query', 'add', 'topics', 'show', 'deprecate', 'merge', 'untrigger', 'strip-markers', 'journal', 'validate', 'resolve', 'stats', 'prune', 'import-md'];

/** A command on a terminal that stays open for a while. A program that waits for input ends after it. */
const typed = (args, env = {}) => {
  const run = process.platform === 'darwin' ? `script -q /dev/null $PROGRAM ${args}` : `script -qec "$PROGRAM ${args}" /dev/null`;
  return { sh: `{ sleep 3; echo closed >&2; } | { ${run}; echo ended >&2; }`, env, expect: has('ended\nclosed\n') };
};

export default [
  {
    name: 'help',
    files: seed,
    steps: [
      lessons(), lessons('help'), lessons('--help'), lessons('help', '--json'), lessons('help', 'nope'), lessons('nope'), lessons('nope', '--json'), lessons('nope', '--help'),
      lessons('hook', '--help'), lessons('merge-driver', '--help'), lessons('', '--json'), ...names.map((n) => lessons('help', n)), ...names.map((n) => lessons(n, '--help')),
    ],
  },
  {
    name: 'flags in odd places',
    files: seed,
    steps: [
      cli('--json', 'lessons', 'topics'), cli('--verbose', 'lessons', 'topics'), cli('lessons', '--json', 'topics'), cli('lessons', 'topics', '--json=true'), cli('lessons', 'topics', '--json', 'extra'),
      lessons('topics', '--nope'), lessons('topics', '--nope', '--json'), lessons('topics', 'extra', 'words'), lessons('show', 'alpha', '--', '--json'), lessons('show', '--', 'alpha'), lessons('validate', '-x'),
      lessons('add', 'unquoted', 'words', 'here', '--topic', 'alpha'), lessons('add', 'Rule.', '--topic', 'alpha', '--topic', 'beta'), lessons('add', 'Rule.', '--trigger-flie', 'x', '--topic', 'alpha'),
      lessons('add', 'Rule.', '--topic', '--trigger-kw', 'x'), lessons('add', 'Rule.', '--topic', 'alpha', '--trigger-kw='), lessons('prune', '--apply', 'yes'), lessons('prune', '--apply=false'), lessons('stats', '--json', '--json'),
      lessons('strip-markers', '--dry-run', '--dry-run'), lessons('import-md', '--migrated-at', 'yesterday'), lessons('deprecate', 'one', '--superseded-by'), lessons('query', '--always', 'x'),
    ],
  },
  {
    name: 'a current folder that is gone',
    files: seed,
    steps: [['lessons topics', 'lessons topics --json', 'lessons topics --help', 'lessons hook', 'lessons nope', 'lessons add x', 'init --lessons', 'mcp', 'mcp --json']
      .map((args) => ({ sh: `mkdir gone && cd gone && rmdir ../gone && $PROGRAM ${args} < /dev/null`, expect: has(args.includes('help') ? 'Global flags' : 'uv_cwd') }))].flat(),
  },
  {
    name: 'a project folder with a backslash in its name',
    files: { 'a\\b/src/x\\y.ts': '', 'a\\b/src/z.ts': '', 'a\\b/src/old.ts': '' },
    steps: ["add 'Rule one.' --topic t --new-topic --topic-summary T --trigger-file src/z.ts --trigger-file 'src/x*.ts'", "add 'Rule two.' --topic t --trigger-file 'src/x\\y.ts' --json",
      'query --file src/z.ts --ids', "query --file 'src/x\\y.ts' --ids", 'query --file "$PWD/src/z.ts" --ids', 'topics', 'validate --json', 'prune --json']
      .map((args) => ({ sh: `cd 'a\\b' && $PROGRAM lessons ${args}` })),
  },
  {
    name: 'colours',
    files: seed,
    steps: [
      lessons('show', 'alpha', { env: { FORCE_COLOR: '1' } }), lessons('show', 'nope', { env: { FORCE_COLOR: '1' } }), lessons('query', '--keyword', 'first', { env: { FORCE_COLOR: '1' } }),
      lessons('validate', { env: { FORCE_COLOR: '3', NO_COLOR: '1' } }), lessons('validate', { env: { NO_COLOR: '1' } }), lessons('validate', { env: { FORCE_COLOR: '0' } }), lessons('help', { env: { FORCE_COLOR: '1' } }),
    ],
  },
  {
    name: 'on a terminal',
    files: seed,
    steps: [typed('lessons hook'), typed('lessons nope'), typed('lessons nope --json'), typed('lessons show alpha'),
      typed('lessons nope', { NO_COLOR: '' }), typed('lessons nope', { NO_COLOR: '1' }), typed('lessons nope', { FORCE_COLOR: '0' })],
  },
];
