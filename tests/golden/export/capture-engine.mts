// Writes capture-engine.json: what AgentsMesh does to a graph when lessons are captured, pruned, untriggered and retired.
// A scene runs its steps one after the other on one graph; a refused step changes nothing. In a scene that is `apart`
// each step starts from the first graph.
// Usage: see host.mjs. CASES=30000 SEED=9 makes a wide round for a local check.
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { addLessonInto } = await load('lessons/add');
const { isCaptureRejection } = await load('lessons/capture-rejection');
const { applyPruneToGraph, isEmptyPrunePlan, planPrune } = await load('lessons/prune');
const { settleLineage } = await load('lessons/retire-lineage');
const { untriggerLesson } = await load('lessons/untrigger');
const { serializeGraph } = await load('lessons/graph-store');
const { projectFilesOf } = await load('lessons/project-files');

type Obj = Record<string, any>;
type Triggers = { files?: string[]; commands?: string[]; keywords?: string[] };
type Scene = { about: string; apart?: boolean; graph: Obj; steps: Obj[] };

// ---- The files on disk. A scene names one of these lists by its place.
const numbered = (folder: string, count: number): string[] => Array.from({ length: count }, (_, i) => `${folder}/${i}.ts`);
const disks = [
  {
    paths: ['src/a.ts', 'src/b.ts', 'src/cli/x.ts', 'README.md', ...numbered('src/forty', 40), ...numbered('src/more', 41)],
    history: { tracked: ['src/a.ts', 'src/kept.ts'], deleted: ['old/gone.ts', 'old/a.md'], renamedAway: ['moved/x.ts', 'moved/deep/y.ts'] },
  },
  { paths: ['src/a.ts', 'src/b.ts'], history: null },
];
const onDisk = disks.map(({ paths, history }) => {
  const known = history && Object.fromEntries(Object.entries(history).map(([name, list]) => [name, new Set(list)]));
  return projectFilesOf(paths, () => known);
});

// ---- Running the steps. `<T>` stands for the project folder, which has one folder, `src/cli`.
const root = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-capture-')));
mkdirSync(join(root, 'src/cli'), { recursive: true });
const place = <T,>(value: T): T => JSON.parse(JSON.stringify(value).replaceAll('<T>', root));
const hide = <T,>(value: T): T => JSON.parse(JSON.stringify(value ?? null).replaceAll(root, '<T>'));
/** `files` is the number of a list in `disks`. */
const withFiles = ({ files, ...options }: Obj): Obj => (files === undefined ? options : { ...options, knownPaths: onDisk[files] });

const perform = (graph: Obj, step: Obj): unknown => {
  if (step.add) {
    const { bare, ...options } = withFiles(step.options);
    // Without a project folder a path is saved as it is, and the real folder is another one in each run.
    const { rule, ...input } = bare ? step.add : place(step.add);
    // A long rule is written as its first characters, one letter and how often that follows.
    const text = typeof rule === 'string' ? rule : rule[0] + rule[1].repeat(rule[2]);
    return addLessonInto(graph, { rule: text, ...input, createdAt: '2026-02-02' }, { ...options, ...(bare ? {} : { projectRoot: root }) });
  }
  if (step.prune) {
    const plan = planPrune(graph, withFiles(step.prune));
    applyPruneToGraph(graph, plan);
    return { ...plan, empty: isEmptyPrunePlan(plan) };
  }
  return step.untrigger ? untriggerLesson(graph, ...step.untrigger) : settleLineage(graph, ...step.settle);
};
/** The answer and the graph after a step. `input` tells whether the caller must change what it passed. */
const attempt = (graph: Obj, step: Obj): { want: Obj | null; graph: Obj } => {
  const after = structuredClone(graph);
  try {
    return { want: hide(perform(after, step) as Obj), graph: after };
  } catch (e: any) {
    return { want: hide({ error: rename(e.message), code: e.code, input: isCaptureRejection(e) }), graph };
  }
};
/** The text of the file and the order of the ids in memory. */
const state = (graph: Obj): string => {
  const text = [serializeGraph(graph), ...[graph.lessons, graph.topics, graph.triggers].map(Object.keys)];
  return createHash('sha1').update(JSON.stringify(text)).digest('hex').slice(0, 12);
};
const play = (scene: Scene): Obj => {
  let now = scene.graph;
  const steps = scene.steps.map((step) => {
    const { want, graph } = attempt(scene.apart ? scene.graph : now, step);
    now = graph;
    return { ...step, want, state: state(graph) };
  });
  return { ...scene, steps };
};

