// Writes graph.json: schema issues, serialized text and paths as the host gives them.
import { posix } from 'node:path';
import { load, save } from './host.mjs';

const { LessonsGraphSchema } = await load('lessons/graph-schema');
const { serializeGraph, stableStringify } = await load('lessons/graph-store');

type Obj = Record<string, any>;
const base = (): Obj => ({
  version: 2,
  lessons: {
    b: { rule: 'Second \u2028 "quoted" \\ rule\n', topics: ['t'], triggers: ['g', 'k'], evidence: ['x'], status: 'active', createdAt: '2026-01-01' },
    a: { createdAt: '2026-01-01T10:00:00.5Z', scope: 'always', rule: 'é😀', topics: ['t'], triggers: [], evidence: [], status: 'superseded', supersededBy: 'b', rationale: 'why' },
    '10': { rule: 'ten', topics: ['t'], triggers: [], evidence: [], status: 'deprecated', createdAt: '2026-01-01T10:00:00' },
    '2': { rule: 'two', topics: ['t'], triggers: [], evidence: [], status: 'active', createdAt: '2026-01-01T10:00:00Z' },
  },
  topics: { z: { summary: 'z' }, t: { summary: 's' } },
  triggers: { k: { kind: 'keyword', pattern: 'w' }, g: { pattern: 'x', kind: 'file_glob' }, c: { kind: 'command_pattern', pattern: '^a' } },
});
const bad = [null, 5, true, '', 'Bad Id', 'x y', [], [3], ['A B', 'ok'], {}, { a: 1 }, 'always', '2026-1-1', '2026-01-01T10:00', 'ACTIVE'];
const paths = ['version', 'lessons', 'topics', 'triggers', 'extra', 'lessons.b', 'lessons.Bad Id', 'lessons.__x', 'topics.t', 'topics.t.summary', 'topics.t.more', 'triggers.g', 'triggers.g.kind', 'triggers.g.pattern', 'triggers.g.zz', ...['rule', 'rationale', 'topics', 'triggers', 'evidence', 'status', 'supersededBy', 'createdAt', 'scope', 'extra', 'more'].map((f) => `lessons.b.${f}`)];
// An edit is [path, value]; without a value it removes the field.
type Edit = [string, unknown?];
const apply = (graph: Obj, [path, value]: Edit): Obj => {
  const keys = path.split('.');
  const last = keys.pop()!;
  const owner = keys.reduce((o, k) => (typeof o[k] === 'object' && o[k] !== null ? o[k] : (o[k] = {})), graph);
  if (value === undefined) delete owner[last]; else owner[last] = value;
  return graph;
};
const edits: Edit[][] = [[], [['version', 1]]];
for (const path of paths) for (const value of [undefined, ...bad]) edits.push([value === undefined ? [path] : [path, value]]);
for (let i = 0; i < 40; i++) edits.push([[paths[(i * 7) % paths.length]!, bad[i % bad.length]], [paths[(i * 11 + 3) % paths.length]!, bad[(i * 5) % bad.length]], [paths[(i * 13 + 5) % paths.length]!]]);

const answer = (value: unknown): Obj => {
  const read = LessonsGraphSchema.safeParse(value);
  if (!read.success) return { issues: read.error.issues.map((i: { path: PropertyKey[]; message: string }) => `${i.path.join('.')}: ${i.message}`) };
  return { read: JSON.stringify(read.data), text: serializeGraph(read.data), stable: stableStringify(read.data) };
};
const values = [null, [], 'x', 1, true, {}].map((value) => ({ value, ...answer(value) }));
const schema = edits.map((list) => ({ edits: list, ...answer(list.reduce(apply, base())) }));

const names = ['', '.', '..', '/', '//', './', '../', 'a', 'a/', '/a', '/a/b', '/a/b/', 'a/b/../c', '../a', '../../a/./b', '/..', '/../a', 'a//b', './a', '/a/../../b', '/a/bc', '/a/b/c/d', 'a/..', 'a/../..', '/x/y/../a.ts', '.hidden', 'a.b/c.d.e'];
const abs = names.filter((n) => n.startsWith('/'));
const pathCases = {
  normalize: names.map((n) => [n, posix.normalize(n)]),
  dirname: names.map((n) => [n, posix.dirname(n)]),
  basename: names.map((n) => [n, posix.basename(n)]),
  join: names.flatMap((a) => names.map((b) => [a, b, posix.join(a, b)])),
  resolve: abs.flatMap((a) => names.map((b) => [a, b, posix.resolve(a, b)])),
  relative: abs.flatMap((a) => abs.map((b) => [a, b, posix.relative(a, b)])),
};
save({ base: base(), values, schema, paths: pathCases });
