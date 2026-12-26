// Writes tests/golden/mcp-tools.json: random projects, and what the lessons tools of AgentsMesh answer there to
// a row of calls. Each project gets one server, so what a call changes or remembers shows in the next answers.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { cases, random, rename, save } from './host.mjs';
import { call, record } from './mcp-parts.mjs';

const { int, pick, text } = random(Number(process.env.SEED ?? 11));
const chance = (percent: number) => int(100) < percent;
const some = <T,>(list: T[], max: number) => Array.from({ length: int(max + 1) }, () => pick(list));
const unique = <T,>(list: T[]) => [...new Set(list)];

const GRAPH = '.agentsmesh/lessons/lessons.json';
const CONFIG = '.agentsmesh/lessons/config.json';
const FILES = { 'src/a.ts': 'a', 'src/api/user.ts': 'b', 'docs/guide.md': 'c', 'package.json': '{}' };

const TOPICS = ['testing', 'git', 'build-steps', 'a1', '10', '9'];
const WORDS = ['always', 'run', 'the', 'tests', 'before', 'a', 'commit', 'never', 'edit', 'generated', 'files', 'by', 'hand', 'user', 'api', 'é', '😀', '\n', '"x"', '`y`'];
const TRIGGERS: Record<string, string[]> = {
  file_glob: ['src/**/*.ts', 'src/a.ts', 'docs/**', '**/*.md', 'package.json', 'src/api/{user,team}.ts', 'lib/old.ts'],
  command_pattern: ['\\bgit commit\\b', '\\bnpm test\\b', '^git push', '\\brm\\b', 'cargo (build|test)'],
  keyword: ['commit', 'generated files', 'api', 'user tests', 'rollback'],
};
const QUERY = {
  file: ['src/a.ts', 'src/api/user.ts', './docs/guide.md', 'lib/none.rs', '/etc/x', ''],
  command: ['git commit -m x', 'npm test', 'git push origin main', 'ls', 'cd src && rm -r out', ''],
  keyword: ['commit the generated files', 'user api', 'nothing here', 'tests before commit', ''],
};
const rule = () => {
  const words = Array.from({ length: 3 + int(9) }, () => pick(WORDS)).join(' ');
  return chance(4) ? `${words} ${'x'.repeat(1500 + int(2000))}` : words;
};

function someGraph() {
  const topics = Object.fromEntries(unique([pick(TOPICS), ...some(TOPICS, 4)]).map((id) => [id, { summary: chance(5) ? 'x'.repeat(2100) : `About ${id}.` }]));
  const triggers: Record<string, unknown> = {};
  for (const [kind, patterns] of Object.entries(TRIGGERS)) {
    for (const [i, pattern] of patterns.entries()) if (chance(60)) triggers[`t-${kind.slice(0, 2)}-${i}`] = { kind, pattern };
  }
  const ids = unique(Array.from({ length: 1 + int(8) }, (_, i) => pick([`lesson-${i}`, `${100 - i}`, `z-${i}`, `testing-${text(['a', 'b'], 3)}`])));
  const lessons = Object.fromEntries(ids.map((id) => {
    const status = pick(['active', 'active', 'active', 'active', 'deprecated', 'superseded']);
    const always = chance(15);
    return [id, {
      rule: rule(), topics: unique([pick(Object.keys(topics)), ...some(Object.keys(topics), 1)]),
      triggers: always ? [] : unique([...some(Object.keys(triggers), 3)]), evidence: some(['commit:abc', 'lesson:x', 'a b'], 2),
      status, createdAt: `2026-0${1 + int(9)}-1${int(10)}`, ...(status === 'superseded' ? { supersededBy: pick(ids) } : {}),
      ...(always ? { scope: 'always' } : {}), ...(chance(10) ? { rationale: 'Because.' } : {}),
    }];
  }));
  return { version: 2, lessons, topics, triggers };
}

type Graph = ReturnType<typeof someGraph>;

const project = (graph: unknown, config?: object) => ({
  ...FILES, '.git/HEAD': 'x', [GRAPH]: typeof graph === 'string' ? graph : JSON.stringify(graph), ...(config ? { [CONFIG]: JSON.stringify(config) } : {}),
});
/** Long runs of one letter are written as `<x*900>`, and the date of a new lesson as a word. */
const today = new Date().toISOString().slice(0, 10);
const short = (long: string) => long.replace(/x{20,}/g, (run) => `<x*${run.length}>`).replaceAll(`"createdAt":"${today}"`, '"createdAt":"TODAY"');

