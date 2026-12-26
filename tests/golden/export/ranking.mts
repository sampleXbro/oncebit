// Writes ranking.json: the lessons AgentsMesh finds for a query, their order and their scores.
// Usage: see host.mjs. CASES=44000 makes a wide round for a local check. GRAPH=PROJECT/.agentsmesh/lessons/lessons.json
// adds queries about that graph and the files of that project. Never commit an output that holds them.
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { cases, load, random, save } from './host.mjs';

const { createActionMatcher, queryFromContextKey } = await load('lessons/action-match');
const { matchLessons } = await load('lessons/lexical-retrieval');
const { listProjectFiles } = await load('lessons/project-files');
const { collectAlwaysLessons, collectMatchedTriggerIds, commandCouldMatch } = await load('lessons/query');
const { rankLessons } = await load('lessons/ranking');
const { buildFanout } = await load('lessons/ranking-signals');

type Obj = Record<string, any>;
type Query = { file?: string; command?: string; keyword?: string };
type Caps = { limit?: number; maxTokens?: number; effectiveness?: Record<string, number> };
/** `change` picks and orders the found lessons that are ranked; without it all of them are. */
type Ask = [query: Query, caps?: Caps, change?: (found: string[]) => string[]];

const { int, pick } = random(Number(process.env.SEED ?? 9));
const many = <T,>(count: number, make: (i: number) => T): T[] => Array.from({ length: Math.ceil(count) }, (_, i) => make(i));
const some = <T,>(max: number, make: () => T): T[] => many(int(max + 1), make);
const maybe = <T,>(make: () => T): T | undefined => (int(2) ? make() : undefined);

const patterns = (graph: Obj, kind: string): string[] =>
  Object.values<Obj>(graph.triggers).filter((t) => t.kind === kind).map((t) => t.pattern);

const answer = (graph: Obj, [query, { effectiveness, ...caps } = {}, change]: Ask): Obj => {
  const { matches, lexicalCount } = matchLessons(graph, query);
  const found: string[] = matches.map((m: Obj) => m.id);
  const given = change?.(found);
  const passed = (given ?? found).map((id) => matches[found.indexOf(id)]);
  const scores = effectiveness && { effectiveness: new Map(Object.entries(effectiveness)) };
  const ranked = rankLessons(graph, query, passed, { ...caps, ...scores });
  const { command } = query;
  return {
    query, ...caps, effectiveness, given, found, lexical: lexicalCount,
    hits: [...collectMatchedTriggerIds(graph, query)].sort(),
    could: command === undefined ? undefined : commandCouldMatch(patterns(graph, 'command_pattern'), patterns(graph, 'keyword'), command),
    ranked: ranked.map(({ id, score, reason: r }: Obj) =>
      [id, score, r.matchedTriggers, r.bm25, r.specificity, r.topicCoherence, ...(r.lexical ? [1] : [])]),
  };
};

const describe = (graph: Obj, asks: Ask[], actions: [lesson: string, key: string][] = []): Obj => {
  const matches = createActionMatcher(graph);
  return {
    graph,
    always: collectAlwaysLessons(graph).map((m: Obj) => m.id),
    fanout: Object.fromEntries(buildFanout(graph)),
    asks: asks.map((ask) => answer(graph, ask)),
    actions: actions.map(([lesson, key]) => [lesson, key, matches(lesson, key)]),
  };
};

// ---- Written by hand, one graph for each group of rules.
const glob = (pattern: string): Obj => ({ kind: 'file_glob', pattern });
const run = (pattern: string): Obj => ({ kind: 'command_pattern', pattern });
const word = (pattern: string): Obj => ({ kind: 'keyword', pattern });
const lesson = (triggers: string[], more: Obj = {}): Obj =>
  ({ rule: 'Plain rule.', topics: ['t'], triggers, evidence: [], status: 'active', createdAt: '2026-06-01', ...more });
const graphOf = (triggers: Obj, lessons: Obj): Obj => {
  const topics = new Set(Object.values<Obj>(lessons).flatMap((l) => l.topics));
  return { version: 2, lessons, topics: Object.fromEntries([...topics].map((id) => [id, { summary: 'T.' }])), triggers };
};
const reversed = (found: string[]): string[] => [...found].reverse();

