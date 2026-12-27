// Optional test against the host library and a real graph, such as the pinned one of
// VALIDATION.md. Never load code from the graph directory. Use an explicit trusted
// AgentsMesh entry point.
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { augment, recall, sync } from '../adapters/agentsmesh/index.mjs';
import { validateGraph } from '../adapters/agentsmesh/graph.mjs';

const { ONCEBIT_AGENTSMESH_API: entry, ONCEBIT_GRAPH: source } = process.env;
if (!entry || !source) throw new Error('See VALIDATION.md for the two required integration inputs');
const { parseGraph, queryLessons, rankLessons } = await import(pathToFileURL(resolve(entry)).href);
const binary = resolve(process.env.ONCEBIT_BIN ?? 'target/release/oncebit');

test('offline schema agrees with AgentsMesh 0.44 parseGraph on v2 fixtures', () => {
  const valid = {
    version: 2,
    topics: { one: { summary: 'A topic.' } },
    triggers: { path: { kind: 'file_glob', pattern: 'a' } },
    lessons: { a: {
      topics: ['one'], triggers: ['path'], rule: 'A rule.', evidence: [],
      createdAt: '2026-01-01', status: 'active',
    } },
  };
  const get = {
    graph: g => g, lesson: g => g.lessons.a, trigger: g => g.triggers.path, topic: g => g.topics.one,
  };
  function compare(g, label) {
    const reference = (() => {
      try { parseGraph(g); return true; } catch { return false; }
    })();
    if (reference) assert.doesNotThrow(() => validateGraph(g), label);
    else assert.throws(() => validateGraph(g), label);
  }
  compare(valid, 'minimal valid graph');
  for (const [type, select] of Object.entries(get)) {
    const keys = [...Object.keys(select(valid)), 'unknown'];
    for (const key of keys) {
      for (const value of [undefined, null, '', true, [], {}, ['wrong key']]) {
        const g = structuredClone(valid);
        if (value === undefined) delete select(g)[key];
        else select(g)[key] = value;
        compare(g, type + '.' + key + ' = ' + JSON.stringify(value));
      }
    }
  }
  for (const fields of [
    { status: 'deprecated' }, { status: 'superseded', supersededBy: 'b' },
    { rationale: 'why', createdAt: '2026-01-01T12:05:07.001Z' },
    { scope: 'always', triggers: [] }, { scope: 'repository' },
    { supersededBy: 'UPPER' }, { rationale: '' }, { createdAt: 'not-a-date' },
  ]) {
    const g = structuredClone(valid);
    Object.assign(g.lessons.a, fields);
    compare(g, JSON.stringify(fields));
  }
});

const compiler = resolve(entry, '../../node_modules/typescript/bin/tsc');
test('the declared types fit the functions', { skip: !existsSync(compiler) && 'no TypeScript in the AgentsMesh checkout' }, () => {
  const flags = ['--noEmit', '--strict', '--exactOptionalPropertyTypes', '--target', 'es2022', '--module', 'nodenext'];
  const { status, stdout } = spawnSync(process.execPath, [compiler, ...flags, fileURLToPath(new URL('./types.mts', import.meta.url))], { encoding: 'utf8' });
  assert.equal(status, 0, stdout);
});