// ---- Short forms for the scenes.
const glob = (pattern: string): Obj => ({ kind: 'file_glob', pattern });
const cmd = (pattern: string): Obj => ({ kind: 'command_pattern', pattern });
const kw = (pattern: string): Obj => ({ kind: 'keyword', pattern });
const lesson = (more: Obj = {}): Obj => ({ rule: 'A rule.', topics: ['git'], triggers: [], evidence: [], status: 'active', createdAt: '2026-01-01', ...more });
const replaced = (by: string, more: Obj = {}): Obj => lesson({ status: 'superseded', supersededBy: by, ...more });
const graphOf = (lessons: Obj = {}, triggers: Obj = {}, topics: Obj = { git: { summary: 'Git.' } }): Obj => ({ version: 2, lessons, topics, triggers });
const add = (rule: unknown, triggers: Triggers = {}, more: Obj = {}, options: Obj = {}): Obj =>
  ({ add: { rule, topic: 'git', triggers, ...more }, options });
const prune = (options: Obj = {}): Obj => ({ prune: options });
const untrigger = (lessonId: string, triggerId: string): Obj => ({ untrigger: [lessonId, triggerId] });
const settle = (retired: string, successor: string | null = null): Obj => ({ settle: [retired, successor] });
const scene = (about: string, graph: Obj, ...steps: Obj[]): Scene => ({ about, graph, steps });
const apart = (about: string, graph: Obj, ...steps: Obj[]): Scene => ({ about, apart: true, graph, steps });

const live = { files: ['src/a.ts'] };
const newTopic = { allowNewTopic: true, topicSummary: 'About it.' };
const always = { scope: 'always' };
/** How an old store is brought over: as it is, and without a project folder. */
const old = { allowNoTrigger: true, bare: true };

