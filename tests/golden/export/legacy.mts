// Writes legacy.json: how the host reads its old lessons store and imports it. See host.mjs for the usage; SEED picks
// other random cases.
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { parseRulesSection } = await load('lessons/import-legacy-rules');
const { LegacyIndexSchema } = await load('lessons/import-legacy-parse');
const { importLegacyLessons } = await load('lessons/import-legacy');
const { addLessonInto } = await load('lessons/add');
const { LessonsGraphSchema } = await load('lessons/graph-schema');
const { runLessons } = await load('cli/commands/lessons');

type Obj = Record<string, any>;
type Texts = Record<string, string>;
const { int, pick } = random(Number(process.env.SEED ?? 11));
const some = <T,>(max: number, make: () => T): T[] => Array.from({ length: int(max + 1) }, make);
const times = <T,>(count: number, make: () => T): T[] => Array.from({ length: Math.ceil(count) }, make);

// ---------------------------------------------------------------------------------------- rules

const signs = [
  '1. ', '1) ', '12345678901. ', '٣. ', '1.', '1 . ', 'a. ', '- ', '* ', '+ ', '-', '-\t', '-\u00a0', '-\ufeff ', '\u2022 ', '\u2013 ',
  '-  \t ', '- [ ] ', '1.  2. ',
];
const indents = ['', '', '', ' ', '  ', '   ', '    ', '\t', '\t\t\t', '\t\t\t\t', '\u3000', ' \ufeff\u00a0', '\u0085', '> '];
const words = [
  'Check the flag.', 'x', 'Never call `runAlpha`', '— it deadlocks.', '(see L9)', 'a  b', '"quoted"', '\\*', '#4 is', 'é😀中', '\u0085',
  '\u2028', '\u000b', ' \r', 'with a tail )', '((', '', '', '* *', 'Evidence L3', '<b>', '`(Evidence L4)`', '1.', '- ',
];
const evidence = [
  '(Evidence L1)', '(Evidence: L2, L3 and L44)', '(Evidence:L5)', '(Evidence :L6)', '(Evidence)', '(Evidence )', '(Evidence  )',
  '(Evidence\u00a0L7)', '(Evidence:\tL8 )', '(evidence L9)', '(EvidenceL10)', '(Evidence none)', '(Evidence xL11y LL12 L L-13 L1.5)',
  '(Evidence (Evidence L14)', '(Evidence L15 (more))', '((Evidence L16))', '( Evidence L17)', '(Evidence:: L18)', '(Evidence: see [L19](x))',
  '(Evidence L20,\u2028L21)', '(Evidence L)', '(Evidence l22)', '(EvidenceX (Evidence L23)', '(Evidence L\u0663)', '(Evidence L24)(Evidence L25)',
  '(Evidence L26) (Evidence: L27)', '(Evidence:(Evidence L28)',
];
const headings = [
  '# Title', '## Rules', '## Rules (apply unconditionally)', '## Lessons', '## Lessons learned', '##\tRULES', '##  rules:', '## Rules_x',
  '## Rulesets', '## Rules2', '## Rulesé', '## The Rules', '##Rules', '## Notes', '# Rules', '### Rules', '### Smaller', '#### x', '###### Six',
  '####### Seven', '#', '# ', '##', '## ', ' ## Rules', '##\u00a0Lessons', '##\u2003\ufeffLessons.', '#tag', '## RuLeS-x', '## \u017frules',
  '## Rule\u017f', '## Lessons\u0301',
];
const plain = [
  '', '', '', ' ', '\t', '\u00a0', '```', '```md', '---', '* * *', '- - -', 'Some words.', '   over lines', '    four blanks', '> quoted',
  '| a | b |', '<!-- - x -->', 'Setext', '====', '\\- escaped', '[link]: x', '\r', '-', '-   ', '- \u2028', '-  \u2028', '- \u2028 ', '1.   ',
];
const item = (): string => {
  const text = some(4, () => pick(words)).join(' ') + pick(['', '', ' ']) + some(2, () => pick(evidence)).join(pick(['', ' ', '  ', ' x ']));
  return pick(indents) + pick(signs) + text + pick(['', '', '', '  ', '\t', '\u2029', '.']);
};
const line = (): string =>
  pick([item, item, item, () => pick(headings), () => pick(plain), () => `${pick(words)} ${pick(evidence)}`])();