const kinds = describe(
  graphOf(
    {
      src: glob('src/**/*.ts'), test: run('^pnpm test'), windows: word('windows'), hostile: glob(`**/${'+(*)'.repeat(12)}ZZZ`),
      broken: run('('), around: run('(?=pnpm)pnpm'), evil: run('(a+)+$'), rm: run('\\brm\\b'), the: word('the of'), art: word('state of the art'),
      readonly: word('read only'), unused: glob('**'), 7: glob('docs/*.md'),
    },
    {
      'glob-only': lesson(['src']), 'cmd-only': lesson(['test']), 'kw-only': lesson(['windows']), multi: lesson(['src', 'test']),
      retired: lesson(['src'], { status: 'deprecated' }), replaced: lesson(['src'], { status: 'superseded', supersededBy: 'glob-only' }),
      ambient: lesson(['src', 'test', 'windows'], { scope: 'always' }), dangling: lesson(['gone']), silent: lesson([]),
      dead: lesson(['hostile', 'broken', 'around', 'the', 'art']), evil: lesson(['evil']), rm: lesson(['rm', 'readonly']), 7: lesson(['7', 'gone', 'src']),
      older: lesson([], { scope: 'always', createdAt: '2025-12-31' }), 'older-b': lesson([], { scope: 'always', createdAt: '2025-12-31T00:00:00Z' }),
      10: lesson([], { scope: 'always', createdAt: '2025-12-31' }), 9: lesson([], { scope: 'always', createdAt: '2025-12-31' }),
      past: lesson([], { scope: 'always', status: 'deprecated' }),
    },
  ),
  [
    ...[
      {}, { file: '' }, { command: '' }, { keyword: '' }, { file: 'src/a.ts' }, { command: 'pnpm test --watch' }, { keyword: 'Windows path bug' },
      { file: 'src/a.ts', command: 'pnpm test', keyword: 'windows' }, { file: 'src/windows-path-fix.ts' }, { command: 'wsl windows test' },
      { file: 'src/ranking.ts' }, { file: 'docs/readme.md' }, { file: 'docs/a/readme.md' }, { command: 'anything' }, { command: 'aaaa' },
      { command: `${'a'.repeat(60)}!` }, { command: 'rm -rf build' }, { command: 'pnpm run format' }, { keyword: 'state of the art, read the only' },
      { command: 'cat read-only.ts' }, { file: 'aab' },
    ].map((query): Ask => [query]),
  ],
  [
    ...['src/a.ts', 'src/windows.ts', 'docs/x.md', 'pnpm test', ''].flatMap((file) =>
      ['glob-only', 'retired', 'ambient', 'multi', 'kw-only', '7'].map((id): [string, string] => [id, `file:${file}`])),
    ...['pnpm test', 'windows', 'rm', 'src/a.ts', 'format', ''].flatMap((command) =>
      ['cmd-only', 'multi', 'kw-only', 'rm', 'dead', 'silent'].map((id): [string, string] => [id, `cmd:${command}`])),
    ['nobody', 'file:src/a.ts'], ['glob-only', 'none'], ['glob-only', 'src/a.ts'], ['dangling', 'file:src/a.ts'], ['dangling', 'cmd:gone'],
  ],
);