const captures = [
  scene('first captures', graphOf({}, {}, {}),
    add('Run the tests.', live, { topic: '10' }, { allowNewTopic: true, topicSummary: ' \u00a0Ten.\n' }),
    add('Run the lint.', { commands: ['\\bpnpm lint\\b'] }, { topic: '2' }, newTopic),
    add('Quote paths.', { files: ['src/b.ts', './src/b.ts', 'src\\b.ts', '<T>/src/b.ts'], commands: ['\\bcp\\b', '\\bcp\\b'], keywords: ['paths', 'src/b.ts', 'paths'] }, { topic: '2' }, newTopic),
    add(' \u00a0Keep  the inner spaces.\n', live, { topic: '2' }), add('Keep evidence once.', { keywords: ['proof', 'src/a.ts'] }, { topic: '2', evidence: ['b', 'a', 'b'], rationale: 'Because.' })),
  scene('refused rules and topics', graphOf(),
    ...['', ' \ufeff\n\u2028', ['', 'a', 2001], ['\u{1f600}', 'a', 2000], ['\u{1f600}', 'a', 1999]].map((rule) => add(rule, live)),
    add('', {}, { topic: 'Bad Topic' }), add('No topic, no trigger.', {}, { topic: 'nope' }), add('A rule.', live, { topic: 'nope' }, { topicSummary: 'Not allowed.' }),
    ...['Build', 'CI_Build Steps', '\u65e5\u672c', '', 'git\n', '--\u00c9--', '\u0130x'].map((topic) => add('A rule.', live, { topic }, newTopic)),
    ...[undefined, '', ' \t'].map((topicSummary) => add('A rule.', live, { topic: 'new' }, { allowNewTopic: true, topicSummary })),
    add('A rule.', live, { topic: '-' }, newTopic), add('No trigger.'), add('No trigger.', { files: [], commands: [], keywords: [] })),
  scene('broad commands', graphOf(),
    ...['.*', ' ', '\\w', 'a|'].map((pattern) => add('Broad.', { commands: [pattern] })),
    add('Broad.', { commands: ['\\bgit\\b', '.', '.*'], files: ['..'] }), add('Broad.', { commands: ['.*'] }, always), add('Broad.', { commands: ['.*'] }, {}, old)),
  scene('refused globs', graphOf(),
    ...['..', '/elsewhere/x.ts', '.', '<T>', '<T>/', 'src/cli', './src/cli/', 'src/+(a|b).ts', '**', ' **/* ', '**\\*', '<T>/**/*'].map((file) => add('Glob.', { files: [file] })),
    add('The first bad path wins over a glob for every file.', { files: ['src/a.ts', '**', '../b', 'src/cli'] }),
    add('Every file.', { files: ['src/a.ts', '**'] }, always),
    add('Not quite every file.', { files: ['*', '**/*.*', '!docs/**', '<T>/src/../src//c.ts', ' src/d.ts '] }),
    add('As it is.', { files: ['**', '/abs\\x.ts', './src/a.ts'] }, {}, old)),
  scene('who may have a glob for every file',
    graphOf({ owner: lesson({ rule: 'Owner.', triggers: ['every'] }), other: lesson({ rule: 'Other.', ...always }), sleeper: lesson({ rule: 'Sleeper.', status: 'deprecated', triggers: ['every'] }) }, { every: glob('**/*') }),
    ...['Other.', 'New one.', 'Sleeper.'].map((rule) => add(rule, { files: ['./**/*'] })),
    add('Owner.', { files: ['**/*'], keywords: ['format'] }), add('Owner.', { files: ['**'] }), add('Owner.')),
  scene('dead commands', graphOf({ x: lesson({ rule: 'Has a dead one.', triggers: ['c'] }), y: lesson({ rule: 'Has a glob.', triggers: ['g'] }) }, { c: cmd('(?=x)a'), g: glob('src/a.ts') }),
    add('Mixed.', { files: ['src/b.ts'], commands: ['(?<=a)b', '\\bmake\\b', '[', '(?=x)a'] }),
    add('All dead.', { commands: ['(?<=a)b', '['] }), add('All dead.', { commands: ['(?=x)a'], keywords: ['of the', 'state of the art'] }),
    add('Has a glob.', { commands: ['('] }), add('Has a dead one.', { commands: ['(a)\\1', '(?=x)a'] }), add('Has a dead one.', { keywords: ['of the'] }),
    add('Always.', { commands: ['('] }, always), add('As it is.', { commands: ['(', '(?=x)a'], keywords: ['the'] }, {}, old)),
  scene('dead keywords', graphOf({ x: lesson({ rule: 'Dead word.', triggers: ['k'] }), y: lesson({ rule: 'Has a glob.', triggers: ['g'] }) }, { k: kw('state of the art'), g: glob('src/a.ts') }),
    ...['state of the art', 'the', '---', 'a b', 'read a file'].map((word) => add('A dead word.', { keywords: [word] })),
    add('One word lives.', { keywords: ['the', 'state of the art', 'state art'] }), add('Has a glob.', { keywords: ['state of the art', 'the'] }),
    add('Dead word.', {}, { evidence: ['e'] }), add('Dead word.', { keywords: ['the'] }), add('Dead word.', {}, { evidence: ['e'], ...always }), add('Dead word.', { files: ['src/b.ts'] })),
  scene('repeated captures', graphOf({ seed: lesson({ rule: 'Seed', topics: ['c'], triggers: ['t-a'] }) }, { 't-a': glob('src/a.ts'), 't-b': glob('src/b.ts') }, { c: { summary: 'C.' }, ci: { summary: 'CI.' } }),
    ...([
      [live], [live, { evidence: ['e1'] }], [{ files: ['src/b.ts', 'src/c.ts'] }], [{ keywords: ['seed'] }], [{}, { rationale: 'Why.' }], [{}, { rationale: 'Another.' }], [{}, always], [{}, always],
      [{ files: ['src/b.ts'], commands: ['\\bseed\\b'] }, { topic: 'ci', evidence: ['e1', 'e3', 'e2', 'e3'], rationale: 'Third.' }],
    ] as Array<[Triggers, Obj?]>).map(([triggers, more]) => add('Seed', triggers, { topic: 'c', ...more })),
    add('Seed', {}, { topic: 'new', ...always, evidence: ['e4'] }, newTopic)),
  scene('all changes at once, in a graph of version 1', { ...graphOf({ seed: lesson({ triggers: ['t-a'] }) }, { 't-a': glob('src/a.ts') }), version: 1 },
    add('A rule.', { files: ['src/b.ts'], keywords: ['one'] }, { topic: 'ci', evidence: ['x', 'y'], rationale: 'Why.', ...always }, newTopic)),
  scene('the same rule in other clothes', graphOf({ gone: lesson({ rule: 'Use pnpm', status: 'deprecated' }), a: lesson({ rule: '\u201cPrefer  Small functions.\u201d' }), b: lesson({ rule: "Use 'a' and 'b'" }) }),
    ...['prefer small functions', '  PREFER small\tfunctions !', '"Prefer small functions".', "'prefer small functions;'", '`Prefer small functions`:', 'Prefer small functions?', 'Use pnpm', 'use pnpm.', "'Use 'a' and 'b''", "use 'a' and 'b'.", '...', '"."', '!!']
      .map((rule) => add(rule, live))),
  scene('ids', graphOf({ 'git-taken': lesson({ rule: 'Else.', status: 'deprecated' }), 'git-taken-2': lesson({ rule: 'Other.' }), 'git-gap-2': lesson({ rule: 'Third.' }) }),
    ...['Taken', 'taken?', 'Gap', 'One, two: three; four-five six seven', `${'a'.repeat(19)} ${'b'.repeat(19)} cc`, `${'a'.repeat(19)} ${'b'.repeat(18)} cc dd`, 'x'.repeat(50), '\u0130stanbul caf\u00e9 \u4f60\u597d x1 \u212a2 z3', '\u4f60\u597d', '\u4f60\u597d\uff01', '!!! ??? ...']
      .map((rule) => add(rule, live))),
  scene('trigger records that exist',
    graphOf({ x: lesson({ rule: 'Old words.', triggers: ['t-kw-23f44108'] }) }, { twin: glob('src/a.ts'), 7: glob('src/a.ts'), 't-kw-23f44108': kw('old words'), late: glob('src/a.ts') }),
    add('Twins.', { files: ['src/a.ts'], keywords: ['old words'] }), add('A record with the id of another one.', { keywords: ['w6tl', 'old words', 'w28l5'] }), add('Two new ones with one id.', { commands: ['w1sp3', 'w3b0k'] })),
  scene('too many or too wide triggers', graphOf({ x: lesson({ rule: 'Lost some.', triggers: ['g', ...Array.from({ length: 8 }, (_, i) => `gone-${i}`)] }) }, { g: glob('src/a.ts') }),
    add('Eight.', { files: numbered('src', 8) }), add('Nine.', { files: numbered('src', 9) }), add('Lost some.'), add('Lost some.', { files: [] }, {}, { files: 0 }),
    add('Broad.', { files: ['*', '!x', 'src/**', '**/*.ts', 'a/**/*b', 'a/**/b*', 'src/**/index.ts', 'src/*.ts'] }), add('Odd shapes.', { files: [' * ', ' ** ', '**/ *', '***', 'x**', 'a**/b', ' !x'] }, {}, old),
    add('Words only.', { keywords: ['one two three four five', 'login'] }), add('Long words.', { keywords: ['one two three four five six', 'a b c d e f g', 'Use the HTMLParser form cast of data twice'] }),
    add('Words and a glob.', { files: ['src/a.ts'], keywords: ['login', 'read the docs'] })),
  scene('globs without a file', graphOf(),
    ...[0, 1].flatMap((files) => [
      add(`Gone ${files}.`, { files: ['old/gone.ts', 'src/a.ts', 'moved/*.ts', 'moved/**'], keywords: ['gone'] }, {}, { files }),
      add(`Not there yet ${files}.`, { files: ['src/new.ts', 'old/*.md', 'src/a.ts', 'src/kept.ts', 'lib/**'] }, {}, { files }),
      add(`Both ${files}.`, { files: ['src/later.ts', 'moved/deep/*.ts'] }, {}, { files }),
      add(`Wide ${files}.`, { files: ['src/more/*.ts', 'src/forty/*.ts', 'src/more/**', 'src/more/?.ts', 'src/{more,forty}/*.ts', '!src/a.ts'] }, {}, { files }),
    ]),
    add('Not a safe glob.', { files: ['src/+(a|b)', 'src\\later.ts'] }, {}, { ...old, files: 0 })),
  scene('rules with nearly the same words',
    graphOf({
      a: lesson({ rule: 'aa bb cc' }), b: lesson({ rule: 'kk ll mm nn oo' }), c: lesson({ rule: 'kk ll mm nn pp' }), d: lesson({ rule: 'rr ss tt uu vv', status: 'deprecated' }),
      30: lesson({ rule: 'gg hh ii' }), 4: lesson({ rule: 'gg hh jj' }), e: lesson({ rule: 'the a of it' }), f: lesson({ rule: 'qq q2 q3 q4 q5 q6 q7 q8' }),
    }),
    ...['DD, ee cc bb the AA', 'aa bb cc d1 d2 d3', 'kk ll mm nn', 'gg hh', 'rr ss tt uu', 'to be the one', 'x y z', 'q8 q7 q6 q5 q4', 'nn mm ll kk'].map((rule) => add(rule, live))),
  scene('always-on lessons', graphOf({ x: lesson({ rule: 'Always.', ...always }), y: lesson({ rule: 'Never.' }) }),
    add('For every task.', {}, always), add('Always.'), add('Always.', {}, always), add('Always.', live), add('Never.'), add('Never.', {}, always), add('Never.', {}, {}, old), add('Old and without triggers.', {}, {}, old)),
];

