// Writes validate.json: the findings of AgentsMesh for hand-written and random graphs.
// Usage: cd AGENTSMESH && CASES=150 SEED=5 node_modules/.bin/tsx validate.mts OUT
import { cases, load, random, rename, save } from './host.mjs';

const { validateLessonsGraph } = await load('lessons/validate');
const { fileGlobLiveness, fileGlobMatchCount } = await load('lessons/validate-liveness');
const { projectFilesOf } = await load('lessons/project-files');

type Obj = Record<string, any>;
type History = { tracked: string[]; deleted: string[]; renamedAway: string[] } | null;
type Files = { paths: string[]; history: History };
const { int, pick } = random(Number(process.env.SEED ?? 5));
const some = <T,>(max: number, make: () => T): T[] => Array.from({ length: int(max + 1) }, make);

const topicIds = ['git', 'shell', '0', '10', 'a-b', 'unused'];
const patterns: Record<string, string[]> = {
  file_glob: [
    'src/a.ts', './src/a.ts', 'src/**', '**/*.ts', '**', '*', '*.md', '!src/**', 'src/{a,b}.ts', 'a{1..100}', 'old/gone.ts', 'old/**',
    'moved/*.ts', 'moved/x.ts', 'kept/file.ts', 'new/file.ts', 'dist/app.js', 'src\\a.ts', '[', 'src/[ab].ts', 'src/@(a|b).ts', 'docs/**/*.md',
    `${'x/'.repeat(60)}{`, '/abs/path.ts', 'a/**/b/**/c/**', 'na\u00efve/*.ts',
  ],
  command_pattern: [
    '\\bgit commit\\b', '^pnpm test', '^pnpmx', '^npm', '^npx\\b', '^yarn-x', '^bun_', '^bun ', 'pnpm', '(', ')', '[z-a]', '(?=x)a', '\\1(a)', '(?<n>a)\\k<n>',
    '(a{1000}){10}', '(a+)+', '.*', 'a|', '^', 'e', '/x/y: (', '*', '\\b(cat|git|npm|pnpm|cargo|make|node|ls|rm|cp|sed)\\b', '\u{1f600}+', 'x{2,1}',
  ],
  keyword: ['lock', 'state of the art', 'one two three four five six', 'one two three four five', 'the', 'of the', 'read only', 'x', 'a b', '---', 'caf\u00e9 bar'],
};
const kinds = Object.keys(patterns);
const rules = [
  'Run the tests first.', ' run  THE tests\nfirst. ', 'Run the tests first', 'Never push to main.', 'x', '\u0130stanbul', 'i\u0307stanbul',
  `${'Long rule '.repeat(5)}cut \u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}`, `${'Long rule '.repeat(5)}cut  \u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}`,
];
const paths = ['src/a.ts', 'src/b.ts', 'src/deep/c.ts', 'README.md', 'docs/guide/a.md', 'dist/app.js', '.github/x.yml', 'package.json', 'nai\u0308ve/a.ts'];

const lesson = (more: Obj = {}): Obj => ({ rule: 'A rule.', topics: ['git'], triggers: [], evidence: [], status: 'active', createdAt: '2026-01-01', ...more });
const graphOf = (lessons: Obj, triggers: Obj = {}, topics: Obj = { git: { summary: 'Git.' } }): Obj => ({ version: 2, lessons, topics, triggers });

/** A random graph where ids meet often. `crowd` lessons share their triggers. */
function randomGraph(): Obj {
  const crowd = int(6) === 0;
  const pool = Array.from({ length: 1 + int(crowd ? 4 : 9) }, (_, i) => {
    const kind = pick(kinds);
    return [pick([`t-${i}`, `t-${i}`, String(i), `z${9 - i}`]), { kind, pattern: pick(patterns[kind]!) }] as const;
  });
  const triggerIds = [...pool.map(([id]) => id), ...(int(4) ? [] : ['t-gone'])];
  const shared = [some(2, () => pick(triggerIds)), some(2, () => pick(triggerIds))];
  const ids = Array.from({ length: 1 + int(crowd ? 24 : 7) }, (_, i) => pick([`l-${i}`, `l-${i}`, String(20 - i), `m${i}`]));
  const lessons: Obj = {};
  for (const id of ids) {
    const status = pick(crowd ? ['active', 'active', 'active', 'active', 'deprecated'] : ['active', 'active', 'deprecated', 'superseded', 'superseded']);
    const other = int(status === 'active' ? 8 : 5) < (status === 'active' ? 1 : 4) ? pick([...ids, ...ids, 'gone', id]) : undefined;
    lessons[id] = lesson({
      rule: int(3) ? `${pick(rules)}${crowd || int(2) ? id : ''}` : pick(rules),
      topics: [pick(topicIds), ...some(1, () => pick(topicIds))],
      triggers: crowd ? pick(shared) : some(3, () => pick(triggerIds)),
      status, ...(other === undefined ? {} : { supersededBy: other }), ...(int(6) ? {} : { scope: 'always' }),
    });
  }
  const topics = Object.fromEntries(topicIds.filter(() => int(5)).map((id) => [id, { summary: `About ${id}.` }]));
  return graphOf(lessons, Object.fromEntries(pool), topics);
}
const randomFiles = (): Files | null => {
  if (int(4) === 0) return null;
  const list = (from: string[]): string[] => from.filter(() => int(2));
  const history = int(4) === 0 ? null : {
    tracked: list([...paths, 'kept/file.ts']), deleted: list(['old/gone.ts', 'old/b.ts', 'docs/old/a.md', 'new/file.ts']), renamedAway: list(['moved/x.ts', 'old/moved.ts', 'src/a.ts']),
  };
  return { paths: list(paths), history };
};

