// Other names for the same command line. Both programs must know the older ones, the ones of today and the short ones.

const FILE = ['--file', '-f'];
const CMD = ['--cmd', '-c'];
const KEYWORD = ['--keyword', '-k'];
const OPTIONS = {
  query: [
    FILE, [...CMD, '--command'], KEYWORD, ['--always', '-A'], ['--limit', '-n', '--top'], ['--max-tokens', '-m'], ['--all', '-a'],
    ['--session', '-s'], ['--no-dedup', '-D'], ['--ids', '-i'], ['--format', '-F'],
  ],
  add: [
    [...FILE, '--trigger-file'], [...CMD, '--trigger-cmd'], [...KEYWORD, '--trigger-kw'], ['--topic', '-t'], ['--topic-summary', '-S'],
    ['--evidence', '-e'], ['--why', '-w', '--rationale'],
  ],
  deprecate: [['--superseded-by', '-b']],
  prune: [['--apply', '-a'], ['--cap', '-c']],
  'strip-markers': [['--dry-run', '-n']],
};
const COMMANDS = [['list', 'journal'], ['import', 'import-md']];

/** The same step, each name picked by `pick` from all that mean the same. */
export function spelled(step, pick) {
  if (step.run?.[0] !== 'lessons') return step;
  const [, command, ...rest] = step.run;
  const other = (names, name) => pick(names.find((all) => all.includes(name)) ?? [name]);
  const known = [...(OPTIONS[command] ?? []), ['--json', '-j']];
  let args = rest.map((arg) => other(known, arg));
  if (command === 'add') {
    if (pick([true, false])) args = args.filter((arg) => arg !== '--new-topic');
    const scope = args.indexOf('--scope');
    if (scope >= 0 && pick([true, false])) args.splice(scope, 2, pick(['--always', '-A']));
  }
  return { ...step, run: ['lessons', other(COMMANDS, command), ...args] };
}
