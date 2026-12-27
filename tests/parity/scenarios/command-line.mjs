// Flags, help texts, errors and colours.
import { GRAPH, cli, graph, has, lessons } from '../steps.mjs';

const seed = { [GRAPH]: graph({ one: ['First rule.', 'alpha', { files: ['src/a.ts'], keywords: ['first'] }] }) };
const names = ['query', 'add', 'topics', 'show', 'deprecate', 'merge', 'untrigger', 'strip-markers', 'journal', 'validate', 'resolve', 'stats', 'prune', 'import-md'];

/** A command on a terminal that stays open for a while. A program that waits for input ends after it. */
const typed = (args, env = {}) => {
  const run = process.platform === 'darwin' ? `script -q /dev/null $PROGRAM ${args}` : `script -qec "$PROGRAM ${args}" /dev/null`;
  return { sh: `{ sleep 3; echo closed >&2; } | { ${run}; echo ended >&2; }`, env, expect: has('ended\nclosed\n') };
};

/** The overview of each program names its other commands as well (a decision). This view keeps the ones for rules. */
const overview = (step) => ({ ...step, view: (text) => text.replace(/^[^]*?(?=\S*Every day)/, '').replace(/\n\n(?:\S*Advanced|\S*Options for)[^]*/, '') });

export default [
  {
    name: 'help',
    files: seed,
    steps: [
      ...[lessons(), lessons('help'), lessons('--help'), lessons('help', '--json')].map(overview), lessons('help', 'nope'), lessons('nope'), lessons('nope', '--json'),
      overview(lessons('', '--json')), ...names.map((n) => lessons('help', n)), ...names.map((n) => lessons(n, '--help')),
    ],
  },
  {
    name: 'flags in odd places',
    files: seed,
    steps: [
      cli('--json', 'lessons', 'topics'), cli('--verbose', 'lessons', 'topics'), cli('lessons', '--json', 'topics'), cli('lessons', 'topics', '--json=true'), cli('lessons', 'topics', '--json', 'extra'),
      lessons('topics', '--nope'), lessons('topics', '--nope', '--json'), lessons('topics', 'extra', 'words'), lessons('show', 'alpha', '--', '--json'), lessons('show', '--', 'alpha'), lessons('validate', '-x'),
      lessons('add', 'unquoted', 'words', 'here', '--topic', 'alpha'), lessons('add', 'Rule.', '--topic', 'alpha', '--topic', 'beta'), lessons('add', 'Rule.', '--trigger-flie', 'x', '--topic', 'alpha'),
      lessons('add', 'Rule.', '--topic', '--keyword', 'x'), lessons('add', 'Rule.', '--topic', 'alpha', '--keyword='), lessons('prune', '--apply', 'yes'), lessons('prune', '--apply=false'), lessons('stats', '--json', '--json'),
      lessons('strip-markers', '--dry-run', '--dry-run'), lessons('import-md', '--migrated-at', 'yesterday'), lessons('deprecate', 'one', '--superseded-by'), lessons('query', '--always', 'x'),
    ],
  },
  {
    name: 'lines that say two things',
    files: seed,
    steps: [
      ...['no', '0', 'off', 'False', '', 'true'].map((value) => lessons('prune', `--apply=${value}`)), lessons('import', '--force=no', '--json'), lessons('query', '--always=yes', '--ids'),
      lessons('topics', '--json=no'), lessons('topics', '--help=no'), lessons('topics', '--verbose=no'),
      lessons('query', '--file', '-n5'), lessons('query', '--cmd', '-fsrc/a.ts'), lessons('query', '-c', '-Ai'), lessons('query', '-c', '-rf', '--ids'), lessons('query', '-Dif', 'src/a.ts'), lessons('query', '-Difsrc/a.ts'),
      lessons('add', 'Always sign.', '-t', 'alpha', '-w', '-Af', 'src/a.ts'), lessons('add', 'Always sign.', '-t', 'alpha', '-w', '-force is slow', '-Afsrc/my file.ts', '--json'),
      lessons('add', 'First rule.', '--rule', 'Second rule.', '-t', 'alpha', '-f', 'src/a.ts'), lessons('add', 'First rule.', '--rule', 'First rule.', '-t', 'alpha', '-f', 'src/a.ts', '--json'),
    ],
  },
  {
    name: 'a current folder that is gone',
    files: seed,
    steps: [['lessons topics', 'lessons topics --json', 'lessons topics --help', 'lessons hook', 'lessons add x', 'init --lessons', 'mcp', 'mcp --json']
      .map((args) => ({ sh: `mkdir gone && cd gone && rmdir ../gone && $PROGRAM ${args} < /dev/null`, expect: has(args.includes('help') ? 'Options for every command' : 'uv_cwd') }))].flat(),
  },
  {
    name: 'a project folder with a backslash in its name',
    files: { 'a\\b/src/x\\y.ts': '', 'a\\b/src/z.ts': '', 'a\\b/src/old.ts': '' },
    steps: ["add 'Rule one.' --topic t --new-topic --topic-summary T --file src/z.ts --file 'src/x*.ts'", "add 'Rule two.' --topic t --file 'src/x\\y.ts' --json",
      'query --file src/z.ts --ids', "query --file 'src/x\\y.ts' --ids", 'query --file "$PWD/src/z.ts" --ids', 'topics', 'validate --json', 'prune --json']
      .map((args) => ({ sh: `cd 'a\\b' && $PROGRAM lessons ${args}` })),
  },
  {
    name: 'colours',
    files: seed,
    steps: [
      lessons('show', 'alpha', { env: { FORCE_COLOR: '1' } }), lessons('show', 'nope', { env: { FORCE_COLOR: '1' } }), lessons('query', '--keyword', 'first', { env: { FORCE_COLOR: '1' } }),
      lessons('validate', { env: { FORCE_COLOR: '3', NO_COLOR: '1' } }), lessons('validate', { env: { NO_COLOR: '1' } }), lessons('validate', { env: { FORCE_COLOR: '0' } }), overview(lessons('help', { env: { FORCE_COLOR: '1' } })),
    ],
  },
  {
    name: 'on a terminal',
    files: seed,
    steps: [typed('lessons hook'), typed('lessons nope'), typed('lessons nope --json'), typed('lessons show alpha'),
      typed('lessons nope', { NO_COLOR: '' }), typed('lessons nope', { NO_COLOR: '1' }), typed('lessons nope', { FORCE_COLOR: '0' })],
  },
];
