// Adding lessons: ids, merging, warnings, refusals and what is written.
import { CONFIG, GRAPH, both, git, graph, learn, lessons } from '../steps.mjs';

const seed = { [GRAPH]: graph({ base: ['Keep the build green.', 'build', { files: ['src/build/*.ts'] }] }), 'src/a.ts': '', 'src/build/x.ts': '' };
const add = (rule, ...args) => lessons('add', rule, '--topic', 'build', ...args);

export default [
  {
    name: 'first lesson in an empty folder',
    steps: [
      learn('Always run the linter first.', 'lint', '--trigger-file', 'src/**/*.ts', '--trigger-cmd', '\\bnpm run lint\\b', '--trigger-kw', 'linter'),
      ...both('topics'), ...both('show', 'lint'), ...both('show', 'lint-always-run-the-linter-first'), ...both('validate'),
      learn('Always run the linter first.', 'lint', '--trigger-file', 'src/**/*.ts'),
      learn('always  RUN the linter first', 'lint', '--trigger-kw', 'eslint', '--evidence', 'commit:1', '--rationale', 'It is fast.'),
      lessons('add', 'Always run the linter first.', '--topic', 'lint', '--json'),
    ],
  },
  {
    name: 'topics: unknown, invalid, missing summary, new',
    files: seed,
    steps: [
      lessons('add', 'A rule.', '--topic', 'nope', '--trigger-kw', 'alpha'),
      lessons('add', 'A rule.', '--topic', 'nope', '--trigger-kw', 'alpha', '--json'),
      lessons('add', 'A rule.', '--topic', 'nope', '--new-topic', '--trigger-kw', 'alpha'),
      lessons('add', 'A rule.', '--topic', 'Bad Topic!', '--new-topic', '--topic-summary', 's', '--trigger-kw', 'alpha'),
      lessons('add', 'A rule.', '--topic', '-x', '--new-topic', '--topic-summary', 's', '--trigger-kw', 'alpha', '--json'),
      lessons('add', 'A rule.', '--trigger-kw', 'alpha'), lessons('add', 'A rule.', '--new-topic', '--topic-summary', 's', '--trigger-kw', 'alpha'),
      lessons('add', '--topic', 'build', '--trigger-kw', 'alpha'),
      lessons('add', '   ', '--topic', 'build', '--trigger-kw', 'alpha', '--json'),
      lessons('add', 'x'.repeat(2001), '--topic', 'build', '--trigger-kw', 'alpha'),
      lessons('add', 'x'.repeat(2000), '--topic', 'build', '--trigger-kw', 'alpha'),
      lessons('add', '--rule=--no-verify is forbidden', '--topic', 'build', '--trigger-cmd', '--no-verify'),
      lessons('add', '--no-verify is forbidden', '--topic', 'build', '--trigger-cmd', '--no-verify'),
      lessons('topics'),
    ],
  },
  {
    // The rule for agents names the flag for `query`, so they add it to the other commands too.
    name: 'a session changes nothing outside query',
    files: seed,
    steps: [
      add('With a session.', '--trigger-file', 'src/a.ts', '--session', 'auto'), lessons('--session', 'auto', 'topics'), lessons('topics', '--session'), lessons('show', 'build', '--session', 'x', '--json'),
      ...['validate', 'journal', 'stats', 'resolve', 'prune'].map((name) => lessons(name, '--session', 'auto')), lessons('strip-markers', '--session', 'a', '--session', 'b'),
      lessons('deprecate', 'base', '--session=auto'), lessons('add', 'A rule.', '--topic', 'build', '--trigger-kw', 'alpha', '--sesion', 'auto'), lessons('topics', '--no-dedup'),
    ],
  },
  {
    name: 'triggers that are too wide, dead or unsafe',
    files: seed,
    steps: [
      add('No trigger at all.'), add('No trigger at all.', '--json'),
      add('Catch all.', '--trigger-file', '**/*'), add('Catch all.', '--trigger-file', '**', '--json'),
      add('Wide command.', '--trigger-cmd', '.*'), add('Wide command.', '--trigger-cmd', 'git'), add('Blank.', '--trigger-cmd', ' '),
      add('Back reference.', '--trigger-cmd', '(a)\\1'), add('Look ahead.', '--trigger-cmd', '(?=foo)bar', '--json'),
      add('Broken pattern.', '--trigger-cmd', '(unclosed'), add('Broken but second is fine.', '--trigger-cmd', '(unclosed', '--trigger-kw', 'fine'),
      add('Too large.', '--trigger-cmd', 'a{1000}'.repeat(10)), add('Shaped.', '--trigger-cmd', '(a+)+$'),
      add('Unsafe glob.', '--trigger-file', 'src/[a-'), add('Unsafe glob.', '--trigger-file', 'x'.repeat(300)),
      add('Stop words only.', '--trigger-kw', 'the of and'), add('Stop words only.', '--trigger-kw', 'state of the art', '--json'),
      add('Low signal.', '--trigger-kw', 'ab', '--trigger-kw', 'test'),
      ...both('show', 'build'),
    ],
  },
  {
    name: 'file triggers: folders, outside, rebased, absolute, symlink',
    files: { ...seed, 'packages/app/src/m.ts': '', 'docs/readme.md': '', 'link': { link: 'packages/app' }, '../elsewhere/x.ts': '' },
    steps: [
      add('A folder.', '--trigger-file', 'src'), add('A folder.', '--trigger-file', 'src/'), add('Root.', '--trigger-file', '.'),
      add('Outside.', '--trigger-file', '../elsewhere/x.ts'), add('Outside.', '--trigger-file', '/etc/hosts', '--json'),
      add('Absolute.', '--trigger-file', '{root}/src/a.ts'), add('Root itself.', '--trigger-file', '{root}'),
      lessons('add', 'From a sub folder.', '--topic', 'build', '--trigger-file', 'src/m.ts', { cwd: 'packages/app' }),
      lessons('add', 'Glob from a sub folder.', '--topic', 'build', '--trigger-file', 'src/**/*.ts', { cwd: 'packages/app' }),
      lessons('add', 'Up from a sub folder.', '--topic', 'build', '--trigger-file', '../../docs/*.md', '--json', { cwd: 'packages/app' }),
      add('Dot slash.', '--trigger-file', './src/a.ts'), add('Backslash.', '--trigger-file', 'src\\build\\x.ts'),
      add('Through a link.', '--trigger-file', 'link/src/m.ts'), add('Negated.', '--trigger-file', '!src/**'),
      add('Two at once.', '--trigger-file', 'src/a.ts,src/b.ts'), add('Braces.', '--trigger-file', 'src/{a,b}.ts'),
      lessons('show', 'build', '--json'),
    ],
  },
  {
    name: 'warnings: broad, pending, dead, many triggers, near duplicate',
    files: { ...seed, ...Object.fromEntries(Array.from({ length: 45 }, (_, i) => [`lib/f${i}.js`, ''])) },
    steps: [
      git('init', '-q'), git('add', '-A'), git('commit', '-qm', 'one'),
      add('Broad glob.', '--trigger-file', 'src/**'), add('Everything in lib.', '--trigger-file', 'lib/*.js'),
      add('Not there yet.', '--trigger-file', 'src/new/thing.ts'), git('mv', 'src/a.ts', 'src/z.ts'), git('commit', '-qm', 'two'),
      add('Gone in history.', '--trigger-file', 'src/a.ts'), add('Gone in history too.', '--trigger-file', 'src/a.ts', '--json'),
      add('Nine keywords.', ...Array.from({ length: 9 }, (_, i) => ['--trigger-kw', `word${i}`]).flat()),
      add('Keep the build always green today.', '--trigger-kw', 'greenish'),
      add('Keep the build always green now.', '--trigger-kw', 'greener', '--json'),
      lessons('validate'), lessons('validate', '--json'),
    ],
  },
  {
    name: 'evidence, rationale, scope and an update of a known rule',
    files: seed,
    steps: [
      add('Keep the build green.', '--trigger-kw', 'pipeline', '--evidence', 'a', '--evidence', 'b', '--evidence', 'a'),
      add('Keep the build green.', '--rationale', 'Red builds block all.'), add('Keep the build green.', '--rationale', 'Other words.', '--json'),
      add('Speak simply.', '--scope', 'always'), add('Speak simply.', '--scope', 'sometimes'), add('Keep the build green.', '--scope', 'always'),
      add('Unicode ✓ rule with “quotes” and\nnew lines\tand tabs.', '--trigger-kw', 'ünïcode'),
      add('日本語 のルール.', '--trigger-kw', '日本語'), add('😀 😀', '--trigger-kw', 'emoji'), add('!!!', '--trigger-kw', 'marks'),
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
    steps: [add('Fresh rule.', '--trigger-file', 'src/new.ts'), add('Dead rule.', '--trigger-kw', 'of the'), add('Another.', '--trigger-kw', 'another', '--json'), ...both('stats')],
  },
  {
    name: 'many writers at once',
    files: seed,
    steps: [
      {
        together: ['Compile twice daily', 'Name branches well', 'Never skip reviews', 'Pin all versions', 'Read logs first', 'Write small commits']
          .map((rule, i) => ['lessons', 'add', rule, '--topic', 'build', '--trigger-kw', `writer${i}`]),
      },
      lessons('validate'), lessons('show', 'build'),
    ],
  },
];