const document = (): string => {
  const lines = some(14, line);
  // Most documents get a section for their items, or nearly all of them would stop at the first one.
  if (int(5)) lines.unshift(...some(2, () => pick(['# Title', '', 'Words.'])), pick(['## Rules', '## Lessons', '## rules (all)']), '');
  return pick(['', '', '', '\ufeff']) + lines.join(pick(['\n', '\n', '\n', '\r\n', '\r'])) + pick(['', '\n', '\n\n']);
};
const inRules = (text: string): string => `## Rules\n${text}`;
const written = [
  '', '\n', '\r\n', '## Rules', '- Before any heading', inRules(''),
  inRules('1. One.\n### Smaller\n2. Two.\n# Title\n3. Stray'), inRules('1. One.\n## Notes\nText.\n## Lessons\n- Two.'),
  inRules('- a\n\n  wrapped after a gap\n- b\n  c\n  d\n### x\ne'), inRules('- a\n  - nested\n    - deeper\n      - deepest\n'),
  inRules('```\n- in a fence\n```\n- after'), inRules('- a (Evidence L1)\n  b (Evidence L2)'), inRules('- a (Evidence\n  L1)'),
  inRules('- (Evidence L1)'), inRules('- (Evidence L1) (Evidence L2) (Evidence L3)'), inRules('- a (Evidence L1) b (Evidence L2)'),
  inRules('- a (Evidence L1).'), inRules('- a\rb\n- c\r\r\n- d\r'), inRules('-   \n-\t \n- \n-'), inRules('- a\u2028b\n- c\u2028\n- \u2029 d'),
  ...indents.map((indent) => inRules(signs.map((sign) => `${indent}${sign}text`).join('\n'))),
  ...signs.map((sign) => inRules(`${sign}first\n${sign}\nwrapped`)), ...headings.map((heading) => `${heading}\n- item`),
  // Only white space: its last character is the rule.
  ...['\t ', ' \t', '\u00a0\t', '\t\u3000 \u00a0'].map((blank) => inRules(`- ${blank}`)),
  ...evidence.map((tail) => inRules(`- a ${tail}\n- a${tail} ${tail}  `)), ...plain.map((text) => inRules(`- a\n${text}\nb\n- c`)),
];
const rules = [...new Set([...written, ...times(cases * 0.4, document)])].map((text) => {
  const { rules, strayLine } = parseRulesSection(text);
  return [text, strayLine ?? rules.map((r: Obj) => [r.body, ...r.evidence])];
});

// ---------------------------------------------------------------------------------------- index