const shared = { big: lesson({ rule: 'Big.', triggers: ['all', 'a', 'b'] }), o1: lesson({ rule: 'One.', triggers: ['all', 'b'] }), o2: lesson({ rule: 'Two.', triggers: ['all'] }) };
const three = { all: glob('src/**'), a: glob('src/a.ts'), b: glob('src/b.ts') };
const nine = ['b-1', '9', 'a', '10', 'c', '2', 'b', 'z', 'a-1'];
const dead = { gone: glob('old/gone.ts'), moved: glob('moved/*.ts'), here: glob('src/a.ts'), later: glob('src/later.ts'), wide: glob('src/**') };
const prunes = [
  scene('nothing to prune', graphOf({}, {}, {}), prune(), prune({ cap: 1, files: 0 })),
  apart('trim', graphOf(shared, three), ...[{ cap: 2 }, { cap: 1 }, { cap: 0 }, { cap: 3 }, { cap: 1, trimOverCap: false }, {}].map(prune)),
  scene('trim more and more', graphOf(shared, three), ...[3, 2, 2, 1, 1].map((cap) => prune({ cap }))),
  scene('the usual cap, equal counts and number-like ids', graphOf({ x: lesson({ triggers: nine }), y: lesson({ triggers: nine.slice(1) }) }, Object.fromEntries(nine.map((id) => [id, glob(`src/${id}.ts`)]))), prune()),
  apart('repeated references', graphOf({ x: lesson({ triggers: ['b', 'a', 'b', 'a'] }), y: lesson({ triggers: ['a', 'gone', 'gone'] }) }, three), ...[1, 2, 3].map((cap) => prune({ cap }))),
  scene('what only retired lessons use', graphOf({
    x: lesson({ topics: ['git', 'gone'], triggers: ['a', 'lost'] }), y: lesson({ status: 'deprecated', topics: ['old'], triggers: ['b', 'a', '10'] }), z: replaced('x', { triggers: ['2', 'b', 'c-1'] }), v: lesson({ ...always }),
  }, { ...three, z: kw('z'), 10: kw('ten'), 2: kw('two'), 'c-1': kw('c1'), c: kw('c') }, { old: { summary: 'Old.' }, git: { summary: 'Git.' }, b: { summary: 'B.' }, 10: { summary: 'Ten.' }, 9: { summary: 'Nine.' }, 'a-b': { summary: 'AB.' } }), prune(), prune()),
  apart('dead globs', graphOf({
    z: lesson({ triggers: ['gone', 'moved'] }), some: lesson({ triggers: ['gone', 'here', 'moved', 'gone'] }), 5: lesson({ triggers: ['moved'] }), only: lesson({ triggers: ['later', 'gone', 'wide'] }),
    past: lesson({ status: 'deprecated', triggers: ['gone', 'here'] }), fine: lesson({ triggers: ['here', 'wide'] }), universal: lesson({ triggers: ['gone'], ...always }),
  }, dead), ...[{ files: 0 }, { files: 1 }, { files: 0, cap: 1 }, { files: 0, cap: 2 }, { files: 0, cap: 2, trimOverCap: false }, {}].map(prune)),
  scene('a dead glob that no lesson can lose', graphOf({ x: lesson({ triggers: ['gone'] }) }, dead), prune({ files: 0 }), prune({ files: 0 })),
];

