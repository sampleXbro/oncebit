// Writes union.json: what AgentsMesh makes of the base, our and their version of a graph.
// Usage: cd AGENTSMESH && CASES=30 SEED=3 node_modules/.bin/tsx union.mts OUT
import { casesOr, load, random, rename, save } from './host.mjs';

const { stableStringify } = await load('lessons/graph-store');
const { describeUnreadableBase, describeUnreadableSide, missesMergeResult, unionGraphTexts } = await load('lessons/merge-sides');

const GRAPH = '.agentsmesh/lessons/lessons.json';
type Obj = Record<string, any>;
type Text = string | null;
const { int, pick } = random(Number(process.env.SEED ?? 3));

const lesson = (rule: string, more: Obj = {}): Obj => ({ rule, topics: ['t'], triggers: [], evidence: [], status: 'active', createdAt: '2026-06-01', ...more });
const glob = (pattern: string): Obj => ({ kind: 'file_glob', pattern });
const globs = { a: glob('src/a.ts'), b: glob('src/b.ts'), x: glob('src/x.ts'), y: glob('src/y.ts') };
const graph = (lessons: Obj, more: Obj = {}): Obj => {
  const used = Object.values(lessons).flatMap((l) => l.triggers);
  const triggers = Object.fromEntries(Object.entries(globs).filter(([id]) => used.includes(id)));
  return { version: 2, lessons, topics: { t: { summary: 'T.' } }, triggers, ...more };
};
const by = (id: string): Obj => ({ status: 'superseded', supersededBy: id });

