// The MCP server itself: greeting, list of tools, requests of every kind, broken input, wrong calls.
import { CONFIG, GRAPH, answers, call, graph, has, lacks, lessons, mcp, says, stream, told } from '../steps.mjs';

const REPO = { '.git': { dir: true }, 'src/a.ts': '' };
const STORE = { [GRAPH]: graph({ a: ['Rule A.', 'one', { files: ['src/**'] }] }) };
const INDEX = '.agentsmesh/lessons/index.yaml';
const [ACTIVE, NONE] = ['## Lessons (BLOCKING)', 'No lessons exist here yet'];
/** The greeting of a server that starts with these files must have this text. */
const greets = (text, files = {}, options = {}) => ({ ...mcp([], options), files, expect: has(text) });

/** In a project the host offers all its tools, ours only those for lessons (a decision). */
const inProject = (() => {
  const step = mcp([{ method: 'tools/list' }]);
  const view = (text, key) => {
    if (key !== 'stdout') return text;
    const [hello, { result }] = answers(step.view(text));
    return JSON.stringify([hello, result.tools.filter(({ name }) => name.startsWith('lessons_'))], null, 1);
  };
  return { ...step, view, files: { 'agentsmesh.yaml': 'version: 1\n' }, expect: has(NONE, '"name": "lessons_deprecate"') };
})();

const HELLO = { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'x', version: '1' } };
const ask = (id, method, params) => JSON.stringify({ jsonrpc: '2.0', id, method, params });
const LATE = { rule: 'Late rule.', topic: 'one', trigger_file: 'src/x.ts' };
const learn = (id, rule) => ask(id, 'tools/call', { name: 'lessons_add', arguments: { rule, topic: 'one', trigger_kw: rule } });
const cancel = (requestId) => JSON.stringify({ jsonrpc: '2.0', method: 'notifications/cancelled', params: { requestId } });
const long = (size) => `${ask(1, 'ping', { x: 'x'.repeat(size) })}\n${ask(2, 'ping')}\n`;
/** A server may answer in any order, each answer has its id. */
const sorted = (text) => {
  const step = stream(text);
  return { ...step, view: (out) => step.view(out).split('\n').sort().join('\n') };
};
const raw = (id, message) => ({ raw: typeof message === 'string' ? message : JSON.stringify(message), ...(id === undefined ? {} : { id }) });