const triggers = { file_globs: ['src/**'], command_patterns: [], keywords: ['a b'] };
const cluster = (more: Obj = {}): Obj => ({ topic: 'a', file: 'x.md', summary: 'S.', triggers, ...more });
const bad = [
  null, true, 0, 7, -1.5, 1e999, -1e999, '', 'x', 'Bad Id', [], [''], [3, 'a'], {}, { a: 1 }, { length: 0 }, { length: 1 }, { length: -2, a: 1 },
];
const lists = [[], ['a'], ['a', 'a', ''], [1], [null, 'x', {}], null, 'a', {}, 1e999];
const triggerLists = ['file_globs', 'command_patterns', 'keywords'];
const anyTriggers = (): Obj => Object.fromEntries([...triggerLists, 'more'].filter(() => int(6)).map((key) => [key, pick(lists)]));
const anyCluster = (): unknown => {
  if (int(8) === 0) return pick(bad);
  const all = cluster({ triggers: int(3) ? triggers : int(3) ? anyTriggers() : pick(bad) });
  for (const key of ['topic', 'file', 'summary']) if (int(5) === 0) all[key] = pick(bad);
  if (int(6) === 0) delete all[pick(Object.keys(all))];
  return all;
};
/** Every bad value in the place of each field; each cluster has another one. */
const mixed = bad.map((_, i) => {
  const value = (step: number): unknown => bad[(i + step) % bad.length];
  return cluster({ topic: value(0), file: value(1), summary: value(2), triggers: value(3) });
});
const listed = lists.flatMap((list) => [
  { file_globs: list, command_patterns: [], keywords: [] }, { file_globs: [], command_patterns: list, keywords: ['k'] },
  { file_globs: [], command_patterns: [], keywords: list },
]);
const topics = ['a-1', '-', '0', 'A', 'a_b', 'a b', 'a\n', 'é', 'constructor'].map((topic) => cluster({ topic }));
const files = ['.md', 'a.MD', 'a.md ', 'a.md\n', 'a.mdx', '../a.md', 'dir/é.md'].map((file) => cluster({ file }));
const summaries = ['', ' ', '\u0000'].map((summary) => cluster({ summary }));
const indexes = [
  ...bad, ...bad.map((version) => ({ version, clusters: [] })), ...bad.map((clusters) => ({ version: 1, clusters })), { version: 1 },
  { clusters: [] }, { version: 1, clusters: [], more: { a: 1 } },
  ...[bad, mixed, listed.map((triggers) => cluster({ triggers })), topics, files, summaries].map((clusters) => ({ version: 1, clusters })),
  { version: 1, clusters: [cluster({ extra: 1, triggers: { ...triggers, more: 5 } }), cluster({ topic: 'b' })] },
  ...times(cases / 15, () => ({ version: int(6) ? 1 : pick(bad), clusters: some(3, anyCluster) })),
];
/** JSON has no endless numbers, so they are written as texts. */
const named = (_: string, v: unknown): unknown => (v === Infinity ? '<inf>' : v === -Infinity ? '<-inf>' : v);
const index = indexes.map((value) => {
  const read = LegacyIndexSchema.safeParse(value);
  const seen = JSON.parse(JSON.stringify(value, named));
  if (read.success) return [seen];
  const issues = JSON.parse(read.error.message);
  if (JSON.stringify(issues, null, 2) !== read.error.message) throw new Error('the message has another form');
  return [seen, issues];
});

// ---------------------------------------------------------------------------------------- whole stores

const BASE = '.agentsmesh/lessons';
const modes: Record<string, Obj> = { refuse: { requireAbsentGraph: true }, plain: {}, force: { force: true }, merge: { merge: true } };

/** Files and links by their place seen from the lessons folder. `{root}` in a text means the project folder. */
interface Store {
  name?: string;
  files: Texts;
  links?: Texts;
}

/**
 * Our text when the graph of the project does not fit the schema. The host throws its list of issues as raw JSON there;
 * its command never shows it.
 */
const graphIssues = (thrown: Error, graph: string | undefined): string | undefined => {
  try {
    const issues = LessonsGraphSchema.safeParse(JSON.parse(graph!)).error;
    return issues.message === thrown.message ? issues.issues.map((i: Obj) => `${i.path.join('.')}: ${i.message}`).join('; ') : undefined;
  } catch {
    return undefined;
  }
};

/** Imports the store in a new folder: what is new and what was deleted, or why it failed. */
async function importOne({ files, links = {} }: Store, mode: string): Promise<Obj> {
  const sandbox = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-legacy-')));
  const root = join(sandbox, 'project');
  const base = join(root, BASE);
  const place = (name: string): string => {
    mkdirSync(dirname(join(base, name)), { recursive: true });
    return join(base, name);
  };
  const full = (text: string): string => text.replaceAll('{root}', root);
  const read = (name: string): string | undefined =>
    existsSync(join(base, name)) ? readFileSync(join(base, name), 'utf8') : undefined;
  /** Every name in the project; links are not followed. */
  const under = (folder: string): string[] =>
    readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
      const path = join(folder, entry.name);
      return entry.isDirectory() ? [path, ...under(path)] : [path];
    });
  const tree = (): string[] => under(root).map((path) => relative(base, path)).sort();
  for (const [name, text] of Object.entries(files)) writeFileSync(place(name), full(text));
  for (const [name, target] of Object.entries(links)) symlinkSync(target, place(name));

  const before = tree().join();
  const result: Obj = {};
  try {
    const made = await importLegacyLessons(root, { migratedAt: '2026-06-05', ...modes[mode] });
    if (made.wroteGraphPath !== join(base, 'lessons.json')) throw new Error(`wrote ${made.wroteGraphPath}`);
    result.counts = [made.topicCount, made.lessonCount, made.triggerCount];
    result.deleted = made.deletedPaths.map((path: string) => relative(base, path));
    result.left = tree();
    const graph = read('lessons.json')!;
    result.graph = JSON.parse(graph);
    if (`${JSON.stringify(result.graph, null, 2)}\n` !== graph) throw new Error('the graph has another form');
  } catch (error) {
    const text = graphIssues(error as Error, read('lessons.json')) ?? rename((error as Error).message);
    result.error = text.replaceAll(root, '{root}');
    if (tree().join() !== before || read('lessons.json') !== files['lessons.json']) throw new Error(`a refused import changed files: ${result.error}`);
  }
  for (const [name, text] of Object.entries(files)) {
    if (name !== 'lessons.json' && (read(name) ?? full(text)) !== full(text)) throw new Error(`the host changed ${name}`);
  }
  rmSync(sandbox, { recursive: true });
  return result;
}

