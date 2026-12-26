// Retiring, merging, trimming and checking lessons.
import { CONFIG, GRAPH, both, git, graph, lessons } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    one: ['First rule.', 'alpha', { files: ['src/a.ts'], keywords: ['first'] }, { evidence: ['e1'] }],
    two: ['Second rule.', 'alpha', { files: ['src/a.ts'], commands: ['\\bnpm test\\b'] }, { evidence: ['e2', 'e1'], rationale: 'Why two.' }],
    three: ['Third rule.', 'beta', { keywords: ['third'] }, { createdAt: '2026-02-01' }],
    four: ['Fourth rule.', 'beta', { keywords: ['fourth'] }, { status: 'deprecated' }],
    always: ['Fifth rule for all.', 'beta', {}, { scope: 'always' }],
  }),
  'src/a.ts': '',
};

export default [
  {
    name: 'deprecate',
    files: seed,
    steps: [
      ...both('deprecate', 'nope'), lessons('deprecate'), lessons('deprecate', 'one', '--superseded-by', 'nope'),
      lessons('deprecate', 'one', '--superseded-by', 'one'), lessons('deprecate', 'one', '--superseded-by', 'four'),
      lessons('deprecate', 'one', '--superseded-by', 'two'), lessons('deprecate', 'one'), lessons('deprecate', 'one', '--superseded-by', 'three', '--json'),
      lessons('deprecate', 'two', '--superseded-by', 'one'), lessons('deprecate', 'two', '--json'), lessons('deprecate', 'always'),
      ...both('show', 'one'), ...both('show', 'alpha'), ...both('topics'), ...both('validate'), ...both('journal'),
    ],
  },
  {
    name: 'merge',
    files: seed,
    steps: [
      lessons('merge'), lessons('merge', 'one'), lessons('merge', 'one', 'two', 'three'), ...both('merge', 'nope', 'two'), ...both('merge', 'one', 'nope'),
      lessons('merge', 'one', 'one'), lessons('merge', 'four', 'two'), lessons('merge', 'one', 'four'), ...both('merge', 'one', 'two'),
      lessons('merge', 'two', 'three', '--json'), lessons('show', 'three'), lessons('show', 'two', '--json'), lessons('merge', 'always', 'three'),
      lessons('merge', 'three', 'always'), ...both('validate'),
    ],
  },
  {
    name: 'untrigger',
    files: seed,
    steps: [
      lessons('untrigger'), lessons('untrigger', 'one'), ...both('untrigger', 'nope', 't-f-0'), ...both('untrigger', 'one', 'nope'),
      lessons('untrigger', 'one', 't-k-1'), lessons('untrigger', 'one', 't-f-0'), lessons('untrigger', 'one', 't-f-0', '--json'),
      lessons('untrigger', 'two', 't-f-0', '--json'), lessons('untrigger', 'four', 't-k-4'), lessons('untrigger', 'two', 't-k-3'), ...both('validate'),
    ],
  },
  {
    name: 'prune: over the cap, dead patterns, orphans, renamed files',
    files: {
      'src/a.ts': 'a\n'.repeat(20), 'src/keep.ts': '',
      [GRAPH]: graph(
        {
          many: ['Many triggers.', 't', { keywords: Array.from({ length: 11 }, (_, i) => `key${i}`) }],
          sharer: ['Shares triggers.', 't', { keywords: ['key3', 'key4', 'key5'] }],
          sharer2: ['Shares more.', 't', { keywords: ['key4'] }],
          dead: ['Dead command.', 't', { commands: ['(a)\\1', '\\bmake\\b'] }],
          only: ['Only a dead one.', 't', { commands: ['(b)\\1'] }],
          files: ['Renamed file.', 't', { files: ['src/a.ts', 'src/keep.ts', 'src/never.ts'] }],
          retired: ['Retired.', 'old', { keywords: ['alone'] }, { status: 'deprecated' }],
        },
      ),
    },
    steps: [
      git('init', '-q'), git('add', '-A'), git('commit', '-qm', 'one'), git('mv', 'src/a.ts', 'src/b.ts'), git('commit', '-qm', 'two'),
      ...both('prune'), lessons('prune', '--cap', '0'), lessons('prune', '--cap', 'x'), lessons('prune', '--cap', '3', '--json'),
      ...['9007199254740993', '99999999999999999999999', '9'.repeat(309), ' 4 ', '007'].flatMap((cap) => both('prune', '--cap', cap)),
      lessons('prune', '--cap', '3'), lessons('prune', '--apply'), ...both('prune'), lessons('prune', '--apply', '--cap', '2', '--json'), ...both('validate'),
    ],
  },
  {
    name: 'strip-markers',
    files: {
      [GRAPH]: graph({
        a: ['Run tests (promoted from: x.md). Then push.', 't', { keywords: ['alpha'] }],
        b: ['Rule text (Evidence: L12, L13)', 't', { keywords: ['beta'] }], c: ['[L12] Rule with a tag.', 't', { keywords: ['gamma'] }],
        d: ['Clean rule.', 't', { keywords: ['delta'] }], e: ['(Evidence: L1)', 't', { keywords: ['epsilon'] }],
        f: ['Rule — evidence L4, L9.', 't', { keywords: ['zeta'] }], g: ['Rule (L55) end (L56).', 't', { keywords: ['eta'] }],
      }),
    },
    steps: [...both('strip-markers', '--dry-run'), lessons('strip-markers'), lessons('strip-markers', '--json'), lessons('show', 't')],
  },
  {
    name: 'validate: every kind of finding',
    files: {
      'src/a.ts': '', '.agentsmesh/lessons/journal.md': '# Journal\n\nOld notes.\n',
      [GRAPH]: {
        version: 2,
        topics: { t: { summary: 'T.' }, empty: { summary: 'E.' } },
        triggers: {
          bad: { kind: 'command_pattern', pattern: '(x' }, unsafe: { kind: 'command_pattern', pattern: '(x)\\1' }, broad: { kind: 'command_pattern', pattern: '.' },
          glob: { kind: 'file_glob', pattern: 'src\\a.ts' }, all: { kind: 'file_glob', pattern: '**/*' }, dup1: { kind: 'keyword', pattern: 'same' },
          dup2: { kind: 'keyword', pattern: 'Same' }, low: { kind: 'keyword', pattern: 'ab' }, stop: { kind: 'keyword', pattern: 'the of' },
          orphan: { kind: 'keyword', pattern: 'lonely' }, runner: { kind: 'command_pattern', pattern: '^npx vitest' }, wide: { kind: 'file_glob', pattern: 'src/**' },
        },
        lessons: {
          a: { rule: 'Rule A.', topics: ['t', 'ghost'], triggers: ['bad', 'missing'], evidence: [], status: 'active', createdAt: '2026-01-01' },
          b: { rule: 'rule a', topics: ['t'], triggers: ['unsafe', 'broad', 'glob', 'all'], evidence: [], status: 'active', createdAt: '2026-01-01' },
          c: { rule: 'Rule C.', topics: ['t'], triggers: ['dup1', 'dup2', 'dup1', 'low', 'stop', 'runner', 'wide'], evidence: [], status: 'active', createdAt: '2026-01-01' },
          d: { rule: 'Rule D.', topics: ['t'], triggers: [], evidence: [], status: 'active', createdAt: '2026-01-01' },
          e: { rule: 'Rule E.', topics: ['t'], triggers: ['low'], evidence: [], status: 'superseded', supersededBy: 'ghost', createdAt: '2026-01-01' },
          f: { rule: 'Rule F.', topics: ['t'], triggers: ['low'], evidence: [], status: 'superseded', createdAt: '2026-01-01' },
          g: { rule: 'Rule G.', topics: ['t'], triggers: ['low'], evidence: [], status: 'superseded', supersededBy: 'h', createdAt: '2026-01-01' },
          h: { rule: 'Rule H.', topics: ['t'], triggers: ['low'], evidence: [], status: 'superseded', supersededBy: 'g', createdAt: '2026-01-01' },
        },
      },
    },
    steps: [...both('validate'), ...both('topics'), ...both('show', 't'), ...both('show', 'c'), ...both('show', 'zzz'), lessons('show'), ...both('journal'), ...both('prune')],
  },
  {
    name: 'an edit that would add a problem is refused, old problems stay allowed',
    files: { [GRAPH]: graph({ a: ['Rule A.', 't', { keywords: ['a1'] }, { topics: ['t', 'ghost'] }], b: ['Rule B.', 't', { keywords: ['bee'] }] }) },
    steps: [lessons('validate'), lessons('add', 'New one.', '--topic', 't', '--trigger-kw', 'newer'), lessons('deprecate', 'b'), lessons('untrigger', 'a', 't-k-0'), lessons('validate', '--json')],
  },
  {
    name: 'effect findings in validate',
    files: { [CONFIG]: { telemetry: true }, [GRAPH]: graph({ a: ['Rule A.', 't', { keywords: ['alpha'] }], b: ['Rule B.', 't', { keywords: ['beta'] }] }) },
    steps: [lessons('query', '--keyword', 'alpha'), ...both('validate'), ...both('stats')],
  },
];
