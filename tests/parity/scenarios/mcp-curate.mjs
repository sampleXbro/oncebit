// lessons_topics, lessons_show and lessons_deprecate; every tool on graphs that change, break or are of an old kind.
import { CONFIG, GRAPH, call, graph, lessons, mcp, told } from '../steps.mjs';

const REPO = { '.git': { dir: true }, 'src/a.ts': '' };
const SRC = { files: ['src/**'] };
const show = (topic) => call('show', { topic });
const retire = (id, by) => call('deprecate', { id, ...(by === undefined ? {} : { superseded_by: by }) });
/** Lessons `<name>00`, `<name>01`, ... in a topic of their own. */
const two = (i) => String(i).padStart(2, '0');
const row = (name, rules) => Object.fromEntries(rules.map((rule, i) => [`${name}${two(i)}`, [rule, name, { files: ['big/**'] }]]));
const fourteen = (rule) => Array.from({ length: 14 }, (_, i) => rule(two(i)));

/** Ids are out of order; a topic and a lesson share the id `zeta`. */
const SHELF = graph({
  third: ['Third.', 'zeta', SRC],
  first: ['First.', 'zeta', { ...SRC, keywords: ['one'] }, { evidence: ['commit:1', 'x'], rationale: 'Why.', topics: ['zeta', 'alpha'] }],
  second: ['Second “quoted” ✓\n<b>.', 'zeta', SRC],
  zeta: ['Named like the topic.', 'alpha', { commands: ['\\bls\\b'] }], old: ['Old.', 'alpha', SRC, { status: 'superseded', supersededBy: 'first' }],
  older: ['Older.', 'alpha', SRC, { status: 'superseded', supersededBy: 'old' }],
  dep: ['Retired.', 'alpha', SRC, { status: 'deprecated' }], all: ['Always.', 'alpha', {}, { scope: 'always' }],
  // An answer has room for 32,000 characters: the last but one is one too long, then the last is left out too.
  ...row('big', ['x'.repeat(2500), ...fourteen((n) => n.padEnd(2000, 'y')), 'z'.repeat(1995), '6 more', '1']),
  // An emoji counts once for the length of a rule and twice for the room, which `thirteen more` fills to the end.
  ...row('wide', ['🙂'.repeat(2001), ...fourteen((n) => n + '🙂'.repeat(999)), 'thirteen more', '1']),
});
Object.assign(SHELF.topics, { zeta: { summary: 'Z '.repeat(1200) }, empty: { summary: 'Nothing here.' } });

const EVERY = [
  call('query', { file: 'src/a.ts', no_dedup: true }), call('topics'), show('one'),
  call('add', { rule: 'New rule.', topic: 'one', trigger_file: 'src/a.ts' }), retire('a'),
];
/** Put this in the place of the graph while the server runs; `on` then calls every tool and looks at the file. */
const put = (content) => ({ step: { files: { [GRAPH]: null, [`./${GRAPH}`]: content } } });
const on = (content) => [put(content), ...EVERY, { step: { sh: `cat ${GRAPH}` } }];
const SMALL = graph({ a: ['Rule A.', 'one', SRC], b: ['Rule B.', 'one', SRC] });

const INDEX = '.agentsmesh/lessons/index.yaml';
const cluster = (file) => `version: 1
clusters:
  - topic: one
    file: ${file}
    summary: Old topic.
    triggers: { file_globs: ['src/**'], command_patterns: [], keywords: [] }
`;
/** The files of a store from before lessons.json. */
const TOPIC = '.agentsmesh/lessons/topics/one.md';
const OLD = { [GRAPH]: null, [INDEX]: cluster(TOPIC), [TOPIC]: '# One\n\n## Rules\n\n- Old rule.\n' };
const LIST = { step: { sh: 'find .agentsmesh | sort' } };