const narrow = describe(
  graphOf(
    {
      exact: glob('src/lessons/recall.ts'), class: glob('src/lessons/*.ts'), subtree: glob('src/lessons/**'), deep: glob('src/**/lessons/*.ts'),
      repo: glob('src/**'), all: glob('**'), negated: glob('!vendor/lock.json'), kw: word('lessons recall'), kw2: word('recall'), cmd: run('recall'),
    },
    {
      exact: lesson(['exact']), class: lesson(['class']), subtree: lesson(['subtree']), deep: lesson(['deep']), repo: lesson(['repo']), all: lesson(['all']),
      negated: lesson(['negated'], { rule: 'Recall lessons for the recall entry point in src lessons.' }), kw: lesson(['kw']), cmd: lesson(['cmd']),
      // The best trigger counts, a repeated one counts twice in the fan-out, and retired lessons do not count.
      best: lesson(['repo', 'class', 'kw2']), twice: lesson(['kw2', 'subtree', 'kw2']), retired: lesson(['exact', 'kw'], { status: 'deprecated' }),
      ambient: lesson(['exact'], { scope: 'always' }),
    },
  ),
  [
    [{ file: 'src/lessons/recall.ts' }], [{ file: 'src/lessons/query.ts' }], [{ keyword: 'lessons recall' }], [{ command: 'lessons recall' }],
    [{ file: 'src/lessons/recall.ts', command: 'npx recall', keyword: 'entry point' }], [{ file: 'vendor/lock.json' }],
    [{ file: 'src/lessons/recall.ts' }, { limit: 4 }, reversed],
  ],
);

const signals = describe(
  graphOf(
    { broad: glob('src/**'), narrow: glob('src/cli/foo.ts'), foo: word('foo') },
    {
      win: lesson(['broad'], { rule: 'Normalize windows path separators to forward slashes everywhere.' }),
      text: lesson(['broad'], { rule: 'Handle windows path separators: path, path, PATH.', topics: ['cold'] }),
      specific: lesson(['narrow'], { rule: 'The cli foo helper must validate its input before use.', topics: ['alone'] }),
      hot1: lesson(['broad'], { topics: ['hot'] }), hot2: lesson(['broad'], { topics: ['cold', 'hot'] }), hot3: lesson(['broad'], { topics: ['hot', 'hot'] }),
      lone: lesson(['broad'], { topics: ['alone'], createdAt: '2026-06-09' }), foo1: lesson(['foo'], { rule: 'do foo carefully' }),
      foo2: lesson(['foo'], { rule: 'do foo carefully' }), foo3: lesson(['foo', 'narrow'], { rule: 'the and or of to' }),
    },
  ),
  [
    [{ file: 'src/x.ts', keyword: 'windows path' }], [{ file: 'src/cli/foo.ts' }], [{ file: 'src/cli/foo.ts', keyword: 'windows path' }], [{ keyword: 'foo' }],
    [{ keyword: 'foo' }, { effectiveness: { foo1: 0, foo2: 1 } }], [{ keyword: 'foo' }, { effectiveness: { foo1: 1, foo2: 0.5, foo3: 0, gone: 0 } }],
    [{ keyword: 'foo', file: 'src/cli/foo.ts' }, { effectiveness: { foo3: 0, specific: 0 } }], [{ file: 'src/x.ts' }, { effectiveness: { lone: 0.9999999999999999 } }],
    // Topics are counted over what is ranked, not over what was found.
    [{ file: 'src/x.ts' }, {}, (found) => found.filter((id) => id !== 'hot1')],
  ],
);

const dates = ['2026-06-01', '2026-06-02', '2026-06-01T10:00:00Z', '2026-06-01T10:00:00.5Z', '2026-06-01'];
const ties = describe(
  graphOf({ broad: glob('src/**'), kw: word('plain rule') }, Object.fromEntries([
    ...['mmm', 'aaa', '10', '9', 'm-1', '100', 'zzz'].map((id) => [id, lesson(['broad'])]),
    ...dates.map((createdAt, i) => [`d${i}`, lesson(['broad', 'kw'], { createdAt })]),
  ])),
  [[{ file: 'src/x.ts' }], [{ file: 'src/x.ts' }, {}, reversed], [{ keyword: 'plain rule' }], [{ file: 'src/x.ts' }, { limit: 5 }, reversed]],
);