const detached = [
  scene('untrigger', graphOf({
    a: lesson({ triggers: ['g', 'k', 'lost'] }), b: lesson({ triggers: ['g'] }), past: lesson({ status: 'deprecated', triggers: ['g'] }), twice: lesson({ triggers: ['d', 'd'] }),
    one: lesson({ triggers: ['c'], ...always }), old: replaced('a', { triggers: ['o'] }), none: lesson(),
  }, { g: glob('src/a.ts'), k: kw('k9'), d: kw('dd'), c: cmd('\\bcc\\b'), o: kw('oo') }),
  untrigger('ghost', 'g'), untrigger('b', 'k'), untrigger('none', 'g'), untrigger('b', 'g'), untrigger('a', 'k'), untrigger('a', 'k'), untrigger('a', 'lost'), untrigger('a', 'g'),
  untrigger('twice', 'd'), untrigger('one', 'c'), untrigger('old', 'o'), untrigger('past', 'g')),
];
const chain = { x: replaced('a'), a: replaced('b'), y: replaced('b'), 3: replaced('x'), b: lesson(), c: lesson(), far: replaced('c'), past: lesson({ status: 'deprecated', supersededBy: 'b' }), odd: lesson({ supersededBy: 'b' }) };
const circle = { p: replaced('q'), q: replaced('r'), r: replaced('p'), s: replaced('r'), self: replaced('self'), t: replaced('gone') };
const lineages = [
  apart('lineage', graphOf(chain), settle('b'), settle('b', 'c'), settle('b', 'a'), settle('b', 'b'), settle('ghost', 'c'), settle('c', 'ghost')),
  apart('circles', graphOf(circle), settle('p'), settle('p', 'q'), settle('p', 's'), settle('self'), settle('self', 'p'), settle('gone', 'p')),
];

