// Asking for lessons: matching, order, limits, formats, sessions, logs and settings.
import { CONFIG, GRAPH, both, git, graph, lessons } from '../steps.mjs';

const words = 'word '.repeat(160).trim();
const seed = {
  [GRAPH]: graph({
    exact: ['Exact path rule.', 'src', { files: ['src/app/page.tsx'] }],
    folder: ['Folder rule.', 'src', { files: ['src/app/*.tsx'] }, { createdAt: '2026-03-01' }],
    tree: ['Tree rule.', 'src', { files: ['src/**'] }],
    except: ['Not for tests.', 'src', { files: ['src/**', '!src/**/*.test.ts'] }],
    commit: ['Commit rule.', 'git', { commands: ['\\bgit commit\\b'] }],
    push: ['Push rule.', 'git', { commands: ['\\bgit (push|commit)\\b'], keywords: ['push'] }],
    tdd: ['Write a failing test first.', 'tests', { keywords: ['tdd', 'test driven'] }, { evidence: ['pr:1'] }],
    lexical: ['Prefer deterministic snapshots over timestamps in golden output.', 'tests', { files: ['nowhere/x'] }],
    always: ['Speak simply.', 'style', {}, { scope: 'always' }],
    always2: ['Never push without asking.', 'style', { keywords: ['push'] }, { scope: 'always', createdAt: '2026-02-02' }],
    old: ['Retired rule.', 'src', { files: ['src/**'] }, { status: 'deprecated' }],
  }),
};
const long = graph(Object.fromEntries(Array.from({ length: 14 }, (_, i) => [`long-${i}`, [`Long rule ${i} ${words}`, 'big', { keywords: ['bigword'] }, { createdAt: `2026-01-${10 + i}` }]])));
const q = (...args) => lessons('query', ...args);