const written: [Obj, Obj, Obj][] = [
  [graph({}), graph({ a: lesson('A.') }), graph({ c: lesson('C.') })],
  [graph({}), graph({ a: lesson('A.') }), graph({ a: lesson('A.') })],
  [graph({ a: lesson('A.'), b: lesson('B.') }), graph({ a: lesson('A.'), b: lesson('B.') }), graph({ a: lesson('A.') })],
  // The same lesson on both sides, one field at a time.
  ...[
    [{}, { status: 'deprecated' }, { triggers: ['y'] }], [{}, { evidence: ['zzz'] }, { evidence: ['aaa'] }], [{ topics: ['t', 'u'] }, { topics: ['t'] }, { topics: ['u'] }],
    [{ triggers: ['a', 'b'] }, { triggers: ['a'] }, { triggers: ['a', 'b', 'y'] }], [{ rationale: 'Why.' }, {}, { rationale: 'Why.', evidence: ['e'] }],
    [{}, { rationale: 'ab' }, { rationale: 'ab c' }], [{}, { rationale: 'a"b' }, { rationale: 'a\nb' }], [{}, { rationale: '\u{1f600}' }, { rationale: '\uffee' }],
    [{}, { createdAt: '2026-07-02' }, { createdAt: '2026-07-01T00:00:00Z' }], [{ scope: 'always' }, {}, { scope: 'always', evidence: ['e'] }], [{}, { scope: 'always' }, { evidence: ['e'] }],
    [by('m'), by('k'), { ...by('m'), evidence: ['e'] }], [by('m'), { ...by('m'), evidence: ['e'] }, by('k')], [{}, by('k'), { status: 'deprecated' }], [{}, by('k'), by('m')], [by('k'), by('m'), { status: 'active' }], [by('k'), { ...by('k'), evidence: ['e'] }, { status: 'deprecated', evidence: ['f'] }],
  ].map((edits) => edits.map((edit) => graph({ l: lesson('L.', edit), k: lesson('K.'), m: lesson('M.') }, { topics: { t: { summary: 'T.' }, u: { summary: 'U.' } } })) as [Obj, Obj, Obj]),
  // One id for two rules: the next free id, and the lessons that point to it follow.
  [graph({}), graph({ k: lesson('Rule A.') }), graph({ k: lesson('Rule B.') })],
  [graph({}), graph({ k: lesson('Rule A.'), 'k-2': lesson('Rule C.') }), graph({ k: lesson('Rule B.'), old: lesson('Old.', by('k')) })],
  [graph({}), graph({ k: lesson('Rule A.'), old: lesson('Old.', by('k')) }), graph({ k: lesson('Rule B.') })],
  [graph({ k: lesson('Rule A.') }), graph({ k: lesson('Rule A.') }), graph({ k: lesson('Rule A, reworded.') })],
  [graph({ k: lesson('Rule A.') }), graph({ k: lesson('Rule B.') }), graph({ k: lesson('Rule C.') })],
  [graph({}), graph({ k: lesson(' rule  A. ') }), graph({ k: lesson('Rule A.', { evidence: ['y'] }) })],
  [graph({}), graph({ 5: lesson('Five.'), 3: lesson('Three.') }), graph({ 5: lesson('Other five.'), 4: lesson('Four.') })],
  // `lessons merge` on one side, new triggers for the retired lesson on the other.
  [graph({ a: lesson('Loser.', { triggers: ['a'] }), b: lesson('Keeper.', { triggers: ['b'] }) }), graph({ a: lesson('Loser.', { triggers: ['a'], ...by('b') }), b: lesson('Keeper.', { triggers: ['b', 'a'] }) }), graph({ a: lesson('Loser.', { triggers: ['a', 'y'], topics: ['t', 'u'], evidence: ['e'] }), b: lesson('Keeper.', { triggers: ['b'] }) })],
  // Only what a side added to a lesson that is active there moves, and only when the other side replaced it.
  ...[[by('b'), { triggers: ['a', 'y'] }], [{ ...by('b'), status: 'deprecated' }, { triggers: ['a', 'y'] }], [{ ...by('b'), evidence: ['e'] }, { ...by('b'), evidence: ['f'] }]].map((edits) => (
    [{}, ...edits].map((edit) => graph({ a: lesson('Old.', { triggers: ['a'], ...edit }), b: lesson('New.') }))) as [Obj, Obj, Obj]),
  [graph({}), graph({ l: lesson('L.', { scope: 'always' }) }), graph({ l: lesson('L.', { evidence: ['e'] }) })],
  // Deleted nodes: gone, still used, and changed on the other side.
  ...[[{}, {}], [{ m: lesson('M.', { triggers: ['b'], topics: ['old'] }) }, {}], [{}, { b: glob('src/b2.ts') }]].map(([more, changed]) => {
    const nodes = { topics: { t: { summary: 'T.' }, old: { summary: 'Old.' } }, triggers: { a: globs.a, b: globs.b } };
    return [graph({ l: lesson('L.', { triggers: ['a', 'b'] }) }, nodes), graph({ l: lesson('L.', { triggers: ['a'] }) }, { triggers: { a: globs.a } }), graph({ l: lesson('L.', { triggers: ['a', 'b'] }), ...more }, { ...nodes, triggers: { ...nodes.triggers, ...changed } })] as [Obj, Obj, Obj];
  }),
  ...[['T one.', 'T two.'], ['ab', 'ab c']].map(([ours, theirs]) => [graph({}), graph({}, { topics: { t: { summary: ours } } }), graph({}, { topics: { t: { summary: theirs } } })] as [Obj, Obj, Obj]),
  [graph({}, { triggers: {} }), graph({}, { triggers: { a: glob('z') } }), graph({}, { triggers: { a: { kind: 'keyword', pattern: 'a' } } })],
  // An error that only the combination has.
  [graph({ a: lesson('A.'), b: lesson('B.') }), graph({ a: lesson('A.', by('b')), b: lesson('B.') }), graph({ a: lesson('A.'), b: lesson('B.', { status: 'deprecated' }) })],
  [graph({}), graph({ a: lesson('Same.') }), graph({ b: lesson('same.') })],
];

const ids = ['a', 'b', 'k', 'k-2', '7', '12'];
const pools: Record<string, unknown[]> = {
  rule: ['Rule A.', 'rule  a.', 'Rule B.', 'Rule "C"\n', '\u{1f600} E.'], rationale: [undefined, undefined, 'Why.', 'Why', 'Why so.'], createdAt: ['2026-06-01', '2026-06-01T10:00:00Z', '2026-05-30'],
  scope: [undefined, undefined, 'always'], supersededBy: [undefined, ...ids, 'gone'], topics: ['t', 'u', '0'], triggers: ['x', 'y', 'z', '3'], evidence: ['e1', 'e2', 'e 3', '\uffee'],
  status: ['active', 'active', 'deprecated', 'superseded', 'superseded'], summary: ['One.', 'Two.', 'One'], kind: ['file_glob', 'keyword', 'command_pattern'], pattern: ['src/a.ts', 'lock', '^git'],
};
const some = (field: string, max: number): unknown[] => [...new Set(Array.from({ length: int(max + 1) }, () => pick(pools[field]!)))];
const lists = ['topics', 'triggers', 'evidence'];
const newLesson = (): Obj => lesson(pick(pools.rule!) as string, { topics: [pick(pools.topics!)], triggers: some('triggers', 2), evidence: some('evidence', 2) });
const node = (part: string): Obj => (part === 'topics' ? { summary: pick(pools.summary!) } : { kind: pick(pools.kind!), pattern: pick(pools.pattern!) });