/** The store with its results; modes with the same result stand together. */
async function importInAllModes(store: Store): Promise<Obj> {
  const results = new Map<string, string[]>();
  for (const mode of Object.keys(modes)) {
    const result = JSON.stringify(await importOne(store, mode));
    results.set(result, [...(results.get(result) ?? []), mode]);
  }
  return { ...store, results: [...results].map(([result, modes]) => ({ modes, ...JSON.parse(result) })) };
}

/** An index with these topics, their files and their triggers. */
const indexText = (clusters: [topic: string, file: string, lists?: Obj][]): string => {
  const texts = clusters.map(([topic, file, lists = { keywords: [topic] }]) => {
    const triggers = triggerLists.map((name) => `      ${name}: ${JSON.stringify(lists[name] ?? [])}\n`).join('');
    return `  - topic: "${topic}"\n    file: ${JSON.stringify(file)}\n    summary: About ${topic}.\n    triggers:\n${triggers}`;
  });
  return `version: 1\nclusters:\n${texts.join('')}`;
};
const topicPath = (name: string): string => `${BASE}/topics/${name}.md`;
/** A store with the topic `t` and this text in its file. */
const one = (text: string, lists?: Obj): Texts => ({ 'index.yaml': indexText([['t', topicPath('t'), lists]]), 'topics/t.md': text });
/** A store with one topic whose file is at this place. */
const at = (file: string, more: Texts = {}): Texts => ({ 'index.yaml': indexText([['leak', file]]), ...more });
const graphText = (graph: Obj): string => `${JSON.stringify({ version: 2, lessons: {}, topics: {}, triggers: {}, ...graph }, null, 2)}\n`;
const lesson = (rule: string, topic: string, more: Obj = {}): Obj =>
  ({ rule, topics: [topic], triggers: [], evidence: [], status: 'active', createdAt: '2026-06-06', ...more });