export default [
  {
    name: 'topics, a topic, a lesson, retiring and replacing',
    files: { ...REPO, [GRAPH]: SHELF },
    steps: [
      mcp([
        call('topics'), call('topics', {}),
        ...['zeta', 'alpha', 'empty', 'first', 'all', 'old', 'dep', 'big', 'big17', 'wide', 'wide16', 'ZETA', 'nope', ' '].map(show),
        show('/etc/hosts'), show(' /etc/hosts'),
        retire('nope'), retire('first', 'nope'), retire('/etc/hosts'), retire('first', ' /etc/hosts'), retire('first', 'first'),
        retire('first', 'dep'), retire('first', 'old'), retire('Third'),
        retire('third'), retire('third'), retire('third', 'second'), show('third'), retire('third'), show('third'),
        call('query', { file: 'src/a.ts', keyword: 'one' }),
        retire('first', 'second'), show('old'), show('older'), retire('second'), show('alpha'), retire('old', 'all'), retire('all'),
        call('query', { always: true, file: 'src/a.ts' }), call('topics'),
      ], {
        expect: told(
          '"omitted":2', '"omitted":1}', '"code":"SELF_SUPERSEDED"', '"codes":["INACTIVE_SUPERSEDER","SUPERSEDE_CYCLE"]',
          'McpError refuses absolute fs path', '{"id":"first","status":"superseded","supersededBy":"second"}',
        ),
      }),
      lessons('validate'), lessons('show', 'zeta', '--json'),
    ],
  },
  {
    name: 'a graph that others change or break between two calls',
    files: { ...REPO, [CONFIG]: { telemetry: true }, [GRAPH]: SMALL },
    steps: [
      mcp([
        ...EVERY.slice(0, 3), put(graph({ c: ['Rule C.', 'two', SRC] })), ...EVERY,
        { step: lessons('add', 'Rule D.', '--topic', 'two', '--trigger-file', 'src/a.ts') }, show('two'), EVERY[0],
        { step: lessons('deprecate', 'c') }, EVERY[0],
        ...on('{\n<<<<<<< HEAD\n  "a": 1\n=======\n  "a": 2\n>>>>>>> other\n}\n'), ...on('{ "version": 2, '), ...on(''),
        ...on({ ...SMALL, lessons: { a: { rule: '' } }, topics: [] }), ...on('null'), ...on({ ...SMALL, version: 99 }),
        ...on({ ...SMALL, version: 1 }),
        put({ dir: true }), ...EVERY, put(SMALL), ...[0o000, 0o444, 0o644].flatMap((bits) => [{ step: { mode: { [GRAPH]: bits } } }, ...EVERY]),
        call('query', { always: true }), put(null), ...EVERY,
      ], {
        expect: told(
          '"warning":"recall returned no lessons: ', '"code":"MERGE_CONFLICT"', '"code":"CORRUPT_GRAPH"', '"code":"SCHEMA_INVALID"',
          '"code":"NEWER_GRAPH_VERSION"', 'is read-only, so nothing was saved', 'oncebit: recall returned no lessons',
        ),
      }),
      lessons('stats'),
    ],
  },
  {
    name: 'a store of the old kind, whole and broken',
    files: REPO,
    steps: [
      mcp([
        ...[...EVERY.slice(0, 4), retire('one-rule-1'), call('query', { always: true })].flatMap((request) =>
          [{ step: { files: OLD } }, request, LIST, call('topics')]),
        ...['version: 1\nclusters: [\n', cluster('../outside.md'), cluster(TOPIC), 'version: 1\nclusters: []\n'].flatMap((index) =>
          [{ step: { files: { [GRAPH]: null, [INDEX]: index } } }, ...EVERY, call('query', { always: true }), LIST]),
      ], {
        expect: told(
          '{"id":"one-rule-1","rule":"Old rule."}', '"id":"one-new-rule"', '{"id":"one-rule-1","status":"deprecated"',
          'could not be migrated: Flow sequence', '"code":"IO_ERROR","message":"Legacy topic file path is outside', 'Legacy topic file is missing',
        ),
      }),
      lessons('validate'),
    ],
  },
];
