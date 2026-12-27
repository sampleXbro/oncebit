// Writes conflict.json: what the merge driver, `lessons resolve` and the graph check of the host make of
// many conflicts. See host.mjs for the usage.
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, dirname, join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { doMergeDriver } = await load('cli/commands/lessons-merge-driver-handler');
const { doResolve } = await load('cli/commands/lessons-resolve-handler');
const { renderResolve } = await load('cli/renderers/lessons-render-resolve');
const { lessonsGraphProblem } = await load('lessons/graph-problem');
const { serializeGraph } = await load('lessons/graph-store');
const { logger } = await load('utils/output/logger');

type Lesson = Record<string, unknown> & { topics: string[]; triggers: string[]; evidence: string[] };
type Graph = { version: number; lessons: Record<string, Lesson>; topics: Record<string, unknown>; triggers: Record<string, unknown> };
/** The texts of the common ancestor, our side and the other side; `null` without a file. */
type Sides = [string | null, string | null, string | null];

const GRAPH = '.agentsmesh/lessons/lessons.json';
const STYLES = ['merge', 'diff3', 'zdiff3'];
const folder = mkdtempSync(join(tmpdir(), 'oncebit-golden-'));
const repo = join(folder, 'repo');
const file = join(repo, GRAPH);
// A Git hook names its repository in the environment, and that must never become the one used here.
for (const name of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE', 'GIT_COMMON_DIR']) delete process.env[name];
process.env.GIT_CONFIG_GLOBAL = join(folder, 'none');
process.env.GIT_CONFIG_NOSYSTEM = '1';
mkdirSync(dirname(file), { recursive: true });

const git = (args: string[], input = ''): string => execFileSync('git', args, { cwd: repo, input, encoding: 'utf8' });
const read = (path: string): string | null => (existsSync(path) ? readFileSync(path, 'utf8') : null);
const write = (path: string, text: string | null): void => (text === null ? rmSync(path, { force: true }) : writeFileSync(path, text));

/** Every text once; the cases name them by number. */
const texts = new Map<string, number>();
const id = (text: string | null | undefined): number | null => {
  if (text === null || text === undefined) return null;
  if (!texts.has(text)) texts.set(text, texts.size);
  return texts.get(text)!;
};
/** The words of Git after this differ from version to version. */
const message = (text: string | undefined): number | null => id(text && rename(text).replace(/(could not read merge stage \d: ).*/s, '$1'));

const printed: string[] = [];
for (const kind of ['info', 'success', 'warn', 'error']) logger[kind] = (text: string) => printed.push(`${kind} ${rename(text)}`);
const lines = (): (number | null)[] => printed.splice(0).map(id);

// ---- The merge driver. ----

const drive = (name: string, sides: Sides): unknown => {
  const paths = ['base', 'ours', 'theirs'].map((side) => join(folder, side));
  paths.forEach((path, i) => write(path, sides[i]!));
  const result = doMergeDriver(paths, repo);
  return { name, sides: sides.map(id), exit: result.exitCode, data: id(JSON.stringify(result.data)), warnings: lines(), error: message(result.error), file: id(read(paths[1]!)) };
};

// ---- A repository in the middle of an operation, or a folder without Git. ----

const objects = new Map<string, string>();
const object = (text: string): string => {
  if (!objects.has(text)) objects.set(text, git(['hash-object', '-w', '--stdin'], text).trim());
  return objects.get(text)!;
};

type State = { name: string; stages: Sides | null; file: string | null; marks?: string[]; outside?: boolean; lost?: boolean };

const settle = async (): Promise<unknown> => {
  const problem = lessonsGraphProblem(repo);
  const result = await doResolve(repo);
  if (result.exitCode === 0) renderResolve(result.data);
  return [problem && `${problem.kind} ${rename(problem.message)}`, result.exitCode, JSON.stringify(result.data), result.error].map((text, i) => (i === 1 ? text : message(text)))
    .concat([lines(), id(read(file))]);
};

const state = async ({ name, stages, file: text, marks = [], outside, lost }: State): Promise<unknown> => {
  if (outside) rmSync(join(repo, '.git'), { recursive: true, force: true });
  else if (!existsSync(join(repo, '.git'))) {
    git(['init', '-q']);
    objects.clear();
  }
  if (!outside) {
    const missing = '1'.repeat(40);
    const entries = (stages ?? []).flatMap((side, i) => (side === null ? [] : [`100644 ${lost ? missing : object(side)} ${i + 1}\t${GRAPH}`]));
    git(['update-index', '--index-info'], [`0 ${'0'.repeat(40)}\t${GRAPH}`, ...entries, ''].join('\n'));
    marks.forEach((mark) => writeFileSync(join(repo, '.git', mark), ''));
  }
  write(file, text);
  const input = { name, stages: stages && stages.map(id), file: id(text), marks, outside, lost };
  const runs = [await settle()];
  // The second run finds what the first one left.
  if (marks.length > 0) runs.push(await settle());
  marks.forEach((mark) => rmSync(join(repo, '.git', mark)));
  return { ...input, runs };
};

/** Not every Git on PATH may know the newest markers. */
const mergeTool = process.env.PATH!.split(delimiter).map((dir) => join(dir, 'git')).find((path) => {
  const same = join(folder, 'same');
  writeFileSync(same, '');
  return spawnSync(path, ['merge-file', '-p', '--zdiff3', same, same, same]).status === 0;
});
if (!mergeTool) throw new Error('zdiff3 markers need Git 2.35 or newer on PATH');

/** What a line merge leaves in the file, with the markers of one style. */
const marked = (sides: Sides, style: string): string => {
  const paths = ['base', 'ours', 'theirs'].map((side) => join(folder, side));
  paths.forEach((path, i) => write(path, sides[i] ?? ''));
  const [base, ours, theirs] = paths;
  const args = ['merge-file', '-p', ...(style === 'merge' ? [] : [`--${style}`]), '-L', 'HEAD', '-L', 'base', '-L', 'feature', ours!, base!, theirs!];
  try {
    return execFileSync(mergeTool, args, { encoding: 'utf8' });
  } catch (e) {
    // The exit code is the number of conflicts.
    const { status, stdout } = e as { status: number; stdout: string };
    if (status < 1 || status > 127) throw e;
    return stdout;
  }
};

// ---- Named cases. ----

const lesson = (rule: string, over = {}): Lesson => ({ rule, topics: ['t'], triggers: [], evidence: [], status: 'active', createdAt: '2026-06-01', ...over });
const glob = (pattern: string) => ({ kind: 'file_glob', pattern });
const graph = (lessons: Record<string, Lesson>, over = {}): string => serializeGraph({ version: 2, lessons, topics: { t: { summary: 'T.' } }, triggers: {}, ...over });
const l0 = lesson('Base.');
const two = { l0, l1: lesson('Second.') };
const triggers = { g0: glob('src/a.ts'), g1: glob('src/b.ts') };
const l2 = (over = {}): string => graph({ l0: lesson('Base.', { triggers: ['g0'], ...over }), l1: two.l1 }, { triggers });
const captures: Sides = [graph({ l0 }), graph({ a: lesson('Ours A.'), l0 }), graph({ b: lesson('Theirs B.'), l0 })];

const named: Record<string, Sides> = {
  'both add': captures,
  'both add the first one': ['', graph({ a: lesson('Ours A.') }), graph({ b: lesson('Theirs B.') })],
  'both edit other fields': [l2(), l2({ evidence: ['ev1'] }), l2({ rule: 'Reworded.' })],
  'both edit one field': [l2(), l2({ rationale: 'Ours why.', rule: 'Ours text.' }), l2({ rationale: 'Theirs why.' })],
  'one edits, one retires': [l2(), l2({ evidence: ['ev1'], triggers: ['g0', 'g1'] }), l2({ status: 'superseded', supersededBy: 'l1' })],
  'both retire': [l2(), l2({ status: 'deprecated' }), l2({ status: 'superseded', supersededBy: 'l1' })],
  'one edits, one deletes': [l2(), l2({ evidence: ['ev1'] }), graph({ l1: two.l1 }, { triggers: { g1: triggers.g1 } })],
  'one adds, one deletes': [l2(), graph({ a: lesson('Ours A.'), ...two }, { triggers }), graph({ l1: two.l1 }, { triggers: { g1: triggers.g1 } })],
  'both delete': [l2(), graph({ l1: two.l1 }, { triggers }), graph({ l1: lesson('Second, new.') })],
  'one id for two rules': [graph({ l0 }), graph({ l0, x: lesson('Ours rule.') }), graph({ l0, x: lesson('Theirs rule.') })],
  'one rule with two ids': [graph({ l0 }), graph({ a: lesson('Same rule.'), l0 }), graph({ b: lesson('Same rule.'), l0 })],
  'each retires for the other': [graph(two), graph({ ...two, l0: { ...l0, status: 'superseded', supersededBy: 'l1' } }), graph({ ...two, l1: { ...two.l1, status: 'superseded', supersededBy: 'l0' } })],
  'the same change': [graph({ l0 }), captures[1], captures[1]],
  'only the other side': [graph({ l0 }), graph({ l0 }), captures[2]],
  'one old schema': [graph({ l0 }, { version: 1 }), graph({ a: lesson('Ours A.'), l0 }, { version: 1 }), captures[2]],
  'an error from before': [
    graph({ l0: lesson('Base.', { triggers: ['bad'] }) }, { triggers: { bad: { kind: 'command_pattern', pattern: 'git(?=\\s)' } } }),
    graph({ a: lesson('Ours A.'), l0: lesson('Base.', { triggers: ['bad'] }) }, { triggers: { bad: { kind: 'command_pattern', pattern: 'git(?=\\s)' } } }),
    graph({ b: lesson('Theirs B.'), l0: lesson('Base.', { triggers: ['bad'] }) }, { triggers: { bad: { kind: 'command_pattern', pattern: 'git(?=\\s)' } } }),
  ],
  'byte-order marks': captures.map((text) => `\uFEFF${text}`) as Sides,
  'Windows line ends': captures.map((text) => text!.replaceAll('\n', '\r\n')) as Sides,
};

const [base, ours, theirs] = captures as [string, string, string];
const broken = theirs.replace('"version": 2\n', '"version": 2,\n');
const newer = theirs.replace('"version": 2', '"version": 7');
const unreadable: Record<string, Sides> = {
  'no file of ours': [base, null, theirs],
  'no file of theirs': [base, ours, null],
  'an empty file of theirs': [base, ours, ''],
  'theirs is not JSON': [base, ours, broken],
  'ours is not JSON': [base, 'our side is not json\n', theirs],
  'nobody is JSON': [base, 'ours', 'theirs'],
  'theirs is no graph': [base, ours, '{\n  "version": 2,\n  "lessons": "x"\n}\n'],
  'theirs is a list': [base, ours, '[]\n'],
  'theirs is newer': [base, ours, newer],
  'ours is newer': [base, ours.replace('"version": 2', '"version": 2.5'), theirs],
  'no base': [null, ours, theirs],
  'a blank base': [' \n\uFEFF', ours, theirs],
  'a base that is not JSON': ['{ not json\n', ours, theirs],
  'a base that is no graph': ['{"version":2}', ours, theirs],
  'a newer base': [base.replace('"version": 2', '"version": 9'), ours, theirs],
};
const drives = [...Object.entries(named), ...Object.entries(unreadable)].map(([name, sides]) => drive(name, sides));
drives.push(...Object.entries(named).slice(0, 12).map(([name, [b, o, t]]) => drive(`${name}, turned`, [b, t, o])));

const states: unknown[] = [];
const merging = { marks: ['MERGE_HEAD'] };
for (const [i, [name, sides]] of Object.entries(named).entries()) {
  states.push(await state({ name: `${name}: no driver`, stages: sides, file: sides[1], ...merging }));
  for (const style of ['merge', STYLES[1 + (i % 2)]!]) states.push(await state({ name: `${name}: ${style} markers only`, stages: null, file: marked(sides, style) }));
}
for (const [name, sides] of Object.entries(unreadable)) {
  states.push(await state({ name: `${name}: no driver`, stages: sides, file: sides[1], ...merging }));
  states.push(await state({ name: `${name}: diff3 markers`, stages: sides, file: marked(sides, 'diff3'), ...merging }));
}
const union = serializeGraph({ ...JSON.parse(ours), lessons: { ...JSON.parse(ours).lessons, ...JSON.parse(theirs).lessons } });
const repaired = union.replace('"Theirs B."', '"Theirs B, my wording."');
const both = marked(captures, 'merge');
const odd: State[] = [
  { name: 'markers corrected in the file', stages: [base, ours, broken], file: both, ...merging },
  { name: 'markers of a newer side', stages: [base, ours, newer], file: both, ...merging },
  { name: 'half a marker block', stages: null, file: both.slice(0, both.indexOf('>>>>>>>')) },
  { name: 'half a marker block beside good stages', stages: captures, file: both.slice(0, both.indexOf('>>>>>>>')), ...merging },
  { name: 'half a marker block beside bad stages', stages: [base, ours, broken], file: both.slice(0, both.indexOf('>>>>>>>')), ...merging },
  { name: 'markers around broken text', stages: null, file: marked([base, ours, broken], 'merge') },
  { name: 'markers around a newer side', stages: null, file: marked([base, ours, newer], 'merge') },
  { name: 'corrected since', stages: captures, file: repaired, ...merging },
  { name: 'the union in one line', stages: captures, file: JSON.stringify(JSON.parse(union)), ...merging },
  { name: 'the union with a byte-order mark', stages: captures, file: `\uFEFF${union}`, ...merging },
  { name: 'our side in one line', stages: captures, file: JSON.stringify(JSON.parse(ours)), ...merging },
  { name: 'the other side', stages: captures, file: theirs, ...merging },
  { name: 'a new lesson on our side', stages: captures, file: graph({ ...JSON.parse(ours).lessons, c: lesson('New C.') }), ...merging },
  { name: 'a new lesson on the union', stages: captures, file: graph({ ...JSON.parse(union).lessons, c: lesson('New C.') }), ...merging },
  { name: 'an empty file', stages: captures, file: '', ...merging },
  { name: 'half a file', stages: captures, file: '{ half a file', ...merging },
  { name: 'no file', stages: captures, file: null, ...merging },
  { name: 'corrected by hand beside a bad stage', stages: [base, ours, broken], file: union, ...merging },
  { name: 'the bad text beside a bad stage', stages: [base, ours, broken], file: broken, ...merging },
  { name: 'the other side beside a bad stage of ours', stages: [base, 'our side is not json\n', theirs], file: theirs, ...merging },
  { name: 'an object that Git lost', stages: captures, file: ours, lost: true, ...merging },
  { name: 'nothing to resolve', stages: null, file: ours },
  { name: 'no graph', stages: null, file: null },
  { name: 'not JSON and no conflict', stages: null, file: '{ nope' },
  { name: 'ours only', stages: [null, ours, null], file: ours },
  { name: 'theirs only', stages: [null, null, theirs], file: null },
  { name: 'base only', stages: [base, null, null], file: null },
  ...[[], ['MERGE_HEAD'], ['CHERRY_PICK_HEAD'], ['REVERT_HEAD'], ['rebase-merge'], ['rebase-apply', 'CHERRY_PICK_HEAD']].map((marks) => ({ name: `during ${marks}`, stages: captures, file: ours, marks })),
  { name: 'markers without Git', stages: null, file: marked(captures, 'diff3'), outside: true },
  { name: 'markers without Git or base', stages: null, file: both, outside: true },
  { name: 'nothing without Git', stages: null, file: ours, outside: true },
];
for (const one of odd) states.push(await state(one));

// ---- Random cases: both sides change one graph in several ways. ----

const { int, pick } = random(11);
const ids = ['a', 'b', 'c', 'd'];
const rules = ['Run the tests.', 'Run  the tests', 'Never push.', 'Pin it.', 'Ask first.', 'É “x” \\ "y"', 'Two\nlines.'];
const nodes = { topics: ['t', 'u', 'v'], triggers: ['g0', 'g1', 'k0'] };
const some = (list: string[], max: number): string[] => [...new Set(Array.from({ length: int(max + 1) }, () => pick(list)))];
const trigger = () => pick([glob('src/a.ts'), glob('src/b.ts'), glob('**/*.md'), { kind: 'command_pattern', pattern: pick(['\\bgit commit\\b', 'git(?=x)']) }, { kind: 'keyword', pattern: 'release notes' }]);

const steps: ((g: Graph) => void)[] = [
  (g) => (g.lessons[pick(ids)] ??= lesson(pick(rules), { topics: ['t'], triggers: some(Object.keys(g.triggers), 2) })),
  (g) => edit(g, (l) => (l.rule = pick(rules))),
  (g) => edit(g, (l) => (l.rationale = pick(['Why.', 'Since then.']))),
  (g) => edit(g, (l) => (l.evidence = [...new Set([...l.evidence, `ev${int(3)}`])])),
  (g) => edit(g, (l) => (l.triggers = some(Object.keys(g.triggers), 2))),
  (g) => edit(g, (l) => (l.status = 'deprecated')),
  (g) => edit(g, (l, by) => Object.assign(l, { status: 'superseded', supersededBy: by })),
  (g) => void delete g.lessons[pick(ids)],
  (g) => (g.topics[pick(nodes.topics)] = { summary: pick(['T.', 'Other.']) }),
  (g) => (g.triggers[pick(nodes.triggers)] = trigger()),
  (g) => void delete g.triggers[pick(nodes.triggers)],
];
const edit = (g: Graph, change: (l: Lesson, other: string) => void): void => {
  const present = Object.keys(g.lessons);
  if (present.length > 0) change(g.lessons[pick(present)]!, pick(present));
};
const changed = (from: Graph, count: number): Graph => {
  const next = structuredClone(from);
  for (let i = 0; i < count; i += 1) pick(steps)(next);
  return next;
};
/** A side that was damaged, once in a while. */
const damaged = (text: string): string => (int(12) === 0 ? pick([text.slice(0, -20), text.replace('"version": 2', '"version": 3'), text.replace('"t"', '7'), '']) : text);

for (let i = 0; i < Math.ceil(cases / 15); i += 1) {
  const root = changed({ version: 2, lessons: {}, topics: { t: { summary: 'T.' } }, triggers: { g0: glob('src/a.ts') } }, 6);
  const sides = [root, changed(root, 1 + int(3)), changed(root, 1 + int(3))].map((g) => damaged(serializeGraph(g))) as Sides;
  drives.push(drive(`random ${i}`, sides));
  const marks = [pick(['MERGE_HEAD', 'rebase-merge', 'CHERRY_PICK_HEAD'])];
  states.push(await state({ name: `random ${i}: a side`, stages: sides, file: sides[int(3)]!, marks }));
  states.push(await state({ name: `random ${i}: markers`, stages: int(2) === 0 ? sides : null, file: marked(sides, pick(STYLES)), marks: [] }));
}

rmSync(folder, { recursive: true, force: true });
save({ texts: [...texts.keys()], drives, states });
