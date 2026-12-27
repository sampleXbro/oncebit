// Writes tests/golden/mcp.json: what the MCP server of AgentsMesh answers to many lines, its instructions,
// its tool list, and what it does with paths and unknown names in error texts. Needs the built dist/cli.js.
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';
import { call, record, request, toolList } from './mcp-parts.mjs';

const { redactAbsolutePaths, McpError } = await load('mcp/errors');
const { nearestKey } = await load('mcp/validation-errors');
const { mcpServerInstructions } = await load('mcp/instructions');
const { int, pick, text } = random(7);
const chance = (percent: number) => int(100) < percent;

const TOOLS = await toolList();
const tools = JSON.parse(rename(JSON.stringify(TOOLS)));
const SDK = JSON.parse(readFileSync(join(import.meta.dirname, '../../../src/mcp/requests.json'), 'utf8'));

// ---- instructions -----------------------------------------------------------------------------------

const project = mkdtempSync(join(tmpdir(), 'oncebit-mcp-'));
const untold = mcpServerInstructions(project);
/** AgentsMesh always names the first lesson. We say so when the folder is in no project, as here. */
const inactive = `${untold.split('\n\n').slice(0, 2).join('\n\n')}\n\nThis folder is in no project, so nothing can be saved here. A project is a Git repository, or a folder where \`oncebit init\` ran.`;
mkdirSync(join(project, '.agentsmesh/lessons'), { recursive: true });
writeFileSync(join(project, '.agentsmesh/lessons/config.json'), '{}');
// A project without AgentsMesh has no skill with this name.
const active = mcpServerInstructions(project).replace(' Full manual: the `lessons` skill.', '');
rmSync(project, { recursive: true });

// ---- lines ------------------------------------------------------------------------------------------

