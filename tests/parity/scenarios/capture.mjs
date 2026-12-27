// Adding lessons: ids, merging, warnings, refusals and what is written.
import { CONFIG, GRAPH, both, git, graph, learn, lessons, withoutNewName } from '../steps.mjs';

const seed = { [GRAPH]: graph({ base: ['Keep the build green.', 'build', { files: ['src/build/*.ts'] }] }), 'src/a.ts': '', 'src/build/x.ts': '' };
const add = (rule, ...args) => lessons('add', rule, '--topic', 'build', ...args);

export default [
  {
    name: 'first lesson in an empty folder',
    steps: [
      learn('Always run the linter first.', 'lint', '--file', 'src/**/*.ts', '--cmd', '\\bnpm run lint\\b', '--keyword', 'linter'),
      ...both('topics'), ...both('show', 'lint'), ...both('show', 'lint-always-run-the-linter-first'), ...both('validate'),
      learn('Always run the linter first.', 'lint', '--file', 'src/**/*.ts'),
      learn('always  RUN the linter first', 'lint', '--keyword', 'eslint', '--evidence', 'commit:1', '--why', 'It is fast.'),
      lessons('add', 'Always run the linter first.', '--topic', 'lint', '--json'),
    ],
  },
  {
    name: 'topics: unknown, invalid, missing summary, new',
    files: seed,
    steps: [
      lessons('add', 'A rule.', '--topic', 'nope', '--keyword', 'alpha'),
      lessons('add', 'A rule.', '--topic', 'nope', '--keyword', 'alpha', '--json'),
      lessons('add', 'A rule.', '--topic', 'nope', '--new-topic', '--keyword', 'alpha'),
      lessons('add', 'A rule.', '--topic', 'Bad Topic!', '--new-topic', '--topic-summary', 's', '--keyword', 'alpha'),
      lessons('add', 'A rule.', '--topic', '-x', '--new-topic', '--topic-summary', 's', '--keyword', 'alpha', '--json'),
      lessons('add', 'A rule.', '--keyword', 'alpha'), lessons('add', 'A rule.', '--new-topic', '--topic-summary', 's', '--keyword', 'alpha'),
      lessons('add', '--topic', 'build', '--keyword', 'alpha'),
      lessons('add', '   ', '--topic', 'build', '--keyword', 'alpha', '--json'),
      lessons('add', 'x'.repeat(2001), '--topic', 'build', '--keyword', 'alpha'),
      lessons('add', 'x'.repeat(2000), '--topic', 'build', '--keyword', 'alpha'),
      lessons('add', '--rule=--no-verify is forbidden', '--topic', 'build', '--cmd', '--no-verify'),
      lessons('add', '--no-verify is forbidden', '--topic', 'build', '--cmd', '--no-verify'),
      lessons('topics'),
    ],
  },
  {
    // The rule for agents names the flag for `query`, so they add it to the other commands too.
    name: 'a session changes nothing outside query',
    files: seed,
    steps: [
      add('With a session.', '--file', 'src/a.ts', '--session', 'auto'), lessons('--session', 'auto', 'topics'), lessons('topics', '--session'), lessons('show', 'build', '--session', 'x', '--json'),
      ...['validate', 'journal', 'stats', 'resolve', 'prune'].map((name) => lessons(name, '--session', 'auto')), lessons('strip-markers', '--session', 'a', '--session', 'b'),
      lessons('deprecate', 'base', '--session=auto'), lessons('add', 'A rule.', '--topic', 'build', '--keyword', 'alpha', '--sesion', 'auto'), lessons('topics', '--no-dedup'),
    ],
  },
  {
    name: 'triggers that are too wide, dead or unsafe',
    files: seed,
    steps: [
      add('No trigger at all.'), add('No trigger at all.', '--json'),
      add('Catch all.', '--file', '**/*'), add('Catch all.', '--file', '**', '--json'),
      add('Wide command.', '--cmd', '.*'), add('Wide command.', '--cmd', 'git'), add('Blank.', '--cmd', ' '),
      add('Back reference.', '--cmd', '(a)\\1'), add('Look ahead.', '--cmd', '(?=foo)bar', '--json'),
      add('Broken pattern.', '--cmd', '(unclosed'), add('Broken but second is fine.', '--cmd', '(unclosed', '--keyword', 'fine'),
      add('Too large.', '--cmd', 'a{1000}'.repeat(10)), add('Shaped.', '--cmd', '(a+)+$'),
      add('Unsafe glob.', '--file', 'src/[a-'), add('Unsafe glob.', '--file', 'x'.repeat(300)),
      add('Stop words only.', '--keyword', 'the of and'), add('Stop words only.', '--keyword', 'state of the art', '--json'),
      add('Low signal.', '--keyword', 'ab', '--keyword', 'test'),
      ...both('show', 'build'),
    ],
  },
  {
    name: 'file triggers: folders, outside, rebased, absolute, symlink',
    files: { ...seed, 'packages/app/src/m.ts': '', 'docs/readme.md': '', 'link': { link: 'packages/app' }, '../elsewhere/x.ts': '' },
    steps: [
      add('A folder.', '--file', 'src'), add('A folder.', '--file', 'src/'), add('Root.', '--file', '.'),
      add('Outside.', '--file', '../elsewhere/x.ts'), add('Outside.', '--file', '/etc/hosts', '--json'),
      add('Absolute.', '--file', '{root}/src/a.ts'), add('Root itself.', '--file', '{root}'),
      lessons('add', 'From a sub folder.', '--topic', 'build', '--file', 'src/m.ts', { cwd: 'packages/app' }),
      lessons('add', 'Glob from a sub folder.', '--topic', 'build', '--file', 'src/**/*.ts', { cwd: 'packages/app' }),
      lessons('add', 'Up from a sub folder.', '--topic', 'build', '--file', '../../docs/*.md', '--json', { cwd: 'packages/app' }),
      add('Dot slash.', '--file', './src/a.ts'), add('Backslash.', '--file', 'src\\build\\x.ts'),
      add('Through a link.', '--file', 'link/src/m.ts'), add('Negated.', '--file', '!src/**'),
      add('Two at once.', '--file', 'src/a.ts,src/b.ts'), add('Braces.', '--file', 'src/{a,b}.ts'),
      lessons('show', 'build', '--json'),
    ],
  },
  {
    name: 'warnings: broad, pending, dead, many triggers, near duplicate',
    files: { ...seed, ...Object.fromEntries(Array.from({ length: 45 }, (_, i) => [`lib/f${i}.js`, ''])) },
    steps: [
      git('init', '-q'), git('add', '-A'), git('commit', '-qm', 'one'),
      add('Broad glob.', '--file', 'src/**'), add('Everything in lib.', '--file', 'lib/*.js'),
      add('Not there yet.', '--file', 'src/new/thing.ts'), git('mv', 'src/a.ts', 'src/z.ts'), git('commit', '-qm', 'two'),
      add('Gone in history.', '--file', 'src/a.ts'), add('Gone in history too.', '--file', 'src/a.ts', '--json'),
      add('Nine keywords.', ...Array.from({ length: 9 }, (_, i) => ['--keyword', `word${i}`]).flat()),
      add('Keep the build always green today.', '--keyword', 'greenish'),
      add('Keep the build always green now.', '--keyword', 'greener', '--json'),
      ...[lessons('validate'), lessons('validate', '--json')].map((step) => ({ ...step, view: withoutNewName })),
    ],
  },
  {
    name: 'evidence, rationale, scope and an update of a known rule',
    files: seed,
    steps: [
      add('Keep the build green.', '--keyword', 'pipeline', '--evidence', 'a', '--evidence', 'b', '--evidence', 'a'),
      add('Keep the build green.', '--why', 'Red builds block all.'), add('Keep the build green.', '--why', 'Other words.', '--json'),
      add('Speak simply.', '--scope', 'always'), add('Speak simply.', '--scope', 'sometimes'), add('Keep the build green.', '--scope', 'always'),
      add('Unicode ✓ rule with “quotes” and\nnew lines\tand tabs.', '--keyword', 'ünïcode'),
      add('日本語 のルール.', '--keyword', '日本語'), add('😀 😀', '--keyword', 'emoji'), add('!!!', '--keyword', 'marks'),
      lessons('show', 'build'), lessons('query', '--always'), lessons('query', '--keyword', 'ünïcode 日本語', '--ids'),
    ],
  },
  {
    name: 'capture log and automatic pruning',
    files: {
      ...seed,
      [CONFIG]: { telemetry: true, autoPrune: true },
      [GRAPH]: {
        version: 1, topics: { build: { summary: 'B.' }, gone: { summary: 'Nobody.' } },
        triggers: { 't-orphan': { kind: 'file_glob', pattern: 'src/x.ts' } },
        lessons: { old: { rule: 'Old rule.', topics: ['build'], triggers: ['t-orphan'], evidence: [], status: 'deprecated', createdAt: '2026-01-01' } },
      },
    },
    steps: [add('Fresh rule.', '--file', 'src/new.ts'), add('Dead rule.', '--keyword', 'of the'), add('Another.', '--keyword', 'another', '--json'), ...both('stats')],
  },
  {
    name: 'many writers at once',
    files: seed,
    steps: [
      {
        together: ['Compile twice daily', 'Name branches well', 'Never skip reviews', 'Pin all versions', 'Read logs first', 'Write small commits']
          .map((rule, i) => ['lessons', 'add', rule, '--topic', 'build', '--keyword', `writer${i}`]),
      },
      lessons('validate'), lessons('show', 'build'),
    ],
  },
];