const fixture = (name: string): Texts => {
  const folder = resolve('tests/fixtures/lessons', name);
  const names = readdirSync(folder, { recursive: true }).map(String).filter((file) => /\.\w+$/.test(file)).sort();
  return Object.fromEntries(names.map((file) => [file, readFileSync(join(folder, file), 'utf8')]));
};
const example = fixture('legacy-input');
const rule = inRules('- One rule (Evidence L1)');
const edge: Texts = {
  'index.yaml': indexText([
    ['present', topicPath('present'), { file_globs: ['src/**', 'src/**'] }], ['missing', topicPath('missing'), { file_globs: ['docs/**'] }],
  ]),
  'topics/present.md':
    '# Present\n\n## Rules\n\n1. Do the thing. (Evidence: see the design doc)\n2. Plain rule, no evidence.\n\n## Notes\n\nIgnore me.\n',
  'topics/missing.md': '# Missing\n\n## Rules\n\n1. A rule from the second topic.\n',
};
const same = inRules('1. Exact same rule text.\n');
const kept = graphText({ version: 1, lessons: { 'kept-1': lesson('A new lesson that must stay.', 't') }, topics: { t: { summary: 'T.' } } });
/** Knows a rule, a topic and a trigger of the example. */
const known = graphText({
  lessons: {
    'mine-1': lesson('ALWAYS check the alpha flag before reading the alpha buffer', 'mine', { triggers: ['by-hand'], evidence: ['commit:1'] }),
    'mine-2': lesson('Beta routines must run after alpha completes.', 'mine', { status: 'deprecated' }),
  },
  topics: { mine: { summary: 'Mine.' }, 'alpha-rules': { summary: 'Written by hand.' } },
  triggers: { 'by-hand': { kind: 'keyword', pattern: 'alpha' } },
});
const secret = inRules('1. SECRET never share this\n');
const secrets = { '../../secrets/private.md': secret, '../../../secrets/private.md': secret };
const outside = [
  '../secrets/private.md', 'secrets/private.md', '.agentsmesh/lessons/../../secrets/private.md', '/etc/private.md', 'C:/secrets/private.md',
  'C:\\secrets\\private.md', 'c:secrets.md', 'c:.agentsmesh/lessons/topics/t.md', '\\\\server\\share\\private.md', '//server/share/private.md',
  '.agentsmesh\\lessons\\..\\..\\secrets\\private.md', '{root}/../secrets/private.md', '{root}/.agentsmesh/lessons/topics/t.md',
  '.agentsmesh/lessons.md', '.agentsmesh/lessons/../lessons.md', '.agentsmesh/lessons-more/t.md', 'topics/t.md', '.md',
  '../project/.agentsmesh/lessons/topics/t.md',
];
const inside = [
  '.agentsmesh/lessons/topics/../topics/t.md', './.agentsmesh//lessons/./topics/t.md', '.agentsmesh\\lessons\\topics\\t.md',
  'a/../.agentsmesh/lessons/topics/t.md', '.agentsmesh/lessons/gone.md', '.agentsmesh/lessons/.md', '.agentsmesh/lessons/folder.md',
  '.agentsmesh/lessons/topics/t.md/x.md',
];
const more = {
  'journal.md': '# Journal\n- L2 A note\n', 'journal.legacy.md': 'Older.\n', 'distill-ledger.yaml': 'a: 1\n', 'distill-proposal.md': '- x\n',
  'config.json': '{}\n', 'topics/more/deep.txt': 'x\n', 'other.md': '- x\n',
};
const twice = {
  'index.yaml': indexText([['t', topicPath('a'), { keywords: ['a'] }], ['7', topicPath('b')], ['t', topicPath('c'), { keywords: ['c'] }]]),
  'topics/a.md': inRules('- One\n- Two\n- Three'), 'topics/b.md': inRules('- Four'), 'topics/c.md': inRules('- Five'),
};
const oddPatterns: Obj[] = [
  { file_globs: ['', '**', '{a,b', '/abs/x', '../out'], command_patterns: ['.*', ''], keywords: ['', ' ', 'the'] },
  { command_patterns: ['(a+)+$'] }, { command_patterns: ['(open'] }, { command_patterns: ['x', 'x', '(a)\\1'] },
  { file_globs: ['src\\a\\*.ts', 'src/a/*.ts'] },
];
const indexTexts = [
  '', '# x\n', 'version: 2\nclusters: []\n', 'version: 1\n', '- a\n', 'a: b: c\n', 'version: 1\nversion: 1\n', 'version: 1\nclusters: [\n',
  '\ufeffversion: 1\r\nclusters: []\r\n',
];
const writtenStores: Store[] = [
  { name: 'the example', files: example }, { name: 'the example and a graph that knows parts of it', files: { ...example, 'lessons.json': known } },
  { name: 'two topics', files: edge }, { name: 'a missing file', files: { 'index.yaml': edge['index.yaml'], 'topics/present.md': rule } },
  { name: 'equal rules', files: { ...edge, 'topics/present.md': same, 'topics/missing.md': same } },
  { name: 'a topic without rules', files: { ...edge, 'topics/present.md': '# None\n' } }, { name: 'a topic that stands twice', files: twice },
  { name: 'a graph with a lesson', files: { ...edge, 'lessons.json': kept } }, { name: 'an empty graph', files: { ...one(rule), 'lessons.json': graphText({}) } },
  { name: 'a graph with a topic', files: { ...one(rule), 'lessons.json': graphText({ topics: { mine: { summary: 'Mine.' } } }) } },
  { name: 'a graph with a trigger', files: { ...one(rule), 'lessons.json': graphText({ triggers: { t1: { kind: 'keyword', pattern: 'x' } } }) } },
  { name: 'a broken graph', files: { ...one(rule), 'lessons.json': '{' } },
  { name: 'a newer graph', files: { ...one(rule), 'lessons.json': graphText({ version: 9 }) } }, { name: 'no index', files: { 'topics/t.md': rule } },
  { name: 'an index without topics', files: { 'index.yaml': 'version: 1\nclusters: []\n', ...more } },
  { name: 'all files', files: { ...one(rule), ...more } },
  { name: 'wrapped rules', files: one('# T\n\n## Rules\n\n1. Rule one (Evidence L1)\n2. Wrapped rule\n   with key detail.\n- Bullet rule\n') },
  { name: 'two sections', files: one('# T\n\n## Rules\n1. Alpha\n2. Beta\n\n## Lessons\n1. Gamma\n') },
  { name: 'a stray item', files: { ...one('# T\n\n## Rules\n1. Alpha\n\n## Notes\n- Stray note\n'), ...more } },
  { name: 'a rule of blanks', files: one(inRules('-   \n- a')) }, { name: 'a rule of brackets', files: one(inRules('- (Evidence L1)\n')) },
  { name: 'a mark before the rules', files: one(`\ufeff${rule}`) }, { name: 'a mark before the title', files: one(`\ufeff# T\n${rule}`) },
  ...outside.map((file) => ({ name: 'a file outside', files: at(file, { ...secrets, 'topics/t.md': rule }) })),
  ...inside.map((file) => ({ name: 'a file inside', files: at(file, { 'topics/t.md': rule, 'folder.md/x.txt': 'x\n' }) })),
  { name: 'a link to the outside', files: at(topicPath('link'), secrets), links: { 'topics/link.md': '../../../../secrets/private.md' } },
  { name: 'a link in the folder', files: at(topicPath('link'), { 'x.md': rule }), links: { 'topics/link.md': '../x.md' } },
  { name: 'a link to nothing', files: at(topicPath('link')), links: { 'topics/link.md': 'gone.md' } },
  { name: 'linked topics outside', files: at(topicPath('private'), secrets), links: { topics: '../../../secrets' } },
  {
    name: 'linked topics', files: at(topicPath('t'), { 'real/t.md': rule }),
    links: { topics: 'real', 'distill-ledger.yaml': 'gone', 'distill-proposal.md': 'real' },
  },
  ...oddPatterns.map((lists) => ({ name: 'odd patterns', files: one(rule, lists) })),
  ...indexTexts.map((text) => ({ name: 'an index', files: { 'index.yaml': text } })),
];