const hello = (params = {}) =>
  request('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'a', version: '1' }, ...params });

const MESSAGES: unknown[] = [
  // Requests that every server answers, with ids of all kinds.
  request('ping'), request('ping', {}), request('ping', { foo: 1 }, 'x'), request('ping', undefined, ''), request('ping', undefined, 0),
  request('ping', undefined, -5), request('ping', undefined, 9007199254740991), request('ping', undefined, 'é"\n😀'),
  request('tools/list'), request('tools/list', { cursor: 'x' }), request('tools/list', { cursor: 5 }), request('tools/list', { cursor: null }),
  // Ids and shapes that make a line no message at all.
  request('ping', undefined, null), request('ping', undefined, 1.5), request('ping', undefined, 9007199254740992), request('ping', undefined, true),
  request('ping', undefined, [1]), request('ping', null), request('ping', []), request('ping', 'x'), request(5), request(null),
  { ...request('ping'), jsonrpc: '1.0' }, { ...request('ping'), jsonrpc: 2 }, { ...request('ping'), extra: 1 }, { id: 1, method: 'ping' },
  { jsonrpc: '2.0', id: 1 }, { jsonrpc: '2.0', method: 'ping' }, [request('ping')], [], {}, null, 5, 'ping', true,
  { jsonrpc: '2.0', id: 1, result: {} }, { jsonrpc: '2.0', id: 1, error: { code: 1, message: 'x' } },
  // The shared `_meta` field.
  request('ping', { _meta: null }), request('ping', { _meta: [] }), request('ping', { _meta: {} }), request('ping', { _meta: { x: 1 } }),
  request('ping', { _meta: { progressToken: 'a' } }), request('ping', { _meta: { progressToken: 7 } }), request('ping', { _meta: { progressToken: 1.5 } }),
  request('ping', { _meta: { 'io.modelcontextprotocol/related-task': { taskId: 't' } } }),
  request('ping', { _meta: { 'io.modelcontextprotocol/related-task': {} } }),
  // Tasks, which the server does not offer.
  request('ping', { task: {} }), request('ping', { task: { ttl: 5 } }), request('ping', { task: { ttl: 'x' } }), request('ping', { task: 5 }),
  request('nope', { task: {} }), request('tools/list', { task: {} }), request('tools/call', { name: 'x', task: { ttl: 1 } }),
  request('tools/call', { name: 'x', task: 5 }), request('tools/call', { name: 'x', task: null }), request('tools/call', { name: 'x', task: { ttl: null } }),
  // Methods without a handler.
  request('nope'), request(''), request('constructor'), request('PING'), request('logging/setLevel', { level: 'debug' }),
  request('prompts/list'), request('completion/complete'), request('tasks/list'), request('notifications/initialized'), request('roots/list'),
  // Notifications.
  { jsonrpc: '2.0', method: 'notifications/initialized' }, { jsonrpc: '2.0', method: 'notifications/cancelled', params: { requestId: 1 } },
  { jsonrpc: '2.0', method: 'notifications/cancelled' }, { jsonrpc: '2.0', method: 'notifications/progress', params: {} },
  { jsonrpc: '2.0', method: 'tools/call', params: { name: 'lessons_topics' } },
  // The greeting.
  ...['2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05', '2024-10-07', '2026-01-01', ''].map((protocolVersion) => hello({ protocolVersion })),
  request('initialize'), request('initialize', {}), hello({ protocolVersion: 5 }), hello({ capabilities: null }), hello({ capabilities: [] }),
  hello({ clientInfo: { name: 'a', version: 1, icons: [{ theme: 'x' }, { src: 'a', theme: 'dark', sizes: [1, 'x'] }, 5], websiteUrl: null } }),
  hello({ clientInfo: { name: 'a', title: 'A', version: '1', icons: [{ src: 'a', mimeType: 'b', sizes: ['1'], theme: 'light' }], x: 1 } }),
  hello({ capabilities: { elicitation: 5, experimental: { a: 1, b: {}, c: [], 1: 2 }, tasks: { requests: { sampling: { createMessage: 1 } } } } }),
  hello({ capabilities: { elicitation: { form: { applyDefaults: 1 }, url: [] }, roots: { listChanged: 'x' }, sampling: { context: 1, tools: {} } } }),
  hello({ capabilities: { elicitation: { form: [] }, extensions: { a: null }, experimental: [], tasks: [] } }),
  hello({ capabilities: { elicitation: {}, extensions: {}, tasks: { list: {}, cancel: {}, requests: { elicitation: { create: {} } } }, more: 1 } }),
  // Calls whose shape is wrong before any tool is looked up.
  request('tools/call'), request('tools/call', {}), request('tools/call', { name: 5, arguments: [] }), call('x', null), call('x', 'y'), call(null, {}),
  // Tools that do not exist.
  call('x'), call('/etc/passwd'), call(''), call('Lessons_query', {}), call('lessons_add '),
  // Every tool: no arguments, empty ones, unknown names, the usual mistakes.
  ...TOOLS.flatMap(({ name }) => [call(name), call(name, {}), call(name, { cmdd: 1 }), call(name, { a: 1, b: null, 1: 2 }), call(name, { '': 1 })]),
  call('lessons_query', { file: 'a.ts' }), call('lessons_query', { cmd: 'x' }), call('lessons_query', { always: true }), call('lessons_query', { always: false }),
  call('lessons_query', { keyword: 'x', limit: 3, 'max-tokens': 5, verbose: true, session: 'auto', no_dedup: false, 'no-dedup': true }),
  call('lessons_query', { limit: 0 }), call('lessons_query', { limit: -1, max_tokens: 1.5, 'max-tokens': 1e300 }), call('lessons_query', { limit: '3' }),
  call('lessons_query', { limit: 9007199254740991, file: '' }), call('lessons_query', { limit: 9007199254740992, max_tokens: -9007199254740992 }),
  call('lessons_query', { max_tokens: 0.5, tokens: 1 }), call('lessons_query', { File: 'x', 'a"b\\': 1 }), call('lessons_query', { command: null, file: [] }),
  call('lessons_add', { rule: 'r', topic: 't' }), call('lessons_add', { rule: '', topic: '' }), call('lessons_add', { rule: [], topic: {} }),
  call('lessons_add', { rule: { length: 0 }, topic: { length: 2 } }), call('lessons_add', { rule: ['x'], topic: { length: null } }),
  call('lessons_add', { rule: 'r', topic: 't', trigger_files: 'a', trigger_cmd: ['b'], evidence: [], scope: 'always', new_topic: true }),
  call('lessons_add', { rule: 'r', topic: 't', trigger_files: ['a', 1], trigger_kw: [null], evidence: 5, scope: 'x', new_topic: 'yes' }),
  call('lessons_add', { rule: 'r', topic: 't', trigger: 'x', files: 'y' }), call('lessons_add', { rule: 'r', topic: 't', scope: null, rationale: 1 }),
  call('lessons_show', { topic: 'x' }), call('lessons_show', { topic: ' /etc/passwd' }), call('lessons_show', { topic: '/etc/passwd' }),
  call('lessons_show', { topic: 'a /b/c "/d/e" (/f/g) C:\\x' }), call('lessons_show', { topic: '' }), call('lessons_show', { id: 'x' }),
  call('lessons_deprecate', { id: 'x' }), call('lessons_deprecate', { id: 'x', superseded_by: '' }), call('lessons_deprecate', { id: '', by: 'y' }),
];

const PING = JSON.stringify(request('ping'));
const RAW = [
  '', ' ', 'not json', '{', PING.slice(0, -1), `${PING}x`, `  ${PING}\t`, `${PING}\r`, `\r${PING}`, `${PING}\r\r`, `\uFEFF${PING}`, `\u00A0${PING}`,
  '{"jsonrpc":"2.0","id":1,"id":2,"method":"ping"}', '{"jsonrpc":"2.0","id":-0,"method":"ping"}', '{"jsonrpc":"2.0","id":1e2,"method":"p\\u0069ng"}',
  '{"jsonrpc":"2.0","id":1.0,"method":"ping"}', '{"jsonrpc":"2.0","id":1E400,"method":"ping"}', '{"jsonrpc":"2.0","id":01,"method":"ping"}',
  "{'jsonrpc':'2.0','id':1,'method':'ping'}", '{"jsonrpc":"2.0","id":1,"method":"ping",}', '{"jsonrpc":"2.0","id":"a\tb","method":"ping"}',
  '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x","task":{"ttl":1e999}}}',
  '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x","task":{"ttl":-1e999}}}',
  '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"lessons_query","arguments":{"file":1e999,"limit":1e999,"max_tokens":-1e999,"always":-1e999}}}',
];

/** Wrong and right values, as JSON texts where JSON can say more than JavaScript prints. */
const VALUES = [
  null, true, false, 0, 1, -1, 7, 2.5, -0.5, 1e21, 9007199254740991, 9007199254740992, -9007199254740992, '', 'a', 'always', 'x y', '5', 'é😀',
  '/etc/passwd', 'C:\\temp\\x', [], [1], ['a'], ['a', ''], ['a', null, 2], [[]], {}, { a: 1 }, { length: 0 }, { length: 3 }, { length: null },
];
const NAMES = [
  'cmdd', 'files', 'File', 'FILE', 'tokens', 'max_token', 'max-token', 'kw', 'trigger', 'trigger_commandss', 'ids', 'rulee', 'by', 'superseded',
  'topicc', 'x', '', '1', '-1', '01', 'constructor', 'length', 'a"b', 'a\\b', 'line\nbreak', 'é', '😀😀😀😀', 'summary', 'no-topic', 'dedup', 'new-topic',
];
const value = () => structuredClone(pick(VALUES));

/** Names of older versions, which both servers still take. */
const OLDER: Record<string, Record<string, object>> = {
  lessons_query: { cmd: { type: 'string' }, 'max-tokens': { type: 'integer' }, 'no-dedup': { type: 'boolean' } },
  lessons_add: { trigger_files: {}, trigger_file: {}, trigger_cmd: {}, trigger_kw: {}, rationale: { type: 'string' }, scope: { const: 'always' }, new_topic: { type: 'boolean' } },
};

/** Arguments for a tool: often right, often with something wrong in them. */
function someArguments(tool: string, schema: any) {
  const args: Record<string, unknown> = {};
  const wrong = pick([0, 0, 20, 60]);
  const older = chance(40) ? OLDER[tool] : {};
  for (const [key, field] of Object.entries<any>({ ...schema.properties, ...older })) {
    if (!chance(schema.required?.includes(key) ? 90 : 25)) continue;
    const kind = field.const ?? field.type ?? 'list';
    const right = { string: () => pick(['a', 'src/x.ts', 'git push', 'auto']), integer: () => 1 + int(50), boolean: () => chance(50), list: () => pick(['a', ['a', 'b'], []]) };
    args[key] = chance(wrong) ? value() : (right[kind as keyof typeof right] ?? (() => kind))();
  }
  for (let extra = chance(35) ? 1 + int(3) : 0; extra > 0; extra -= 1) args[pick(NAMES)] = value();
  return args;
}

/** Change one place of a message: put another value there, take it out or add a field. */
function disturb(message: any) {
  let at = message;
  for (;;) {
    const keys = Object.keys(at);
    const key = keys.length > 0 && chance(85) ? pick(keys) : pick(NAMES);
    if (at[key] !== null && typeof at[key] === 'object' && chance(70)) {
      at = at[key];
      continue;
    }
    if (chance(30)) delete at[key];
    else at[key] = chance(10) ? structuredClone(message) : value();
    return;
  }
}

/** Every field of a message shape, so that `disturb` can reach it. */
function fill(schema: any): any {
  if (schema.const !== undefined) return schema.const;
  if (schema.anyOf ?? schema.allOf) return fill((schema.anyOf ?? schema.allOf)[0]);
  if (schema.enum) return pick(schema.enum);
  if (schema.type === 'object') {
    const fields = Object.entries<any>(schema.properties ?? { a: schema.additionalProperties ?? {} });
    return Object.fromEntries(fields.filter(([key]) => key !== 'task' && chance(schema.required?.includes(key) ? 97 : 40)).map(([key, part]) => [key, fill(part)]));
  }
  if (schema.type === 'array') return [fill(schema.items)];
  const samples: Record<string, unknown> = { string: pick(['a', '2025-03-26', 'x']), number: 5, integer: 3, boolean: true };
  return Array.isArray(schema.type) ? {} : (samples[schema.type] ?? 1);
}

function someMessage() {
  const shape = pick([...Object.values<any>(SDK.methods), SDK.cancelled]);
  const message = { ...(chance(95) ? { jsonrpc: '2.0' } : {}), ...(shape === SDK.cancelled ? {} : { id: pick([1, 'a', 0]) }), ...fill(shape) };
  if (message.method === 'tools/call' && message.params && chance(60)) message.params.name = pick(TOOLS).name;
  for (let changes = pick([0, 1, 1, 1, 2, 3]); changes > 0; changes -= 1) disturb(message);
  return JSON.stringify(message);
}

/** A line with a few characters changed. */
function someDamage() {
  const chars = [...JSON.stringify(call(pick(TOOLS).name, { file: 'a', topic: 'b', limit: 12 }))];
  for (let changes = 1 + int(2); changes > 0; changes -= 1) {
    chars.splice(int(chars.length), int(2), ...text(['"', ',', ':', '{', '}', '[', ']', '\\', '0', '-', '.', 'e', ' ', '\t', 'n', 'null', '\u0001', 'é'], 1));
  }
  return chars.join('');
}

const lines = [...RAW, ...MESSAGES.map((message) => JSON.stringify(message))];
for (let i = 0; i < cases / 3; i += 1) {
  const { name, inputSchema } = pick(TOOLS);
  lines.push(JSON.stringify(call(name, someArguments(name, inputSchema))));
  lines.push(someMessage());
  if (i % 3 === 0) lines.push(someDamage());
}
// Left out: resources and the tools for projects (this server has the lessons tools only) and `__proto__`.
const comparable = lines.filter((line) => !/resources|__proto__|[\n]/.test(line));

/** The answer with our name and version, without the resources that only AgentsMesh has. Long texts become a word. */
const ours = (answer: string) =>
  rename(answer)
    .replace(JSON.stringify(tools), 'TOOLS')
    .replace(JSON.stringify(untold), 'INACTIVE')
    .replace('"capabilities":{"tools":{},"resources":{}}', '"capabilities":{"tools":{}}')
    .replace(/"serverInfo":\{"name":"agentsmesh-mcp","version":"[^"]*"\}/, '"serverInfo":{"name":"oncebit-mcp","version":"VERSION"}');

const recorded = (await record({}, comparable)).map(([line, answers]) => [line, answers.map(ours)]);
// Half of a surrogate pair cannot be kept in Rust text.
const lineCases = recorded.filter(([line, answers]) => ![line, ...answers].some((part) => /\\ud[89a-f]/i.test(part)));

// ---- lines that arrive together ---------------------------------------------------------------------

const cancel = (requestId: unknown) => ({ jsonrpc: '2.0', method: 'notifications/cancelled', params: { requestId } });
const BAD = { task: { ttl: 5 } };
const PIECES: unknown[][] = [
  [request('ping'), cancel(1)], [cancel(1), request('ping')], [cancel(1)], [request('ping')], [request('ping'), cancel(2)], [request('ping'), cancel('1')],
  [request('ping'), request('ping', {}, 2), cancel(1)], [request('ping'), request('ping'), cancel(1)], [request('nope'), cancel(1)],
  [request('ping'), request('nope', {}, 2)], [call('x'), request('ping', {}, 2)], [call('x'), cancel(1)], [cancel(1), call('x')], [request('ping', BAD), cancel(1)],
  [request('initialize'), cancel(1)], [hello(), cancel(1)], [request('ping', {}, 0), cancel(0)], [request('ping', {}, ''), cancel('')],
];
for (let i = 0; i < cases / 5; i += 1) {
  const some = () => {
    const id = pick([1, 1, 2, '1', 0]);
    return pick([() => cancel(id), () => cancel(id), () => request('ping', undefined, id), () => request('nope', undefined, id),
      () => request('ping', BAD, id), () => ({ ...call('x'), id })])();
  };
  PIECES.push(Array.from({ length: 2 + int(5) }, some));
}
const pieces = (await record({}, PIECES.map((piece) => piece.map((message) => JSON.stringify(message)).join('\n'))))
  .map(([piece, answers]) => [piece, answers.map(ours)]);

// ---- error texts ------------------------------------------------------------------------------------

const PATHS = [
  '', '/', '/a', '/Users/me/x.ts', "ENOENT: no such file, open '/Users/me/a b.json'", "open '/Users/me/a.json'", 'at Foo (/Users/me/a.ts:1:2)',
  '"/a/b" `/c/d` \'/e/f\'', '"/a/b\'', "'/a'b'", 'origin/main src/cli ./a ../b', 'a=/b/c', 'x:/y/z', 'C:/x', 'C:\\x y', 'c:\\x', '"C:\\a\\b"', "'D:/a'",
  'see C:\\a\\b and D:/c', '//a', 'C://a', '/1/2', '_/a', '-/a', './a', '</a>', '\n/a', '\u00A0/a', 'é/a', '😀/a', '"/"', '""/a', "'/a/b'/c'", 'x /a<b>/c',
];
const PARTS = [
  '/', '/', 'a', 'Users', 'C:', 'D:', 'c:', '\\', ' ', '\n', '\u00A0', '"', "'", '`', '<', '>', '(', ')', '.', '-', '_', '1', 'é', '😀', ':', '=', '/x', "'/", '"/', '`/', 'C:\\',
];
for (let i = 0; i < cases * 2; i += 1) PATHS.push(text(PARTS, 9));
const refused = (message: string) => {
  try {
    return new McpError('NOT_FOUND', message) === undefined;
  } catch {
    return true;
  }
};
const paths = PATHS.map((message) => [message, redactAbsolutePaths(message), refused(message)]);

const FIELDS = TOOLS.map(({ inputSchema }) => Object.keys(inputSchema.properties)).filter((keys) => keys.length > 0);
const names = [];
for (let i = 0; i < cases; i += 1) {
  const known = chance(80) ? pick(FIELDS) : Array.from({ length: 1 + int(4) }, () => text(['a', 'b', 'AB', '_', 'é', 'İ', '😀', '-'], 4));
  const bad = chance(40) ? pick(NAMES) : [...pick(known)].filter(() => chance(80)).join('') + text(['a', 'S', '_', '-', '😀'], 2);
  names.push([bad, known, nearestKey(bad, known) ?? null]);
}

save({ active, inactive, lines: lineCases, pieces, paths, names });