// ---- Random scenes: ids, words and triggers meet often.
const { int, pick } = random(Number(process.env.SEED ?? 7));
const some = <T,>(max: number, make: () => T): T[] => Array.from({ length: int(max + 1) }, make);
const maybe = (times: number, more: () => Obj): Obj => (int(times) === 0 ? more() : {});
const WORDS = ['run', 'tests', 'before', 'commit', 'never', 'push', 'main', 'cache', 'x1', 'the', 'a', 'caf\u00e9', '\u0130x', 'read-only', '\u4f60\u597d', '7'];
const FILES = ['src/a.ts', 'src/a.ts', './src/a.ts', 'src\\b.ts', '<T>/src/b.ts', 'src/more/*.ts', 'src/**', '**/*.ts', 'src/new.ts', 'moved/*.ts', 'moved/x.ts', 'old/gone.ts', 'old/*.md', 'lib/{a,b}.ts', '!src/**', 'na\u00efve/x.ts', 'docs/**/*.md', 'src/kept.ts'];
const BAD_FILES = ['**', '**/*', '..', '/elsewhere', 'src/cli', '.', 'src/@(a)', '<T>'];
const COMMANDS = ['\\bgit commit\\b', '^pnpm test', '\\bmake\\b', '\\brm\\b', 'pnpm', 'x{2,1}', '(', '(?=a)b', '(a)\\1', 'w1sp3'];
const KEYWORDS = ['lock', 'state of the art', 'one two three four five six', 'the', 'read only', 'x', 'w6tl', 'w28l5', 'caf\u00e9 bar', 'HTMLParser', 'cache key'];
const TOPICS = ['git', 'git', 'shell', '0', '10', 'a-b'];

const words = (): string => Array.from({ length: 1 + int(7) }, () => pick(WORDS)).join(' ');
const dressed = (rule: string): string =>
  pick([rule, rule, `${rule}.`, `"${rule}"`, rule.toUpperCase(), ` ${rule.replaceAll(' ', '  ')} `, `'${rule}!'`, `\u201c${rule}\u201d`, `${rule};:`, `${rule}?`]);