export default [
  {
    name: 'greeting, tools and requests in a plain repository',
    files: { ...REPO, ...STORE },
    steps: [
      mcp([
        { method: 'tools/list' }, { method: 'tools/list', params: { cursor: 'x', _meta: { a: 1 } } }, { method: 'tools/list', params: { cursor: 5 } },
        { method: 'ping' }, { method: 'ping', params: { x: 1 } }, { method: 'ping', params: { task: {} } },
        { method: 'nope' }, { method: 'prompts/list' }, { method: 'tasks/list' }, { method: 'tools/lists' }, { method: '' },
        { method: 'initialize', params: { protocolVersion: '2024-11-05', capabilities: {}, clientInfo: { name: 'x', version: '1' } } },
        { method: 'initialize', params: { protocolVersion: '1999-01-01', capabilities: { roots: {} }, clientInfo: { name: 'x', version: '1' } } },
        { method: 'initialize', params: {} }, { method: 'initialize' }, { method: 'logging/setLevel', params: { level: 'debug' } },
        raw('text', { jsonrpc: '2.0', id: 'text', method: 'ping' }), raw('', { jsonrpc: '2.0', id: '', method: 'ping' }),
        raw(-7, { jsonrpc: '2.0', id: -7, method: 'nope', params: {} }),
        raw(undefined, { jsonrpc: '2.0', method: 'notifications/cancelled', params: { requestId: 99, reason: 'x' } }),
        raw(undefined, { jsonrpc: '2.0', method: 'notifications/unknown' }),
        raw(undefined, { jsonrpc: '2.0', id: 50, result: {} }), raw(undefined, { jsonrpc: '2.0', id: 51, error: { code: 1, message: 'x' } }),
        call('query', { file: 'src/a.ts' }),
      ], {
        expect: told('Method not found', '"protocolVersion": "2025-11-25"', '{"lessons":[{"id":"a","rule":"Rule A."}],"totalMatches":1}'),
      }),
    ],
  },
  {
    name: 'calls that the client cancels run, but get no answer',
    files: { ...REPO, ...STORE },
    steps: [
      lacks(says(stream([
        learn(1, 'First'), learn(2, 'Second'), cancel(2), learn('text', 'Third'), cancel('text'), learn(3, 'Fourth'), cancel('3'), cancel(99),
        // An empty id is no id for the MCP library. The second call with an id takes the cancel.
        learn(0, 'Fifth'), cancel(0), learn('', 'Sixth'), cancel(''), learn(4, 'Seventh'), learn(4, 'Eighth'), cancel(4), cancel(null), '',
      ].join('\n')), 'one-first', 'one-fourth', 'one-fifth', 'one-sixth', 'one-seventh'), 'one-second', 'one-third', 'one-eighth'),
      says(lessons('show', 'one'), 'Second', 'Third', 'Eighth'),
    ],
  },
  {
    name: 'a raw stream: broken lines, line ends, bad bytes, long lines, end of input',
    files: { ...REPO, ...STORE },
    steps: [
      sorted([
        'no json', '', '   ', '{"jsonrpc":"2.0","id":1,', '[]', '5', '"text"', 'null', 'true', '{}', ask(1, 'ping'), `${ask(2, 'ping')}\r`,
        `  ${ask(3, 'ping')}  `, `\ufeff${ask(4, 'ping')}`,
        `[${ask(5, 'ping')},${ask(6, 'ping')}]`, '{"id":7,"method":"ping"}', '{"jsonrpc":"1.0","id":8,"method":"ping"}',
        '{"jsonrpc":"2.0","id":null,"method":"ping"}', '{"jsonrpc":"2.0","id":9.5,"method":"ping"}',
        '{"jsonrpc":"2.0","id":true,"method":"ping"}', '{"jsonrpc":"2.0","id":10,"method":"ping","extra":1}', '{"jsonrpc":"2.0","id":11,"method":5}',
        '{"jsonrpc":"2.0","id":12}', '{"jsonrpc":"2.0","id":13,"method":"ping","params":[]}',
        '{"jsonrpc":"2.0","id":14,"method":"ping","params":null}', '{"jsonrpc":"2.0","method":"ping"}', `${ask(15, 'ping')}${ask(16, 'ping')}`,
        `${ask(17, 'ping')} x`, '{"jsonrpc":"2.0","id":18,"method":"ping","id":19}',
        '{"jsonrpc":"2.0","id":9007199254740993,"method":"ping"}', '{"jsonrpc":"2.0","id":1e3,"method":"ping"}',
        '{"jsonrpc":"2.0","id":"\\u00e9 \\ud83d\\ude00","method":"ping"}',
        ask(20, 'tools/call', { name: 'lessons_query', arguments: { file: 'src/a.ts' } }), ask(21, 'initialize', HELLO),
        ask(22, 'tools/call', { name: 'lessons_topics' }), ask(23, 'ping'),
      ].join('\n')),
      sorted(Buffer.concat([Buffer.from('{"jsonrpc":"2.0","id":"a'), Buffer.from([0xff, 0xfe]), Buffer.from(`b","method":"ping"}\n${ask(2, 'ping')}\n`)])),
      sorted(long(10 * 1024 * 1024 - 1000)), sorted(`${ask(3, 'ping')}\n${long(10 * 1024 * 1024 + 1000)}`), stream(''), stream('\n'),
      // The input ends while a call still runs.
      { ...stream(`${ask(1, 'tools/call', { name: 'lessons_add', arguments: LATE })}\n`), expect: has('one-late-rule') },
    ],
  },
  {
    name: 'instructions with lessons, without them, and with a broken graph',
    files: { 'src/a.ts': '' },
    steps: [
      greets(NONE), inProject, greets(NONE, { '.git': { dir: true }, 'agentsmesh.yaml': null, [INDEX]: 'version: 1\nclusters: []\n' }),
      greets(ACTIVE, { [CONFIG]: '{}' }), greets(ACTIVE, { [CONFIG]: null, [GRAPH]: '{ broken' }, { cwd: 'src' }),
      greets(NONE, {}, { env: { HOME: '{root}' } }),
    ],
  },
  {
    name: 'calls with wrong names, wrong types, missing and unknown arguments',
    files: { ...REPO, ...STORE },
    steps: [
      mcp([
        { tool: 'nope', args: {} }, { tool: 'lessons_quer', args: { file: 'a' } }, { tool: 'Lessons_Query' }, { tool: '' }, { tool: 'query' },
        { tool: '/etc/passwd' },
        { method: 'tools/call', params: {} }, { method: 'tools/call' }, { method: 'tools/call', params: { name: 5 } },
        { method: 'tools/call', params: { name: 'lessons_topics', arguments: [] } },
        { method: 'tools/call', params: { name: 'lessons_topics', arguments: 'x' } },
        { method: 'tools/call', params: { name: 'lessons_topics', arguments: null } },
        { method: 'tools/call', params: { name: 'lessons_topics', arguments: {}, more: 1, _meta: { progressToken: 1 } } },
        { method: 'tools/call', params: { name: 'lessons_topics', task: { ttl: 5 } } }, { method: 'tools/call', params: { name: 'lessons_topics', task: 5 } },
        call('query'), call('query', {}), call('query', { always: false }), call('query', { limit: 3 }), call('query', { fil: 'src/a.ts' }),
        call('query', { FILE: 'src/a.ts' }), call('query', { path: 'src/a.ts' }),
        call('query', { file: 'src/a.ts', max_token: 5 }), call('query', { file: 'src/a.ts', maxTokens: 5 }),
        call('query', { file: 'src/a.ts', dedup: true }), call('query', { file: 'src/a.ts', 'no-dedupe': true, zzzzzzzz: 1 }),
        call('query', { file: 5 }), call('query', { file: null }), call('query', { file: ['src/a.ts'] }),
        call('query', { command: {}, cmd: 1, keyword: true, session: 7 }),
        call('query', { always: 'yes', verbose: 1, no_dedup: 'true', 'no-dedup': null }),
        ...[0, -1.5, 1.5, '5', null, 1e300, 9007199254740992].map((limit) => call('query', { file: 'src/a.ts', limit })),
        call('query', { file: 'src/a.ts', max_tokens: 0, 'max-tokens': 0.5 }), call('query', { file: 'src/a.ts', limit: 'x', nope: 1 }),
        call('add'), call('add', {}), call('add', { rule: '', topic: '' }), call('add', { rule: 'R.', topic: 'one', trigger_files: 5 }),
        call('add', { rule: 'R.', topic: 'one', trigger_file: ['a', 5, null] }),
        call('add', { rule: 'R.', topic: 'one', evidence: { a: 1 }, rationale: 1, new_topic: 'yes', topic_summary: [] }),
        call('add', { rule: 'R.', topic: 'one', scope: 'sometimes' }), call('add', { rule: 'R.', topic: 'one', scope: null }),
        call('add', { rule: 'R.', topic: 'one', triggers: ['src/**'] }), call('add', { rule: 'R.', topic: 'one', files: 'src/**' }),
        call('add', { rule: 'R.', topic: 'one', summary: 'S' }), call('add', { rule: 'R.', topic: 'one', 'trigger-file': 'src/**' }),
        call('topics', { x: 1 }),
        raw('order', ask('order', 'tools/call', { name: 'lessons_topics', arguments: 0 }).replace('0}', '{"b":1,"2":1,"a":1,"1":1}}')), call('show'),
        call('show', { topic: '' }), call('show', { id: 'a' }), call('show', { topic: 5, Topic: 'one' }),
        call('deprecate'), call('deprecate', { id: '' }), call('deprecate', { id: 'a', superseded_by: '' }),
        call('deprecate', { id: 'a', supersededBy: 'b' }), call('deprecate', { lesson: 'a' }), call('deprecate', { id: 'a', superseder: 'b', x: 1 }),
      ], {
        expect: told(
          'unknown tool: lessons_quer', 'provide at least one of file', 'Did you mean "max_tokens"?', 'expected string, received null',
          'Did you mean "superseded_by"?',
        ),
      }),
      { sh: `grep -c '"rule"' ${GRAPH}`, expect: has('1') },
    ],
  },
];