// One rule for each number of tokens; the wide letter is two units long.
const sized = (tokens: number): string => `${'ab '.repeat(9).slice(0, tokens * 4 - 2)}\u{1f600}`;
const caps = describe(
  graphOf({ broad: glob('src/**') }, Object.fromEntries([5, 3, 1, 4, 1, 2].map((tokens, i) =>
    [`s${i}`, lesson(['broad'], { rule: sized(tokens) + (i === 4 ? '!' : ''), createdAt: `2026-06-0${9 - i}` })]))),
  [
    ...[0, 1, 2, 6, 99].map((limit): Ask => [{ file: 'src/x.ts' }, { limit }]),
    // The first rule costs 5, then 3, 1, 4, 2 and 2 more: what does not fit ends the list, also when a later one would.
    ...[0, 1, 5, 7, 8, 9, 12, 13, 15, 17, 1200].map((maxTokens): Ask => [{ file: 'src/x.ts' }, { maxTokens }]),
    [{ file: 'src/x.ts' }, { limit: 0, maxTokens: 9 }], [{ file: 'src/x.ts' }, { limit: 2, maxTokens: 9 }], [{ file: 'src/x.ts' }, { limit: 4, maxTokens: 8 }],
  ],
);

const strong = 'Reveal an animateMotion driven SVG element on the SMIL clock, never with a CSS delay.';
const prompt = 'the SVG animation clock keeps dots parked in the corner';
const shared = ['svg', 'clock', 'animation', 'dots', 'parked', 'corner'];
const wording = describe(
  graphOf(
    { kw: word('zebra crossing') },
    {
      strong: lesson(['kw'], { rule: strong }), weak: lesson(['kw'], { rule: 'Keep the SVG viewBox stable across variants.' }),
      retired: lesson(['kw'], { rule: strong, status: 'deprecated' }), ambient: lesson(['kw'], { rule: strong, scope: 'always' }),
      generic: lesson([], { rule: 'When a fixture needs literal markers at module top level, scan for left-anchored markers.' }),
      twin: lesson([], { rule: strong }), 10: lesson([], { rule: strong }), 9: lesson([], { rule: strong }),
    },
  ),
  [
    prompt, `${prompt} zebra crossing`, 'dots parked in the top left corner of the svg clock', 'svg', 'svg svg SVG', 'the a', '', 'SMIL css', 'css smil',
    'markers scan', 'top left markers', 'svg viewbox keep',
  ].map((keyword): Ask => [{ keyword }]).concat([[{ keyword: prompt, file: 'x.ts' }], [{ keyword: prompt, command: 'ls' }], [{ file: 'svg/clock.ts' }], [{ keyword: prompt }, { limit: 2 }, reversed]]),
);
const overlaps = describe(
  graphOf({}, Object.fromEntries([2, 3, 4, 5, 6].map((n) => [`l${n}`, lesson([], { rule: `${shared.slice(0, n).join(' ')} rule.` })]))),
  [[{ keyword: prompt }], [{ keyword: 'svg clock' }], [{ keyword: 'corner parked svg' }]],
);
const empty = describe(graphOf({}, {}), [[{ file: 'src/a.ts' }], [{ keyword: 'two words' }]], [['a', 'file:src/a.ts']]);

// ---- Random graphs in which rules, paths and triggers share their words.
const words = [
  'lock', 'graph', 'merge', 'recall', 'hook', 'test', 'git', 'commit', 'config', 'path', 'windows', 'cache', 'token', 'index', 'lessons', 'cli', 'docs', 'guard',
  'web', 'Leave', 'README', 'the', 'a', 'of', 'must', 'never', 'before', 'top', 'use', '2', 'v2', 'é',
];
const folders = ['src', 'src/lessons', 'src/lessons', 'src/cli', 'src/cli/commands', 'tests/unit', 'docs', '.github/workflows', 'packages/web/src'];
const names = ['index.ts', 'recall.ts', 'merge-graph.ts', 'lock.test.ts', 'README.md', 'package.json', 'ci.yml', 'useLeaveGuard.tsx', 'lessons-cache.ts'];
const sentence = (least: number, more: number): string => many(least + int(more), () => pick(words)).join(pick([' ', ' ', ' ', '-']));
const file = (): string => (int(8) ? `${pick(folders)}/${pick(names)}` : pick(names));
const command = (): string =>
  `${pick(['git', 'git', 'pnpm', 'npx', 'rm', 'node'])} ${pick(['commit', 'add', 'test', 'run', 'push', '-rf'])}${pick(['', ' -m "wip"', ' --force', ` ${file()}`, ' && git status'])}`;