/** What a tool said; a failure starts with an exclamation mark. */
function said(answer: string) {
  const { result } = JSON.parse(answer);
  return `${result.isError ? '! ' : ''}${rename(result.content[0].text)}`;
}

/** What the calls are answered in a project with these files, and the graph that is left. */
async function ask(files: Record<string, string>, calls: object[]) {
  let graph: string | null = null;
  const lines = calls.map((one) => JSON.stringify(one));
  const answers = await record(files, lines, (folder: string) => {
    if (existsSync(join(folder, GRAPH))) graph = readFileSync(join(folder, GRAPH), 'utf8');
    if (graph !== null && graph !== files[GRAPH]) graph = short(JSON.stringify(JSON.parse(graph)));
  });
  return {
    files: Object.fromEntries(Object.entries(files).map(([name, content]) => [name, short(content)])),
    calls: answers.map(([line, [answer]]: [string, string[]]) => [JSON.parse(line).params, short(said(answer!))]),
    graph: graph === files[GRAPH] ? 'SAME' : graph,
  };
}

const show = (graph: Graph) => call('lessons_show', { topic: pick([...Object.keys(graph.topics), ...Object.keys(graph.lessons), 'none', 'a/b', ' /tmp/x']) });
const maybe = (percent: number, key: string, make: () => unknown) => (chance(percent) ? { [key]: make() } : {});

function query() {
  const target = { ...maybe(55, 'file', () => pick(QUERY.file)), ...maybe(45, chance(80) ? 'command' : 'cmd', () => pick(QUERY.command)), ...maybe(35, 'keyword', () => pick(QUERY.keyword)) };
  return call('lessons_query', {
    ...target, ...maybe(30, 'always', () => chance(85)), ...maybe(40, 'verbose', () => chance(85)), ...maybe(20, 'limit', () => 1 + int(4)),
    ...maybe(15, chance(70) ? 'max_tokens' : 'max-tokens', () => 1 + int(60)), ...maybe(40, 'session', () => pick(['auto', 's1', 's2'])),
    ...maybe(15, chance(70) ? 'no_dedup' : 'no-dedup', () => chance(80)),
  });
}

const listOrText = (list: string[]) => (chance(40) ? pick(list) : some(list, 3));
function add(graph: Graph) {
  const known = Object.values(graph.lessons).map((lesson) => lesson.rule);
  const patterns = [...TRIGGERS.command_pattern!, '.*', '(a+)+$', '('];
  const globs = [...TRIGGERS.file_glob!, '**/*', '/etc/passwd', '../x.ts', 'src/new.ts', 'src/{a,b}.ts'];
  return call('lessons_add', {
    rule: chance(15) ? pick(known) : chance(5) ? pick([' ', 'x'.repeat(2500)]) : rule(),
    topic: pick([...Object.keys(graph.topics), ...Object.keys(graph.topics), 'fresh', 'Bad Topic', '']),
    ...maybe(60, chance(80) ? 'trigger_files' : 'trigger_file', () => listOrText(globs)), ...maybe(30, chance(80) ? 'trigger_commands' : 'trigger_cmd', () => listOrText(patterns)),
    ...maybe(30, chance(80) ? 'trigger_keywords' : 'trigger_kw', () => listOrText([...TRIGGERS.keyword!, 'the', ''])),
    ...maybe(40, 'evidence', () => pick(['commit:a, lesson:b ,', ['commit:a,b', '', 'x'], '', []])), ...maybe(15, 'rationale', () => pick(['Why.', ''])),
    ...maybe(45, 'new_topic', () => chance(85)), ...maybe(40, 'topic_summary', () => pick(['A new topic.', '', ' '])), ...maybe(10, 'scope', () => 'always'),
  });
}
const deprecate = (graph: Graph) => {
  const ids = [...Object.keys(graph.lessons), ...Object.keys(graph.lessons), 'none', ' /tmp/x'];
  return call('lessons_deprecate', { id: pick(ids), ...maybe(50, 'superseded_by', () => pick(ids)) });
};
const rounds = (part: number) => Array.from({ length: Math.ceil(cases / part) }, someGraph);