const triggers = (): Triggers => {
  const files = [...some(2, () => pick(FILES)), ...(int(12) ? [] : [pick(BAD_FILES)])];
  const all = { files, commands: [...some(1, () => pick(COMMANDS)), ...(int(20) ? [] : ['.*'])], keywords: some(2, () => pick(KEYWORDS)) };
  return Object.fromEntries(Object.entries(all).filter(([, patterns]) => patterns.length > 0));
};
const record = (): Obj => pick([() => glob(pick(FILES.slice(8))), () => glob(pick(FILES.slice(8))), () => cmd(pick(COMMANDS)), () => kw(pick(KEYWORDS))])();

/** Lessons in every state, with references that repeat, lead nowhere or go round in circles. */
function randomGraph(size: number): Obj {
  const table = Object.fromEntries(Array.from({ length: 1 + int(9) }, (_, i) => [pick([`t-${i}`, `t-${i}`, String(12 - i), `z${i}`]), record()]));
  const triggerIds = [...Object.keys(table), ...Object.keys(table), ...(int(3) ? [] : ['lost'])];
  const ids = Array.from({ length: int(size + 1) }, (_, i) => pick([`l-${i}`, `l-${i}`, String(20 - i), `m${i}`]));
  const lessons = ids.map((id) => {
    const status = pick(['active', 'active', 'active', 'deprecated', 'superseded']);
    const link = status === 'superseded' || int(12) === 0 ? { supersededBy: pick([...ids, 'gone']) } : {};
    const used = some(pick([2, 4, 11]), () => pick(triggerIds));
    return [id, lesson({ rule: dressed(words()), topics: [pick(TOPICS), ...some(1, () => pick([...TOPICS, 'lost']))], triggers: int(4) ? [...new Set(used)] : used, status, ...link, ...maybe(8, () => always) })];
  });
  const topics = Object.fromEntries([...new Set([...TOPICS, 'spare'])].filter((id) => id === 'git' || int(5)).map((id) => [id, { summary: `About ${id}.` }]));
  return graphOf(Object.fromEntries(lessons), table, topics);
}
const randomPrune = (): Obj => prune({ ...maybe(2, () => ({ cap: pick([1, 1, 2, 3, 5]) })), ...maybe(4, () => ({ trimOverCap: false })), ...(int(3) ? { files: int(6) ? 0 : 1 } : {}) });
/** `graph` is the one the step will run on, so that rules and ids are met again. */
function randomStep(graph: Obj): Obj {
  const ids = [...Object.keys(graph.lessons), 'ghost'];
  const kind = int(20);
  if (kind === 0) return randomPrune();
  if (kind === 1) return settle(pick(ids), int(2) ? null : pick(ids));
  if (kind < 5) {
    const id = pick(ids);
    return untrigger(id, pick([...(graph.lessons[id]?.triggers ?? []), ...(int(4) ? [] : Object.keys(graph.triggers)), 'lost']));
  }
  const known = Object.values<Obj>(graph.lessons).map((l) => l.rule);
  const rule = dressed(known.length > 0 && int(3) === 0 ? pick(known) : words());
  const topic = pick([...TOPICS, ...TOPICS, 'new', 'more-new', 'Bad Id']);
  const more = { topic, ...maybe(3, () => ({ evidence: some(3, () => pick(['e1', 'e2', 'e3'])) })), ...maybe(4, () => ({ rationale: pick(['Why.', 'So.']) })), ...maybe(9, () => always) };
  const options = { ...maybe(8, () => ({ bare: true })), ...(int(6) ? newTopic : pick([{}, { allowNewTopic: true }])), ...maybe(9, () => ({ allowNoTrigger: true })), ...(int(2) ? { files: int(6) ? 0 : 1 } : {}) };
  return add(int(40) ? rule : pick(['', ' ', '...']), triggers(), more, options);
}
function randomScene(): Scene {
  const graph = int(3) ? randomGraph(4) : graphOf();
  const steps: Obj[] = [];
  let now = graph;
  while (steps.length < 12) {
    const step = randomStep(now);
    now = attempt(now, step).graph;
    steps.push(step);
  }
  return { about: 'random', graph, steps };
}

try {
  const scenes = [
    ...captures, ...prunes, ...detached, ...lineages,
    ...Array.from({ length: Math.ceil(cases / 25) }, randomScene),
    ...Array.from({ length: Math.ceil(cases / 10) }, () => scene('random prune', randomGraph(9), randomPrune())),
  ];
  save({ disks, scenes: scenes.map(play) });
} finally {
  rmSync(root, { recursive: true, force: true });
}