const chain = (n: number, last: Obj): Obj =>
  Object.fromEntries(Array.from({ length: n }, (_, i) => [`c${i}`, lesson(i === n - 1 ? last : { rule: `Rule ${i}.`, status: 'superseded', supersededBy: `c${i + 1}` })]));
const crowdOf = (n: number, triggers: string[], more: Obj = {}): Obj => Object.fromEntries(Array.from({ length: n }, (_, i) => [`u${n - i}`, lesson({ rule: `Rule ${i}.`, triggers, ...more })]));
const T = { a: { kind: 'file_glob', pattern: 'src/a.ts' }, b: { kind: 'keyword', pattern: 'lock' } };
const written: Obj[] = [
  graphOf({}), graphOf({ a: lesson() }, {}, {}), graphOf({ a: lesson({ scope: 'always' }) }),
  graphOf(chain(4, {})), graphOf(chain(3, { status: 'superseded', supersededBy: 'c0' })), graphOf(chain(4, { status: 'superseded', supersededBy: 'c2' })),
  graphOf(chain(2, { status: 'superseded', supersededBy: 'c1' })), graphOf(chain(3, { status: 'deprecated' })), graphOf(chain(2, { status: 'superseded', supersededBy: 'gone' })),
  graphOf(chain(3, { status: 'deprecated', supersededBy: 'c0' })),
  graphOf(crowdOf(10, ['a']), T), graphOf(crowdOf(11, ['a']), T), graphOf(crowdOf(5, ['a', 'b']), T), graphOf(crowdOf(6, ['a', 'b']), T),
  graphOf({ ...crowdOf(6, ['b', 'a']), x: lesson({ rule: 'Other.', triggers: ['a', 'b'] }) }, T), graphOf(crowdOf(12, ['a'], { status: 'deprecated' }), T),
  graphOf({ ...crowdOf(6, ['a']), ...Object.fromEntries(Object.entries(crowdOf(7, ['b'])).map(([id, l]) => [`v${id}`, { ...l, rule: `v ${l.rule}` }])) }, T),
  graphOf({ ...crowdOf(6, ['a']), ...Object.fromEntries(Object.entries(crowdOf(6, ['b'])).map(([id, l]) => [`v${id}`, { ...l, rule: `v ${l.rule}` }])) }, T),
  graphOf({ a: lesson({ triggers: ['1', '2', '10'] }) }, { 10: T.a, 2: { kind: 'keyword', pattern: 'src/a.ts' }, 1: T.a, b: T.a }),
  // Broken by hand: a graph in memory need not follow the schema.
  graphOf({ 'Bad Id': lesson() }), graphOf({ a: lesson({ rule: '' }) }), graphOf({ a: lesson({ createdAt: 'soon', topics: [] }) }, { B: T.a }, { 'x y': { summary: '' } }),
  { ...graphOf({ a: lesson() }), version: 9 }, { ...graphOf({ a: lesson() }), version: 1 },
];
const all = [
  ...written.flatMap((graph) => [{ graph, files: null }, { graph, files: { paths, history: null } }]),
  ...Array.from({ length: Math.ceil(cases / 3) }, () => ({ graph: randomGraph(), files: randomFiles() })),
];
const answer = ({ graph, files }: { graph: Obj; files: Files | null }): Obj => {
  const history = files?.history && Object.fromEntries(Object.entries(files.history).map(([k, v]) => [k, new Set(v)]));
  const known = files === null ? undefined : projectFilesOf(files.paths, () => history ?? null);
  const { ok, findings } = validateLessonsGraph(graph, known === undefined ? {} : { knownPaths: known });
  const out: Obj = { graph, files, ok, findings: findings.map((f: Obj) => ({ ...f, message: rename(f.message).toWellFormed() })) };
  if (known === undefined) return out;
  const only = Object.keys(graph.triggers).filter((_, i) => i % 2 === 0);
  const { dead, pending } = fileGlobLiveness(graph, known, only);
  const globs = Object.values<Obj>(graph.triggers).filter((t) => t.kind === 'file_glob').map((t) => t.pattern);
  return { ...out, only, dead: [...dead].sort(), pending: [...pending].sort(), counts: globs.map((g) => [g, fileGlobMatchCount(g, known)]) };
};
save(all.map(answer));