function editLesson(l: Obj): void {
  const field = pick([...lists, ...lists, 'status', 'status', 'rule', 'rationale', 'createdAt', 'scope']);
  if (lists.includes(field)) l[field] = int(2) ? [...new Set([...l[field], pick(pools[field]!)])] : l[field].length > 1 || field !== 'topics' ? l[field].filter((_: unknown, i: number) => i !== int(l[field].length)) : l[field];
  else l[field] = pick(pools[field]!);
  if (field === 'status') l.supersededBy = l.status === 'superseded' ? pick(pools.supersededBy!) : undefined;
}
/** The graph after some work on a branch. */
function branch(from: Obj): Obj {
  const g = structuredClone(from);
  if (int(5) === 0) g.version = pick([1, 2]);
  for (let edits = int(6); edits > 0; edits--) {
    const known = Object.keys(g.lessons);
    const what = int(10);
    if (what < 5 && known.length > 0) editLesson(g.lessons[pick(known)]);
    else if (what === 5 && known.length > 0) delete g.lessons[pick(known)];
    else if (what < 8) g.lessons[pick(ids)] = newLesson();
    else {
      const part = pick(['topics', 'triggers']);
      const id = pick(pools[part]!) as string;
      if (int(2)) delete g[part][id]; else g[part][id] = node(part);
    }
  }
  return g;
}
const triples = Array.from({ length: casesOr(22) }, (): [Obj, Obj, Obj] => {
  const nodes = (part: string): Obj => Object.fromEntries(some(part, 4).map((id) => [id, node(part)]));
  const start = { version: pick([1, 2, 2]), lessons: {} as Obj, topics: nodes('topics'), triggers: nodes('triggers') };
  for (const id of ids.filter(() => int(3) === 0)) start.lessons[id] = newLesson();
  const base = branch(start);
  return [base, branch(base), branch(base)];
});

const good = JSON.stringify(graph({ a: lesson('A.') }));
const other = JSON.stringify(graph({ b: lesson('B.') }));
const odd: Text[] = [null, '', '  \n', '\ufeff', `\ufeff${good}`, '{ nope', '{"version":7}', '{"version":2.5,"lessons":{}}', '{"version":"9"}', '[]', 'null', '5', '{}', '{"version":2,"lessons":"x","topics":{},"triggers":{}}', JSON.stringify(graph({ a: lesson('') }))];
const texts: [Text, Text, Text][] = [
  ...odd.flatMap((text): [Text, Text, Text][] => [[text, good, other], [good, text, other], [good, other, text]]),
  ['', 'bad', 'worse'],
  ...[...written, ...triples].map((three) => three.map((g) => JSON.stringify(g)) as [Text, Text, Text]),
];

/** Files that may stand in the folder after the merge, and whether they miss something of its result. */
function files(union: Obj, ours: Text, theirs: Text): [string, boolean][] {
  const { merged } = union;
  const less = structuredClone(merged);
  delete less.lessons[Object.keys(less.lessons)[0]!];
  const fixed = structuredClone(merged);
  for (const l of Object.values(fixed.lessons) as Obj[]) l.evidence = ['fixed'];
  const turned = { triggers: merged.triggers, topics: merged.topics, lessons: Object.fromEntries(Object.entries(union.sides.ours.lessons).reverse()), version: union.sides.ours.version };
  const found = [merged, less, fixed, { ...union.sides.ours, lessons: turned.lessons }].map((g) => JSON.stringify(g));
  return [...new Set([...found, ...[ours, theirs].filter((text): text is string => text !== null && text.startsWith('{'))])].map((text) => [text, missesMergeResult(union, JSON.parse(text))]);
}

save(texts.map(([base, ours, theirs], i) => {
  const union = unionGraphTexts(base, ours, theirs);
  const input = { base, ours, theirs };
  if (!union.ok) return { ...input, side: union.side, detail: union.detail, newer: union.newerVersion, text: rename(describeUnreadableSide(union, GRAPH)) };
  const { merged, lessonIds, introduced, baseUnreadable } = union;
  return {
    ...input, merged: stableStringify(merged), keys: ['lessons', 'topics', 'triggers'].map((part) => Object.keys(merged[part])), lessonIds, introduced,
    ...(baseUnreadable === undefined ? {} : { baseUnreadable, baseText: rename(describeUnreadableBase(baseUnreadable, GRAPH)) }), ...(i % 4 === 0 ? { files: files(union, ours, theirs) } : {}),
  };
}));
