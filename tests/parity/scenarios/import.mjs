// `lessons import-md`: the old YAML and Markdown store becomes a graph, by command or on the first use.
import { FIXTURE, FIXTURE_HASH, store } from '../legacy.mjs';
import { each, exits, holds, version } from '../merges.mjs';
import { GRAPH, both, lessons } from '../steps.mjs';

const HOME = '.agentsmesh/lessons';
const run = (args, expect, extra) => ({ ...lessons(...args), expect, ...extra });
const importMd = (args, expect, extra) => run(['import-md', '--migrated-at', '2026-06-05', ...args], expect, extra);
const shown = (wanted) => ({ sh: `cat ${GRAPH}`, expect: holds(wanted) });

/** Import a fresh copy of the store below `old` once for each value of `--migrated-at`. */
const dates = (values, texts) => ({
  sh: values
    .map((v) => `rm -rf .agentsmesh; cp -R old .agentsmesh; $PROGRAM lessons import-md --json --migrated-at ${v}; echo "exit $?"; grep -m1 createdAt ${GRAPH}; true`)
    .join('\n'),
  expect: exits(0, ...texts),
});
const plain = store({ alpha: ['1. Rule one.\n2. Rule two.'] });

const graph = version({
  'known-rule': ['alpha k-alpha', { rule: 'Check the flag first.', evidence: ['pr-1'] }],
  'retired-rule': ['alpha k-alpha', { rule: 'Retired rule.', status: 'deprecated' }],
}, { topics: { alpha: 'Kept summary.' }, triggers: { 'f-src': 'src' } });
const more = store({
  alpha: [
    '1. check the FLAG first! (Evidence L1)\n2. Retired rule.\n3. A new rule about buffers.',
    { summary: 'Other summary.', files: ['src/**', 'src/**', 'lib/**'], keywords: ['alpha'] },
  ],
  gamma: ['- Check the flag first.\n- Gamma needs a restart.', { commands: ['^make gamma'], keywords: ['alpha'] }],
});

export default [
  {
    name: 'the old store becomes a graph',
    files: {
      ...FIXTURE, [`${HOME}/distill-ledger.yaml`]: 'a: 1\n', [`${HOME}/distill-proposal.md`]: 'x\n', [`${HOME}/journal.legacy.md`]: 'x\n',
      [`${HOME}/notes.md`]: 'x\n', [`${HOME}/topics/deep/more.txt`]: 'x\n',
    },
    steps: [
      importMd([], exits(0, 'topics=2 lessons=5 triggers=7', 'removed legacy: 4 paths')), { sh: `git hash-object ${GRAPH}`, expect: exits(0, FIXTURE_HASH) },
      ...both('import-md').map((step) => ({ ...step, expect: exits(1, 'lessons.json already exists. Pass --merge') })),
      run(['import-md', '--force'], exits(1, 'No legacy lessons store found')), run(['import-md', '--merge', '--json'], exits(1, 'No legacy lessons store found')),
      run(['query', '--file', 'src/alpha/x.ts'], exits(0, 'Always check the alpha flag')), lessons('show', 'beta-rules'), { files: { [GRAPH]: null } },
      run(['import-md'], exits(1, 'nothing to migrate')),
    ],
  },
  {
    name: 'dates and usage errors',
    files: Object.fromEntries(Object.entries(plain).map(([name, content]) => [name.replace('.agentsmesh', 'old'), content])),
    steps: [
      dates(['2026-06-05T10:30:00Z', '2026-06-05T10:30:00.5', '0004-02-29'], ['2026-06-05T10:30:00.5', '0004-02-29', '"lessonCount":2']),
      dates(
        ['2025-02-29', '2026-06-05T24:00:00Z', '2026-06-05T10:30', '2026-06-05T10:30:00+02:00', '0000-02-29', '2026-6-5', '" 2026-06-05"', '""'],
        ['must be a real date', '(got \\"2026-6-5\\")'],
      ),
      { sh: 'rm -rf .agentsmesh; cp -R old .agentsmesh' },
      each(['import-md --dry-run', 'import-md old', 'import-md --migrated-at', 'resolve old', 'resolve --force'], { codes: '22222' }),
      run(['import-md'], exits(0, 'lessons=2')), shown({ lessons: 'alpha-rule-1 alpha-rule-2', 'alpha-rule-1.createdAt': '<today>' }),
    ],
  },
  {
    name: 'into a graph that exists',
    files: { ...more, [GRAPH]: graph },
    steps: [
      importMd([], exits(1, 'lessons.json already exists')), importMd(['--merge', '--force'], exits(0, 'topics=2 lessons=3 triggers=2')),
      shown({
        'known-rule.evidence': 'pr-1 legacy:.agentsmesh/lessons/topics/alpha.md#rule-1 legacy:L1 legacy:.agentsmesh/lessons/topics/gamma.md#rule-1',
        'topics.alpha': { summary: 'Kept summary.' },
      }),
      { files: { ...more, [GRAPH]: graph } }, importMd(['--merge', '--json'], exits(0, '"lessonCount":3')), { files: { ...more, [GRAPH]: graph } },
      importMd(['--force', '--json'], exits(0, '"lessonCount":5')), shown({ topics: 'alpha gamma', 'alpha-rule-2.status': 'active' }),
      { files: { ...more, [GRAPH]: null } }, importMd(['--merge'], exits(0, 'lessons=4')), { files: { ...more, [GRAPH]: version({}) } },
      importMd([], exits(1, 'already exists')), importMd(['--force'], exits(0, 'lessons=5')),
      { files: { ...more, [GRAPH]: '{ broken' } }, importMd(['--merge'], exits(1, 'could not be parsed')), importMd(['--force'], exits(1, 'could not be parsed')),
      { files: { [GRAPH]: `<<<<<<< a\n${JSON.stringify(graph)}\n=======\n${JSON.stringify(graph)}\n>>>>>>> b\n` } }, importMd(['--merge'], exits(1, 'oncebit resolve')),
    ],
  },
];