// Random stores: YAML in many styles, topic files with odd lines, and graphs that know some of the rules already.
const mostly = <T,>(good: () => T, odd: () => T): T => (int(25) ? good() : odd());
const verbs = ['Run', 'Never skip', 'Check', 'Update', 'Quote', 'Prefer'];
const things = ['the type check', 'the release notes', 'every path', 'the build cache', 'the "é" case <b>', '`a: b`', "Bob's # tags"];
const ends = ['before a commit.', 'after a rename', 'in the CLI.', 'on Windows, see L12.', 'when tests fail'];
const anyRule = (): string => `${pick(verbs)} ${pick(things)} ${pick(ends)}`;
const globs = ['src/**', 'src/cli/*.ts', '**/*.test.ts', 'docs/*.{md,mdx}', 'a b/c.txt', 'package.json', 'src/é.ts'];
const oddGlobs = ['', '**', '!src/**', '../out.ts', '/etc/x', 'src\\cli\\a.ts', '{a,b', '[a-', './src/a.ts'];
const commands = ['\\bnpm run build\\b', '^git (add|commit)', '\\bcargo\\s+test', 'push( --force)?$'];
const oddCommands = ['.*', 'git', '(a+)+$', '(open', '(a)\\1', '', '^\\s*$'];
const keywords = ['installer', 'release notes', 'type check', 'übung', 'windows paths'];
const oddKeywords = ['', ' ', 'the', 'ab', 'x'.repeat(90), ' build '];
const anyPatterns = (): Obj => ({
  file_globs: some(3, () => mostly(() => pick(globs), () => pick(oddGlobs))),
  command_patterns: some(2, () => mostly(() => pick(commands), () => pick(oddCommands))),
  keywords: [...some(2, () => pick(keywords)), mostly(() => pick(keywords), () => pick(oddKeywords))],
});

