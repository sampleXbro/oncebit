// Optional test against the host library and a real graph, such as the pinned one of
// VALIDATION.md. Never load code from the graph directory. Use an explicit trusted
// AgentsMesh entry point.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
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