export default [
  {
    name: 'files, commands and keywords in every format',
    files: seed,
    steps: [
      q('--file', 'src/app/page.tsx'), q('--file', 'src/app/page.tsx', '--format', 'md'), q('--file', 'src/app/page.tsx', '--format', 'json'),
      q('--file', 'src/app/page.tsx', '--json'), q('--file', 'src/app/page.tsx', '--ids'), q('--file', 'src/a.test.ts'), q('--file', '{root}/src/x.ts'),
      q('--file', './src/x.ts'), q('--file', 'src\\app\\page.tsx'), q('--file', '../x.ts'), q('--file', 'docs/none.md'), q('--cmd', 'git commit -m "x"'),
      q('--command', 'cd /tmp && git push'), q('--cmd', 'git status', '--json'), q('--keyword', 'tdd'), q('--keyword', 'test-driven design'),
      q('--keyword', 'nothing here', '--json'), q('--keyword', 'golden snapshots timestamps'), q('--keyword', 'golden snapshots timestamps', '--json'),
      q('--file', 'src/app/page.tsx', '--cmd', 'git push', '--keyword', 'tdd', '--ids'), q('--always'), q('--always', '--json'),
      q('--always', '--file', 'src/x.ts', '--format', 'md'),
    ],
  },
  {
    name: 'bad input to query',
    files: seed,
    steps: [
      q(), q('--json'), q('--top', '0', '--file', 'a'), q('--top', 'abc', '--file', 'a'), q('--top', '0x10', '--file', 'a'), q('--top', ' 3 ', '--file', 'src/x.ts'),
      q('--max-tokens', '-1', '--file', 'a'), q('--format', 'xml', '--file', 'a'), q('--top', '0', '--format', 'xml', '--file', 'a'), q('--max-tokens', 'abc', '--format', 'xml', '--json'), q('--top', '0', '--max-tokens', '0'), q('--fil', 'a'), q('--file'), q('--file', ''), q('--file', 'a', '--file', ''), q('--cmd', 'a', '--cmd', 'b'), q('--cmd', 'a', '--cmd', 'b', '--file', 'c'), q('--session'), q('--file', 'a', '--session', 'x', '--session', 'y'),
      q('--file', 'src/x.ts', '--file', '--file', 'other.ts'), q('--file', '--file', 'src/x.ts'), q('--file', 'src/x.ts', '--file', 'other.ts', '--file'),
      q('extra', '--file', 'a'), q('--file=src/x.ts'), q('--file', 'src/x.ts', '--ids=yes'), q('--keyword', ' '), q('--top', '99999999999999999999', '--file', 'src/x.ts'),
    ],
  },
  {
    name: 'several files in one query',
    files: { ...seed, [CONFIG]: { telemetry: true }, 'src/app/page.tsx': '' },
    steps: [
      ...['src/x.ts', 'src/app/page.tsx', 'docs/none.md'].map((file) => q('--file', file, '--ids')),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--ids'), q('--file', 'src/app/page.tsx', '--file', 'src/x.ts', '--ids'),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--file', 'docs/none.md', '--json'), q('--file', 'src/x.ts', '--file', './src/x.ts', '--file', '{root}/src/x.ts', '--json'),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--cmd', 'git push', '--keyword', 'tdd', '--always', '--json'), q('--file', 'docs/none.md', '--file', 'other.md'),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--top', '2', '--format', 'md'), q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--max-tokens', '5', '--ids'),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--all', '--format', 'json'),
      ...['1', '1', '9', '9'].map((top) => q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--session', 'many', '--top', top, '--ids')),
      q('--file', 'src/x.ts', '--file', 'src/app/page.tsx', '--session', 'many', '--json'), q('--file', 'x.ts', '--file', 'app/page.tsx', '--json', { cwd: 'src' }), ...both('stats'),
      { files: { [GRAPH]: '{ truncated' } }, q('--file', 'a', '--file', 'b', '--json'), { files: { [GRAPH]: null } }, q('--file', 'a', '--file', 'b', '--format', 'json'),
    ],
  },
  {
    name: 'limits and budgets',
    files: { [GRAPH]: long },
    steps: [
      q('--keyword', 'bigword', '--ids', '--json'), q('--keyword', 'bigword', '--top', '2', '--ids'), q('--keyword', 'bigword', '--max-tokens', '10', '--ids'),
      q('--keyword', 'bigword', '--all', '--json'), q('--keyword', 'bigword', '--all'), q('--file', 'a', '--file', 'b', '--keyword', 'bigword', '--all'), q('--file', 'a', '--file', 'b', '--keyword', 'bigword', '--ids', '--session', 'files'), q('--file', 'a', '--file', 'b', '--keyword', 'bigword', '--top', '100', '--max-tokens', '100000', '--session', 'files', '--json'), q('--keyword', 'bigword', '--top', '100', '--max-tokens', '100000', '--session', 'cap'),
      q('--keyword', 'bigword', '--top', '100', '--max-tokens', '100000', '--session', 'cap', '--ids', '--json'),
      { files: { [CONFIG]: { recallLimit: 3, recallMaxTokens: 700 } } }, q('--keyword', 'bigword', '--json'), q('--keyword', 'bigword', '--top', '5', '--json'),
      { files: { [CONFIG]: { recallLimit: 500, recallMaxTokens: 900000 } } }, q('--keyword', 'bigword', '--json'),
      { files: { [CONFIG]: { recallLimit: 0, recallMaxTokens: 'x' } } }, q('--keyword', 'bigword', '--json'),
      { files: { [CONFIG]: '{ broken' } }, q('--keyword', 'bigword', '--top', '1'), { files: { [CONFIG]: '[]' } }, q('--keyword', 'bigword', '--top', '1'),
      { files: { [CONFIG]: '{"recallLimit": 2.5, "unknown": 1, "telemetry": "yes"}' } }, q('--keyword', 'bigword', '--top', '1', '--json'),
    ],
  },
  {
    name: 'sessions: shown once, no-dedup, auto, old state files',
    files: seed,
    steps: [
      q('--file', 'src/x.ts', '--session', 's 1/ü'), q('--file', 'src/x.ts', '--session', 's 1/ü'), q('--file', 'src/x.ts', '--session', 's 1/ü', '--json'),
      q('--file', 'src/app/page.tsx', '--session', 's 1/ü'), q('--file', 'src/x.ts', '--session', 's 1/ü', '--no-dedup'), q('--file', 'src/x.ts', '--session', 'other'),
      q('--file', 'src/x.ts', '--session', 'auto'), q('--file', 'src/x.ts', '--session', 'auto'), q('--file', 'src/x.ts', '--session', 'auto', { env: { AGENTSMESH_SESSION_ID: 'env-id' } }),
      q('--always', '--session', 'auto'), q('--always', '--session', 'auto'), q('--always', '--session', 'auto', '--json'),
      { edit: 'tmp/agentsmesh-lessons-seen', change: (t) => t.replace(/\d{4}-\d\d-\d\dT[\d:.]+Z/g, (d) => new Date(Date.parse(d) - 40 * 60_000).toISOString()).replace(/\b\d{13}\b/g, (n) => String(Number(n) - 40 * 60_000)) },
      q('--file', 'src/x.ts', '--session', 'auto'), q('--file', 'src/x.ts', '--session', 'other'),
      { edit: 'tmp/agentsmesh-lessons-seen', change: () => '["exact","tree"]' }, q('--file', 'src/app/page.tsx', '--session', 'other', '--ids'),
      { edit: 'tmp/agentsmesh-lessons-seen', change: () => 'not json' }, q('--file', 'src/app/page.tsx', '--session', 'other', '--ids'),
    ],
  },
  {
    name: 'no graph, sub folder, nested project, home folder',
    files: { 'pkg/deep/x.ts': '', 'inner/.agentsmesh/lessons/lessons.json': graph({ in: ['Inner rule.', 'i', { files: ['**/x.ts', 'x.ts'] }] }), 'inner/a/x.ts': '' },
    steps: [
      q('--file', 'pkg/deep/x.ts'), q('--keyword', 'abc', '--json'), lessons('topics'), lessons('show', 'x'), lessons('validate'), lessons('stats'), lessons('journal'), lessons('prune'),
      { files: seed }, q('--file', 'x.ts', '--ids', { cwd: 'pkg/deep' }), q('--file', 'x.ts', '--ids', { cwd: 'inner/a' }), q('--file', '{root}/src/x.ts', '--ids', { cwd: 'inner' }),
      lessons('topics', { cwd: 'inner/a' }), lessons('topics', { env: { HOME: '{root}' } }), lessons('add', 'At home.', '--topic', 'src', '--trigger-kw', 'home', { env: { HOME: '{root}' } }),
      lessons('import-md', { env: { HOME: '{root}' } }),
    ],
  },
  {
    name: 'recall log, stats and the outcome log',
    files: { ...seed, [CONFIG]: { telemetry: true } },
    steps: [
      ...both('stats'), q('--file', 'src/app/page.tsx', '--session', 'a'), q('--file', 'src/app/page.tsx', '--session', 'a'), q('--cmd', 'git commit', '--session', 'a'),
      q('--keyword', 'zzz'), q('--keyword', 'golden snapshots timestamps'), q('--always'), q('--file', 'src/x.ts', { env: { AGENTSMESH_LESSONS_TELEMETRY: '0' } }),
      q('--file', 'src/y.ts', { env: { AGENTSMESH_LESSONS_OUTCOME_LOG: '0' } }), ...both('stats'), ...both('validate'),
      { files: { [CONFIG]: { outcomeLog: false } } }, q('--cmd', 'git push', '--session', 'b'), ...both('stats'),
      q('--cmd', 'git push', '--session', 'c', { env: { AGENTSMESH_LESSONS_TELEMETRY: '1' } }), ...both('stats', { env: { AGENTSMESH_LESSONS_TELEMETRY: '1' } }),
    ],
  },
  {
    name: 'a lesson that did not help sinks below its equal',
    files: {
      [GRAPH]: graph({ 'l-a': ['Do foo carefully.', 't', { keywords: ['foo'] }], 'l-b': ['Do foo carefully too.', 't', { keywords: ['foo'] }] }),
      '.agentsmesh/lessons/outcome-log.jsonl': [0, 10, 20, 30]
        .flatMap((m) => [
          { ts: new Date(Date.UTC(2026, 0, 1, 0, m)).toISOString(), kind: 'delivered', lessonId: 'l-a', contextKey: 'file:src/foo.ts', session: 's1' },
          { ts: new Date(Date.UTC(2026, 0, 1, 0, m + 1)).toISOString(), kind: 'failure', contextKey: 'file:src/foo.ts', session: 's1' },
        ])
        .map((e) => JSON.stringify(e)).join('\n'),
    },
    steps: [q('--keyword', 'foo', '--json'), ...both('stats'), ...both('validate')],
  },
  {
    name: 'graphs that cannot be read',
    files: seed,
    steps: [
      { files: { [GRAPH]: '{ truncated' } }, q('--file', 'src/x.ts'), q('--file', 'src/x.ts', '--json'), lessons('topics'), lessons('show', 'x', '--json'), ...both('validate'),
      lessons('add', 'New.', '--topic', 'src', '--trigger-kw', 'new'), lessons('deprecate', 'exact'), lessons('prune'), lessons('stats'),
      { files: { [GRAPH]: '{"version": 9, "lessons": {}, "topics": {}, "triggers": {}}' } }, q('--file', 'src/x.ts'), lessons('topics'), ...both('validate'), lessons('add', 'New.', '--topic', 'src', '--trigger-kw', 'new'),
      { files: { [GRAPH]: '{"version": 2, "lessons": {"a": {"rule": ""}}, "topics": {}, "triggers": {}}' } }, q('--file', 'src/x.ts'), ...both('validate'), lessons('topics'),
      { files: { [GRAPH]: '' } }, q('--file', 'src/x.ts'), ...both('validate'), { files: { [GRAPH]: null } }, { files: { [GRAPH]: { dir: true } } }, q('--file', 'src/x.ts'), ...both('validate'), lessons('topics'),
    ],
  },
  {
    name: 'byte order mark, first version, unknown fields',
    files: { 'src/x.ts': '', [GRAPH]: `\uFEFF${JSON.stringify({ ...graph({ a: ['Rule A.', 't', { files: ['src/x.ts'] }] }), version: 1 })}` },
    steps: [q('--file', 'src/x.ts'), lessons('add', 'Rule B.', '--topic', 't', '--trigger-kw', 'bee'), q('--keyword', 'bee', '--json')],
  },
  {
    name: 'an unmerged graph in Git',
    files: { [GRAPH]: graph({ a: ['Rule A.', 't', { keywords: ['alpha'] }] }) },
    steps: [
      git('init', '-q', '-b', 'main'), git('add', '-A'), git('commit', '-qm', 'one'), git('checkout', '-qb', 'side'), lessons('add', 'Side rule.', '--topic', 't', '--trigger-kw', 'sidekw'),
      git('commit', '-qam', 'side'), git('checkout', '-q', 'main'), lessons('add', 'Main rule.', '--topic', 't', '--trigger-kw', 'mainkw'), git('commit', '-qam', 'main'),
      { ...git('merge', 'side'), view: (t) => t.replace(/[0-9a-f]{7,40}/g, '<hash>') }, q('--keyword', 'alpha'), q('--keyword', 'alpha', '--json'), ...both('validate'), lessons('topics'),
    ],
  },
];