test('both sync paths preserve the snapshot on rejection and rank the real example links', async t => {
  const root = mkdtempSync(join(tmpdir(), 'oncebit-real-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const lessons = join(root, '.agentsmesh/lessons');
  mkdirSync(lessons, { recursive: true });
  mkdirSync(join(root, '.oncebit'));
  const input = join(lessons, 'lessons.json');
  const bytes = readFileSync(source);
  writeFileSync(input, bytes);
  const links = readFileSync(new URL('../examples/agentsmesh-links.json', import.meta.url));
  writeFileSync(join(root, '.oncebit/links.json'), links);
  const [fn, testFile] = JSON.parse(links);
  const graph = parseGraph(JSON.parse(bytes));
  const stats = sync(root);
  const cache = join(root, '.oncebit/cache/agentsmesh.idx');
  const snapshot = readFileSync(cache);
  assert.deepEqual(sync(root, parseGraph), stats);
  assert.deepEqual(readFileSync(cache), snapshot);
  const active = Object.values(graph.lessons).filter(lesson => lesson.status === 'active');
  assert.equal(stats.active, active.length);
  assert.equal(stats.indexed + stats.deferred, stats.active);
  if (stats.active === 695) assert.equal(stats.indexed, 330);

  // Without a snapshot the program reads the same two sources itself.
  const literal = [...new Set(active.flatMap(lesson => lesson.triggers.map(id => graph.triggers[id].pattern)))]
    .filter(pattern => /^[\w./-]+\.[a-z]+$/.test(pattern) && !pattern.startsWith('/'));
  assert.ok(literal.length > 20);
  const queries = [{ files: [fn] }, { failedChecks: [fn.check] }, ...literal.slice(0, 60).map(file => ({ files: [{ file }] }))];
  const answers = () => Promise.all(queries.map(query => recall({ root, binary, limit: 100, ...query })));
  const fromSnapshot = await answers();
  assert.ok(fromSnapshot.flat().length > 60);
  rmSync(cache);
  assert.deepEqual(await answers(), fromSnapshot);
  writeFileSync(cache, snapshot);

  const run = async (file, files, failedChecks = []) => {
    const q = { file };
    const base = rankLessons(graph, q, queryLessons(graph, q), { limit: 5 })
      .map(({ id, lesson }) => ({ id, rule: lesson.rule }));
    const result = await augment(base, graph, { root, binary, files, failedChecks, limit: 5 });
    assert.equal(result.warning, undefined);
    const before = base.map(r => r.id);
    assert.ok(!before.includes(fn.id));
    return { before, after: result.lessons.map(r => r.id) };
  };
  for (const targets of [[fn], [testFile], [{ ...testFile, symbol: 'testCase' }],
                         [fn, testFile], [testFile, fn]]) {
    const { before, after } = await run(targets[0].file, targets);
    assert.deepEqual(after, [fn.id, ...before].slice(0, 5));
  }
  for (const targets of [[{ file: fn.file }], [{ file: fn.file, symbol: 'sibling' }], []]) {
    const { before, after } = await run(fn.file, targets);
    assert.deepEqual(after, before);
  }
  assert.equal((await run(fn.file, [], [fn.check])).after[0], fn.id);
  assert.deepEqual(readFileSync(input), bytes);
  assert.deepEqual(readFileSync(join(root, '.oncebit/links.json')), links);
  const invalid = JSON.parse(bytes);
  delete invalid.topics;
  writeFileSync(input, JSON.stringify(invalid));
  assert.throws(() => sync(root, parseGraph));
  assert.throws(() => sync(root));
  assert.deepEqual(readFileSync(cache), snapshot);
});

test('in the module with the most rules a link brings the last of them to its function', async t => {
  const root = mkdtempSync(join(tmpdir(), 'oncebit-crowded-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, '.agentsmesh/lessons'), { recursive: true });
  mkdirSync(join(root, '.oncebit'));
  writeFileSync(join(root, '.agentsmesh/lessons/lessons.json'), readFileSync(source));
  const graph = parseGraph(JSON.parse(readFileSync(source)));
  const count = new Map();
  for (const { status, triggers } of Object.values(graph.lessons)) {
    for (const id of status === 'active' ? new Set(triggers) : []) count.set(id, (count.get(id) ?? 0) + 1);
  }
  const files = [...count].filter(([id]) => /^src\/[\w./-]+\.ts$/.test(graph.triggers[id].pattern));
  const [trigger, rules] = files.sort((a, b) => b[1] - a[1])[0];
  assert.ok(rules >= 10, `the module has only ${rules} rules`);
  const file = graph.triggers[trigger].pattern;
  const ranked = rankLessons(graph, { file }, queryLessons(graph, { file }), { limit: 1000 }).map(({ id, lesson }) => ({ id, rule: lesson.rule }));
  const base = ranked.slice(0, 5);
  const last = ranked.at(-1).id;
  writeFileSync(join(root, '.oncebit/links.json'), JSON.stringify([{ id: last, file, symbol: 'target' }]));
  const get = async symbol => (await augment(base, graph, { root, binary, files: [{ file, symbol }], limit: 5 })).lessons.map(row => row.id);
  assert.deepEqual(await get('target'), [last, ...base.slice(0, 4).map(row => row.id)]);
  assert.deepEqual(await get('other'), base.map(row => row.id));
});