const makers: (() => Obj)[] = [
  () => glob(file()), () => glob(`${pick(folders)}/**`), () => glob(`${pick(folders)}/*.ts`), () => glob(`${pick(['**', 'src/**'])}/${pick(names)}`),
  () => glob(pick(['**/*.md', '**/*.{ts,tsx}', '{src,tests}/**/*lock*', 'src/*/[a-m]*.ts', '**', './src/**', 'src\\cli', 'src/+(a|b)/**'])),
  () => glob(`!${pick(folders)}/**`), () => word(sentence(1, 1)), () => word(sentence(1, 2)), () => word(sentence(2, 2)), () => word(pick(['leave guard', 'merge graph', 'the lock'])),
  () => run(`\\b${pick(['git', 'pnpm', 'rm'])}\\b`), () => run(`^${pick(['git', 'pnpm', 'npx'])} (${pick(['commit', 'test'])}|${pick(['add', 'run'])})`),
  () => run(pick(['--force', 'commit.*-m', '.*', '(', '(?!x)git', '\\.ts\\b', 'src/lessons/'])),
];
const randomGraph = (): Obj => {
  const triggers = Object.fromEntries(many(3 + int(28), (i) => [pick([`g${i}`, `k${i}`, String(int(50))]), pick(makers)()]));
  const ids = [...Object.keys(triggers), 'gone'];
  const lessons = many(5 + int(56), (i): [string, Obj] => [
    pick([`l${i}`, `l${i}`, `a-${i}`, String(int(200))]),
    lesson(some(4, () => pick(ids)), {
      rule: `${sentence(1, 16)}.`, topics: many(1 + int(3), () => pick(['t', 'git', 'cli', 'hooks', '7'])), createdAt: pick(dates),
      status: pick(['active', 'active', 'active', 'active', 'active', 'active', 'deprecated', 'superseded']), ...(int(12) ? {} : { scope: 'always' }),
    }),
  ]);
  return graphOf(triggers, Object.fromEntries(lessons));
};
const queries: (() => Query)[] = [
  () => ({ file: file() }), () => ({ file: file() }), () => ({ command: command() }), () => ({ command: command() }), () => ({ keyword: sentence(1, 9) }),
  () => ({ keyword: sentence(1, 9) }), () => ({ file: file(), command: command() }), () => ({ file: file(), keyword: sentence(1, 9) }),
  () => ({ command: command(), keyword: sentence(1, 9) }), () => ({ file: file(), command: command(), keyword: sentence(1, 9) }),
];
const randomAsk = (query: Query, ids: string[]): Ask => [
  query,
  {
    limit: maybe(() => pick([0, 1, 2, 3, 5, 10])), maxTokens: maybe(() => pick([0, 1, 8, 20, 45, 1200])),
    effectiveness: maybe(() => Object.fromEntries(some(8, () => [pick(ids), pick([0, 0.25, 1 / 3, 0.5, 1 - 1 / 3, 1])]))),
  },
  int(3) ? undefined : (found) => reversed(found.filter(() => int(4))),
];
const randomCase = (): Obj => {
  const graph = randomGraph();
  const ids = [...Object.keys(graph.lessons), 'gone'];
  const key = (): string => pick([() => `file:${file()}`, () => `file:${file()}`, () => `cmd:${command()}`, () => `cmd:${command()}`, () => pick(['none', 'cmd:', 'file:'])])();
  return describe(graph, queries.map((query) => randomAsk(query(), ids)), many(12, () => [pick(ids), key()]));
};