const quoted = (text: string): string => pick([JSON.stringify, () => `'${text.replaceAll("'", "''")}'`])(text);
const scalar = (text: string): string => (/^[a-z][\w./-]*( [\w.-]+)*$/i.test(text) && int(2) ? text : quoted(text));
const sequence = (items: string[]): string =>
  items.length === 0 || int(2) ? ` [${items.map(scalar).join(pick([', ', ',', ' , ']))}]` : items.map((item) => `\n        - ${scalar(item)}`).join('');
const summaryText = (text: string): string => {
  const [first, ...rest] = text.split(' ');
  const lines = `${first}\n      ${rest.join(' ')}`;
  return pick([scalar(text), scalar(text), lines, `>-\n      ${lines}`, `|\n      ${lines}`, `"${lines}"`]);
};
const clusterText = (topic: string, file: string, lists: Obj): string => {
  const parts = [
    `topic: ${scalar(topic)}`, `file: ${scalar(file)}`, `summary: ${summaryText(`About ${topic} and more.`)}`,
    `triggers:${triggerLists.map((name) => `\n      ${name}:${sequence(lists[name])}`).join('')}`,
  ];
  parts.push(...parts.splice(0, int(4)));
  if (int(5) === 0) parts.push(pick(['# a comment', 'note: more', 'tags: [a, {b: c}]']));
  if (int(40) === 0) parts.splice(int(4), 1, pick(['', 'topic: [a]', 'file: 7', 'summary:', 'triggers: {}', 'topic: b', ' summary: x', 'x']));
  return `  - ${parts.join('\n    ')}\n`;
};
const anyIndex = (clusters: string[]): string => {
  const version = mostly(() => 'version: 1\n', () => pick(['', 'version: 2\n', 'version: "1"\n', 'version: 1.0\n']));
  const list = clusters.length ? `\n${clusters.join(pick(['', '\n']))}` : ' []\n';
  const text = `${pick(['', '', '', '# Topics\n', '---\n', '\n'])}${version}clusters:${list}${pick(['', '', '', 'more: 1\n', '...\n'])}`;
  return pick(['', '', '', '\ufeff']) + (int(5) ? text : text.replaceAll('\n', '\r\n'));
};

const itemSigns = ['1. ', '2. ', '12) ', '- ', '* ', '  - ', '   + '];
const tails = ['', '', '', ' (Evidence L7, L42)', ' (Evidence: L8)', ' (Evidence: none)'];
const extraLines = ['', '', '   and it goes on.', '### Part', '```sh', '<!-- note -->', '  > quoted'];
const anyTopic = (): string => {
  if (int(12) === 0) return document();
  const line = (): string => (int(4) ? pick(itemSigns) + anyRule() + pick(tails) : pick(extraLines));
  const lines = ['# Lessons', '', pick(['## Rules (apply unconditionally)', '## Rules', '## Lessons']), ...some(6, line)];
  if (int(3) === 0) lines.push('', pick(['## Notes', '# More']), mostly(() => 'Words.', () => '- stray'));
  return pick(['', '', '', '\ufeff']) + lines.join(pick(['\n', '\n', '\n', '\r\n']));
};