const shows = [];
for (const graph of rounds(30)) shows.push(await ask(project(graph), [call('lessons_topics'), ...Array.from({ length: 6 }, () => show(graph))]));
// More rules than one answer may carry.
const many = someGraph();
many.topics = { all: { summary: 'All.' }, none: { summary: 'None.' } };
many.lessons = Object.fromEntries(Array.from({ length: 40 }, (_, i) => [`l-${i}`, {
  ...Object.values(many.lessons)[0]!, topics: ['all'], triggers: i % 2 ? ['t-1'] : [], ...(i % 2 ? {} : { scope: 'always' }), status: 'active', rule: `${i} ${'x'.repeat(pick([900, 1500, 2500]))}`,
}]));
many.triggers = { 't-1': { kind: 'file_glob', pattern: 'src/**' } };
shows.push(await ask(project(many), [call('lessons_topics'), call('lessons_show', { topic: 'all' }), call('lessons_show', { topic: 'none' }), call('lessons_show', { topic: 'l-39' })]));

const recalls = [];
for (const graph of rounds(20)) recalls.push(await ask(project(graph, chance(30) ? { recallLimit: 2, telemetry: chance(50) } : undefined), Array.from({ length: 8 }, query)));
recalls.push(await ask(project(many), [
  call('lessons_query', { file: 'src/a.ts', limit: 40, max_tokens: 1e15 }), call('lessons_query', { file: 'src/a.ts', limit: 40, max_tokens: 1e15 }),
  call('lessons_query', { file: 'src/a.ts', always: true, limit: 40, 'max-tokens': 1e15, no_dedup: true }), call('lessons_query', { always: true, verbose: true, session: 'other' }),
]));

const broken = [];
const EVERY = [
  call('lessons_topics'), call('lessons_show', { topic: 'x' }), call('lessons_query', { file: 'src/a.ts' }), call('lessons_query', { always: true }),
  call('lessons_add', { rule: 'New rule.', topic: 'x', new_topic: true, topic_summary: 'X.', trigger_files: 'src/a.ts' }), call('lessons_deprecate', { id: 'x' }),
];
const good = JSON.stringify({
  version: 2, topics: { x: { summary: 'About x.' } }, triggers: { 't-1': { kind: 'file_glob', pattern: 'src/**' } },
  lessons: { x: { rule: 'Rule.', topics: ['x'], triggers: ['t-1'], evidence: [], status: 'active', createdAt: '2026-01-01' } },
}, null, 2);
for (const text of [
  '{ "version": 2, ', '', 'null', '[]', '{}', `<<<<<<< HEAD\n${good}\n=======\n{}\n>>>>>>> other\n`, '{"version":3}', '{"version":7.5,"lessons":{}}', good.replace('"version": 2', '"version": 1'),
  good.replace('"summary": "', '"summary": "", "x": "'), good.replaceAll('"status"', '"state"'), `\uFEFF${good}`,
]) broken.push(await ask(project(text), EVERY));

const writes = [];
for (const graph of rounds(18)) {
  const calls = Array.from({ length: 7 }, () => pick([add, add, add, deprecate, show, () => call('lessons_topics'), query])(graph));
  writes.push(await ask(project(graph, chance(30) ? { autoPrune: true } : undefined), calls));
}
// A project without a graph, and what a retired lesson with successors becomes.
writes.push(await ask({ ...FILES, '.git/HEAD': 'x' }, [...EVERY, call('lessons_topics'), call('lessons_query', { file: 'src/a.ts' })]));

// Lists with blanks, and a lesson that three retired ones point to.
const chain = JSON.parse(good);
for (const id of ['old-1', 'old-2', 'old-3']) chain.lessons[id] = { ...chain.lessons.x, rule: `Rule ${id}.`, status: 'superseded', supersededBy: 'x' };
chain.lessons.gone = { ...chain.lessons.x, rule: 'Gone.', status: 'deprecated' };
const blanks = { topic: 'x', trigger_files: ['', 'src/a.ts', ''] };
writes.push(await ask(project(chain, { telemetry: true }), [
  call('lessons_add', { rule: 'Text evidence.', ...blanks, evidence: ' commit:1 , x,,x ' }), call('lessons_add', { rule: 'List evidence.', ...blanks, evidence: ['', 'a,b', ' c '] }),
  call('lessons_add', { rule: 'Only blanks.', topic: 'x', trigger_file: '', trigger_kw: ['', ''] }),
  call('lessons_deprecate', { id: 'x', superseded_by: 'gone' }), call('lessons_deprecate', { id: 'x' }), call('lessons_show', { topic: 'old-1' }),
]));
// An old store that cannot be imported.
const oldStore = { ...FILES, '.git/HEAD': 'x', '.agentsmesh/lessons/index.yaml': 'version: 2\n' };
for (const more of [{}, { always: true }]) broken.push(await ask(oldStore, [call('lessons_query', { file: 'src/a.ts', ...more }), call('lessons_query', { always: true }), ...EVERY]));

save({ shows, recalls, broken, writes });