// ---- All patterns of a kind share one amount of work. `times` is the longest text for which the last one still matches.
const costly = {
  command: many(10, (i) => run(`a{1,${90 + i}}b`)),
  file: many(12, (i) => glob(`${'*a'.repeat(40 - i)}*z*.md`)),
};
const working = graphOf(
  {
    ...Object.fromEntries(costly.command.map((trigger, i) => [`c${i}`, trigger])), ...Object.fromEntries(costly.file.map((trigger, i) => [`f${i}`, trigger])),
    'last-command': run('\\bend\\b'), 'last-file': glob('**/*.md'), word: word('end md'), 5: run('end'), 6: glob('*.md'),
  },
  { command: lesson([...costly.command.keys()].map((i) => `c${i}`).concat('last-command')), file: lesson([...costly.file.keys()].map((i) => `f${i}`).concat('last-file')) },
);
const work = ([field, end, prefix, other]: [field: 'command' | 'file', end: string, prefix: string, other: Query]): Obj => {
  const at = (times: number): Obj => {
    const text = 'a'.repeat(times) + end;
    return { hits: [...collectMatchedTriggerIds(working, { ...other, [field]: text })].sort(), own: createActionMatcher(working)(field, prefix + text) };
  };
  let [times, above] = [1, 4000];
  while (above - times > 1) {
    const middle = (times + above) >> 1;
    if (at(middle).hits.includes(`last-${field}`)) times = middle;
    else above = middle;
  }
  return { field, end, prefix, other, times, enough: at(times), short: at(times + 1) };
};

// ---- Each word of the host's own text beside one that counts: only the generic ones are not enough.
const listed = readFileSync(resolve(process.argv[3] ?? '.', 'src/lessons/lexical-retrieval.ts'), 'utf8').toLowerCase().match(/[a-z]+/g)!;
const reaches = (w: string): boolean => matchLessons(graphOf({}, { l: lesson([], { rule: `${w} zebra` }) }), { keyword: `${w} zebra` }).lexicalCount === 1;
const tried = [...new Set(listed)].map((w) => [w, reaches(w)]);

const keys = ['file:src/a.ts', 'file:', 'file', 'cmd:git commit', 'cmd:', 'cmd', 'cmd: ', 'none', '', 'FILE:x', ' file:x', 'file:cmd:x', 'cmd:file:x', 'cmd:\u{1f600}'];

// ---- Queries about a real graph: its files, the scripts of its project and phrases of its rules.
const real = (path: string): Obj => {
  const graph = JSON.parse(readFileSync(path, 'utf8'));
  const root = resolve(path, '../../..');
  const files: string[] = [...listProjectFiles(root)];
  const { scripts } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  const rules = Object.values<Obj>(graph.lessons).map((l) => l.rule as string);
  const quoted = rules.flatMap((rule) => [...rule.matchAll(/`([^`]+)`/g)].map((m) => m[1]!));
  const ids = [...Object.keys(graph.lessons), 'gone'];
  const phrase = (): string => {
    const list = pick(rules).split(' ');
    const from = int(list.length);
    return list.slice(from, from + 1 + int(14)).join(' ');
  };
  const typed = (): string => pick([
    () => `pnpm ${pick(Object.keys(scripts))}`, () => pick(Object.values<string>(scripts)), () => pick(quoted), () => `npx vitest run ${pick(files)}`,
    () => `git add ${pick(files)} && git commit -m "${phrase()}"`, () => `rm -rf ${pick(files)}`, () => `node dist/cli.js lessons query --file ${pick(files)}`,
  ])();
  const about = (): Query => pick<() => Query>([
    () => ({ file: pick(files) }), () => ({ file: pick(files) }), () => ({ command: typed() }), () => ({ command: typed() }), () => ({ keyword: phrase() }),
    () => ({ file: pick(files), keyword: phrase() }), () => ({ file: pick(files), command: typed() }),
  ])();
  const actions = many(cases / 4, (): [string, string] => [pick(ids), int(2) ? `file:${pick(files)}` : `cmd:${typed()}`]);
  return describe(graph, many(cases / 8, () => randomAsk(about(), ids)), actions);
};

save({
  cases: [kinds, narrow, signals, ties, caps, wording, overlaps, empty, ...many(cases / 20, randomCase), ...(process.env.GRAPH ? [real(process.env.GRAPH)] : [])],
  work: { graph: working, runs: [work(['command', ' end', 'cmd:', { file: 'x.md' }]), work(['file', '.md', 'file:', { command: 'echo end' }])] },
  words: tried,
  keys: keys.map((key) => [key, queryFromContextKey(key)]),
});