/** A graph after some captures: rules of the store and others, some of them retired, some with trigger ids made by hand. */
const anyGraph = (topics: string[], known: string[]): Obj => {
  const graph: Obj = { version: 2, lessons: {}, topics: {}, triggers: {} };
  for (const rule of some(5, () => (known.length && int(2) ? pick(known) : anyRule())).filter((rule) => rule.trim())) {
    const triggers = { files: some(2, () => pick(globs)), commands: some(1, () => pick(commands)), keywords: some(2, () => pick(keywords)) };
    const input = { rule, topic: pick([...topics, 'mine']), triggers, createdAt: '2026-01-02' };
    addLessonInto(graph, input, { allowNewTopic: true, topicSummary: 'Mine.', allowNoTrigger: true });
  }
  const lessons = Object.values<Obj>(graph.lessons);
  for (const lesson of lessons) if (int(4) === 0) lesson.status = 'deprecated';
  if (int(3)) return graph;
  const byHand = (id: string): string => id.replace(/^t-\w+-(...).*/, 'hand-$1');
  for (const lesson of lessons) lesson.triggers = lesson.triggers.map(byHand);
  return { ...graph, triggers: Object.fromEntries(Object.entries(graph.triggers).map(([id, trigger]) => [byHand(id), trigger])) };
};
const oddFiles = [...outside, ...inside, topicPath('link'), topicPath('in'), `${BASE}/linked/private.md`];
const anyLinks = [{ 'topics/link.md': '../../../../secrets/private.md', 'topics/in.md': '../x.md' }, { linked: '../../../secrets' }];
const anyStore = (): Store => {
  const files: Texts = {};
  const topics = some(3, () => pick(['alpha', 'beta', 'build-2', '10', '7', 'alpha-rule-1']));
  const clusters = topics.map((topic, i) => {
    if (int(25)) files[`topics/${topic}-${i}.md`] = anyTopic();
    return clusterText(topic, mostly(() => topicPath(`${topic}-${i}`), () => pick(oddFiles)), anyPatterns());
  });
  const known = Object.values(files).flatMap((text) => parseRulesSection(text).rules.map((rule: Obj) => rule.body));
  files['index.yaml'] = anyIndex(clusters);
  if (int(2)) files['lessons.json'] = graphText(mostly(() => anyGraph(topics, known), () => pick([{}, { version: 7 }, { lessons: 1 }])));
  for (const [name, text] of Object.entries(more)) if (int(5) === 0) files[name] = text;
  return int(8) ? { files } : { files: { ...files, ...secrets, 'x.md': rule }, links: pick(anyLinks) };
};
const stores: Obj[] = [];
for (const store of [...writtenStores, ...times(cases / 40, anyStore)]) stores.push(await importInAllModes(store));

const [first] = stores[0].results;
if (`${JSON.stringify(first.graph, null, 2)}\n` !== fixture('legacy-expected')['lessons.json']) throw new Error('not the graph of the fixture');

// ---------------------------------------------------------------------------------------- dates

const days = [
  '2026-06-05', '2024-02-29', '2026-02-29', '2000-02-29', '1900-02-29', '0000-02-29', '0004-02-29', '0099-12-31', '0100-02-29', '9999-12-31',
  '2026-13-45', '2026-02-30', '2026-04-31', '2026-00-10', '2026-01-00', '20260605', '2026-6-5', '26-06-05', '+002026-06-05', '-2026-06-05',
  '12026-06-05', '2026-06-0\u0665', '2026-02-30T10:30:00Z', '0001-01-01T00:00:00Z', ' 2026-06-05', '', 'not-a-date', 'true', '"', 'é\u2028',
];
const hours = [
  'T10:30:00Z', 'T10:30:00', 'T00:00:00.1Z', 'T23:59:59.123', 'T10:30:00.1234Z', 'T10:30:00.Z', 'T24:00:00Z', 'T25:00:00Z', 'T10:60:00Z',
  'T10:30:60Z', 'T10:30Z', 'T1:30:00Z', 't10:30:00z', ' 10:30:00', 'T10:30:00+02:00', 'Z', 'T', '\n', ' ', 'T10:30:00Z\n',
];
/** The command in a folder without a store: exit code 1 means that the date was fine. */
const empty = mkdtempSync(join(tmpdir(), 'oncebit-legacy-'));
const dates: unknown[] = [];
for (const text of [...days, ...hours.map((hour) => `2026-06-05${hour}`)]) {
  const { exitCode, error } = await runLessons({ 'migrated-at': text }, ['import'], empty);
  dates.push([text, exitCode, error && rename(error)]);
}
rmSync(empty, { recursive: true });

save({ rules, index, stores, dates });
