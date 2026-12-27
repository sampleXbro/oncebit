import { spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { move } from '../adapters/agentsmesh/cache.mjs';
import { augment, lessons, project, recall, sync } from '../adapters/agentsmesh/index.mjs';
import { onPath } from '../adapters/agentsmesh/program.mjs';

const binary = resolve(process.env.ONCEBIT_BIN ?? 'target/release/oncebit');
const files = [{ file: 'src/token.ts', symbol: 'classify' }];
const link = { id: 'quotes', ...files[0], check: 'paths.quoted' };
const base = [{ id: 'other', rule: 'Other advice.' }];

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'oncebit-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const lessons = join(root, '.agentsmesh/lessons');
  mkdirSync(lessons, { recursive: true });
  mkdirSync(join(root, '.oncebit'));
  mkdirSync(join(root, 'src'));
  writeFileSync(join(root, 'src/token.ts'), '');
  const source = join(lessons, 'lessons.json');
  const links = join(root, '.oncebit/links.json');
  const graph = {
    version: 2,
    topics: { paths: { summary: 'Link safety' } },
    triggers: {
      literal: { kind: 'file_glob', pattern: 'src/path.ts' },
      wildcard: { kind: 'file_glob', pattern: 'src/**/*.ts' },
    },
    lessons: {
      quotes: {
        status: 'active', rule: 'Keep "ä" intact. Пример 🚀', evidence: ['pr-5'],
        createdAt: '2026-01-01', topics: ['paths'], triggers: ['literal'],
      },
    },
  };
  writeFileSync(source, JSON.stringify(graph));
  writeFileSync(links, JSON.stringify([link]));
  return { root, graph, source, links };
}

const validate = root => spawnSync(binary, ['index', 'validate', '--project'], { cwd: root, encoding: 'utf8' });

test('sync keeps canonical data intact, native symbol and check beats file', async t => {
  const { root, source, graph } = fixture(t);
  const bytes = readFileSync(source);
  const stats = sync(root);
  assert.deepEqual(stats, { active: 1, indexed: 1, partial: 0, linked: 1, deferred: 0 });
  const symbol = await recall({ binary, root, files });
  assert.equal(symbol[0].reason, 'symbol');
  assert.equal(symbol[0].rule, graph.lessons.quotes.rule);
  assert.equal(symbol[0].evidence, 'pr-5');
  assert.deepEqual(await recall({ binary, root, files: [{ ...files[0], symbol: 'other' }] }), []);
  const hits = await recall({ binary, root, files, failedChecks: ['paths.quoted'] });
  assert.equal(hits.length, 1);
  assert.equal(hits[0].reason, 'check');
  assert.deepEqual(readFileSync(source), bytes);
});

test('a stale snapshot is never used: recall reads the changed sources', async t => {
  const { root, links, source, graph } = fixture(t);
  const opts = { binary, root, files };
  const stale = () => assert.match(validate(root).stderr, /stale/);
  sync(root);
  writeFileSync(links, '[]');
  stale();
  assert.deepEqual(await recall(opts), []);
  assert.deepEqual(await augment(base, graph, opts), { lessons: base });
  writeFileSync(links, JSON.stringify([link]));
  graph.lessons.quotes.rule = 'Changed after the sync.';
  writeFileSync(source, JSON.stringify(graph));
  stale();
  assert.equal((await recall(opts))[0].rule, 'Changed after the sync.');
  graph.lessons.quotes.status = 'deprecated';
  writeFileSync(source, JSON.stringify(graph));
  stale();
  assert.deepEqual(await recall(opts), []);
  assert.equal(sync(root).indexed, 0);
  assert.equal(validate(root).status, 0);
});

test('sources that cannot be read leave ordinary recall and say why', async t => {
  const { root, links, source, graph } = fixture(t);
  const opts = { binary, root, files };
  const failed = async (reason, options = opts) => {
    await assert.rejects(recall(options), reason);
    const out = await augment(base, graph, options);
    assert.deepEqual(out.lessons, base);
    assert.match(out.warning, reason);
  };
  writeFileSync(links, '{');
  await failed(/links\.json/);
  writeFileSync(links, '{ "version": 2, "links": [] }');
  await failed(/links\.json has version 2, newer than this oncebit can read/);
  writeFileSync(links, JSON.stringify([link]));
  writeFileSync(source, '{');
  await failed(/lessons\.json/);
  const absent = join(root, 'absent');
  const out = await augment(base, graph, { ...opts, binary: absent });
  assert.deepEqual(out, { lessons: base, warning: `Oncebit lookup failed: cannot start ${absent}` });
});

test('a broken link costs one link in a lookup, and sync names it', async t => {
  const { root, links, graph } = fixture(t);
  writeFileSync(links, JSON.stringify([{ id: 'quotes', file: '../wrong.ts' }, link]));
  assert.throws(() => sync(root), /^Error: Link 1: Expected a repository-relative path$/);
  const { lessons, warning } = await augment(base, graph, { binary, root, files });
  assert.deepEqual(idsOf(lessons), ['quotes', 'other']);
  assert.match(warning, /^Oncebit: \.oncebit\/links\.json: link 1 is left out: .*relative/);
});

test('without links there is nothing to promote, so no program starts', async t => {
  const { root, links, graph } = fixture(t);
  rmSync(links);
  const opts = { binary: join(root, 'absent'), root, files, failedChecks: ['paths.quoted'] };
  assert.deepEqual(await augment(base, graph, opts), { lessons: base });
  await assert.rejects(recall(opts), /ENOENT/);
});

test('a damaged snapshot is reported, an old or missing one is not', t => {
  const { root, graph, source, cache } = crowded(t);
  const recalled = () => spawnSync(binary, ['index', 'query', '--project', '--file', files[0].file, '--symbol', files[0].symbol], { cwd: root, encoding: 'utf8' });
  const good = readFileSync(cache, 'utf8');
  assert.equal(recalled().stderr, '');
  writeFileSync(cache, good.replace('Rule a', 'Rule x'));
  const { stdout, stderr } = recalled();
  assert.equal(stderr, 'oncebit: damaged AgentsMesh index, rerun the sync adapter. The graph and the links are read instead.\n');
  assert.deepEqual(JSON.parse(stdout).map(row => row.rule), ['Rule a', 'Rule b', 'Rule c']);
  writeFileSync(cache, good);
  graph.lessons.a.rule = 'New';
  writeFileSync(source, JSON.stringify(graph));
  assert.equal(recalled().stderr, '');
  rmSync(cache);
  assert.equal(recalled().stderr, '');
});

test('a link to a retired, missing or always-on lesson is reported and does not stop the others', async t => {
  const { root, graph, source, links } = fixture(t);
  const copy = extra => ({ ...graph.lessons.quotes, triggers: [], ...extra });
  Object.assign(graph.lessons, {
    old: copy({ status: 'deprecated' }), newer: copy({ status: 'superseded' }), always: copy({ scope: 'always' }),
  });
  writeFileSync(source, JSON.stringify(graph));
  const target = { file: 'src/token.ts' };
  writeFileSync(links, JSON.stringify([
    { id: 'old', ...target }, { id: 'newer', ...target }, { id: 'always', ...target }, { id: 'gone', ...target },
    { id: 'quotes', ...target }, { id: 'quotes', file: 'src/moved.ts' },
  ]));
  const warnings = [
    'Ignored a link: lesson "old" is deprecated.',
    'Ignored a link: lesson "newer" is superseded.',
    'Ignored a link: lesson "always" is shown with every task.',
    'Ignored a link: there is no lesson "gone".',
    'Check a link of lesson "quotes": src/moved.ts does not exist.',
  ];
  assert.deepEqual(sync(root), { active: 2, indexed: 1, partial: 0, linked: 1, deferred: 1, warnings });
  const run = spawnSync(process.execPath, [resolve('adapters/agentsmesh/sync.mjs'), root], { encoding: 'utf8' });
  assert.equal(run.status, 0);
  assert.equal(run.stderr, warnings.map(text => `oncebit: ${text}\n`).join(''));
  assert.deepEqual(idsOf(await recall({ binary, root, files: [target] })), ['quotes']);
  rmSync(join(root, '.oncebit/cache'), { recursive: true });
  assert.deepEqual(idsOf(await recall({ binary, root, files: [target] })), ['quotes']);
});

test('one lesson the index cannot hold does not stop the others', async t => {
  const { root, graph, source, links } = fixture(t);
  rmSync(links);
  const add = (id, pattern, extra) => {
    graph.triggers[id] = { kind: 'file_glob', pattern };
    graph.lessons[id] = { ...graph.lessons.quotes, triggers: [id], ...extra };
  };
  add('folder', 'src/');
  add('absolute', '/src/path.ts');
  add('long', 'src/path.ts', { rule: 'x'.repeat(8193) });
  add('blank', 'src/path.ts', { rule: '\n\t ' });
  const longId = 'l'.repeat(257);
  add(longId, 'src/path.ts');
  add('mixed', 'src/path.ts');
  graph.lessons.mixed.triggers.push('gone');
  graph.lessons.quotes.triggers.push('wildcard');
  writeFileSync(source, JSON.stringify(graph));
  assert.deepEqual(sync(root), {
    active: 7, indexed: 2, partial: 2, linked: 0, deferred: 5,
    warnings: [
      'Left out lesson "blank": its rule is blank or longer than 8192 bytes.',
      `Left out lesson "${longId}": its ID is longer than 256 bytes.`,
      'Left out lesson "long": its rule is blank or longer than 8192 bytes.',
      'Lesson "mixed" names a trigger that does not exist: gone.',
    ],
  });
  const opts = { binary, root, files: [{ file: 'src/path.ts' }] };
  assert.deepEqual(idsOf(await recall(opts)), ['mixed', 'quotes']);
  rmSync(join(root, '.oncebit/cache'), { recursive: true });
  assert.deepEqual(idsOf(await recall(opts)), ['mixed', 'quotes']);
});

test('files outside the project cost nothing, absolute paths inside it match', async t => {
  const { root, graph } = fixture(t);
  sync(root);
  const { symbol } = files[0];
  const get = (patch, extra) => augment(base, graph, { binary, root, files: patch, ...extra });
  const outside = [{ file: '/etc/hosts' }, { file: '../other/a.ts', symbol }, { file: root }, { file: 'src/a:b.ts' }, { file: '' }];
  assert.deepEqual(await get(outside), { lessons: base });
  for (const file of [join(root, 'src/token.ts'), join(realpathSync(root), 'src/token.ts'), './src/token.ts', 'lib/../src/token.ts']) {
    const got = await get([...outside, { file, symbol }]);
    assert.equal(got.warning, undefined);
    assert.deepEqual(idsOf(got.lessons), ['quotes', 'other'], file);
    assert.equal((await recall({ binary, root, files: [{ file, symbol }] }))[0].reason, 'symbol');
  }
  assert.deepEqual(idsOf((await get(outside, { failedChecks: ['paths.quoted'] })).lessons), ['quotes', 'other']);
  await assert.rejects(recall({ binary, root, files: outside }), /outside the project/);
  const bad = await get([{ file: 'src/token.ts', symbol: 'a\nb' }]);
  assert.deepEqual(bad, { lessons: base, warning: 'Oncebit lookup failed: Invalid Oncebit field' });
});

test('without a limit every host row stays', async t => {
  const { root, graph } = fixture(t);
  sync(root);
  const rows = Array.from({ length: 120 }, (_, i) => ({ id: 'row-' + i, rule: 'Row ' + i }));
  const get = async (count, extra) =>
    idsOf((await augment(rows.slice(0, count), graph, { binary, root, files, ...extra })).lessons);
  assert.deepEqual(await get(0), ['quotes']);
  assert.deepEqual(await get(5), ['quotes', 'row-0', 'row-1', 'row-2', 'row-3', 'row-4']);
  assert.equal((await get(120)).length, 121);
  assert.deepEqual(await get(5, { limit: 2 }), ['quotes', 'row-0']);
  assert.deepEqual(await get(5, { files: [] }), rows.slice(0, 5).map(row => row.id));
});

test('a relative program path never starts a file of the target project', { skip: process.platform === 'win32' }, async t => {
  const { root, graph } = fixture(t);
  sync(root);
  const planted = join(root, 'planted');
  writeFileSync(planted, '#!/bin/sh\necho \'["planted"]\'\n');
  chmodSync(planted, 0o755);
  await assert.rejects(recall({ binary: './planted', root, files }), /planted/);
  assert.match((await augment(base, graph, { binary: './planted', root, files })).warning, /cannot start/);
  const ours = relative(process.cwd(), binary);
  assert.equal((await recall({ binary: ours.includes('/') ? ours : './' + ours, root, files }))[0].id, 'quotes');
});

test('Windows does not start a program of the target project either', { skip: process.platform !== 'win32' }, async t => {
  const { root, graph } = fixture(t);
  sync(root);
  copyFileSync(binary.endsWith('.exe') ? binary : binary + '.exe', join(root, 'planted.exe'));
  for (const name of ['planted', 'planted.exe']) {
    await assert.rejects(recall({ binary: name, root, files }), { code: 'ENOENT' });
    assert.match((await augment(base, graph, { binary: name, root, files })).warning, new RegExp('cannot start ' + name));
  }
});

test('a bare program name is looked up in the full folders of PATH alone', () => {
  const there = files => file => files.includes(file);
  const find = (name, path, ...files) => onPath(name, path, there(files));
  assert.equal(find('oncebit', 'C:\\a;"D:\\b c"', 'D:\\b c\\oncebit.exe'), 'D:\\b c\\oncebit.exe');
  assert.equal(find('oncebit.exe', 'C:\\a', 'C:\\a\\oncebit.exe'), 'C:\\a\\oncebit.exe');
  assert.equal(find('tool.v2', 'C:\\a', 'C:\\a\\tool.v2.exe'), 'C:\\a\\tool.v2.exe');
  // The first folder counts, and a script needs a shell.
  assert.equal(find('oncebit', 'C:\\a;C:\\b', 'C:\\b\\oncebit.com', 'C:\\a\\oncebit.exe'), 'C:\\a\\oncebit.exe');
  for (const [path, file] of [
    ['', 'oncebit.exe'], ['.;;bin', 'oncebit.exe'], ['bin', 'bin\\oncebit.exe'], ['C:\\a', 'C:\\a\\oncebit.cmd'], [undefined, 'oncebit.exe'],
  ]) assert.throws(() => find('oncebit', path, file), { code: 'ENOENT' });
});

test('a snapshot that another program holds open for a moment is still replaced', () => {
  const busy = (times, code) => {
    let calls = 0;
    const rename = () => { if (calls++ < times) throw Object.assign(new Error(code), { code }); };
    return { rename, calls: () => calls };
  };
  for (const [times, code, windows, calls, fails] of [
    [0, '', true, 1, false], [2, 'EPERM', true, 3, false], [9, 'EBUSY', true, 5, true],
    [1, 'ENOENT', true, 1, true], [1, 'EPERM', false, 1, true],
  ]) {
    const fake = busy(times, code);
    const run = () => move('a', 'b', { rename: fake.rename, windows });
    if (fails) assert.throws(run, { code }); else run();
    assert.equal(fake.calls(), calls, `${times} ${code} ${windows}`);
  }
});

test('augment honors host dedup, suppresses repeats and ignores file-only reranking', async t => {
  const { root, graph } = fixture(t);
  sync(root);
  const opts = { binary, root, files };
  const full = [...base, { id: 'quotes', rule: graph.lessons.quotes.rule }];
  const enriched = await augment(full, graph, opts);
  assert.deepEqual(enriched.lessons.map(row => row.id), ['quotes', 'other']);
  assert.deepEqual((await augment(base, graph, { ...opts, seen: new Set(['quotes']) })).lessons, base);
  assert.deepEqual((await augment(base, graph, { ...opts, files: [{file: 'src/path.ts'}] })).lessons, base);
  graph.lessons.quotes.status = 'superseded';
  assert.deepEqual((await augment(base, graph, opts)).lessons, base);
});

test('strict import subset and validation errors', t => {
  const { graph } = fixture(t);
  assert.throws(() => project({ ...graph, version: 3 }), /v2/);
  assert.throws(() => project(graph, [{ ...link, file: '../wrong.ts' }]), /relative/);
  assert.throws(() => project(graph, [{ ...link, command: 'ignored' }]), /fields/);
  assert.deepEqual(project(graph, [{ ...link, id: 'unknown' }]).stats.warnings,
    ['Ignored a link: there is no lesson "unknown".']);
  graph.lessons.quotes.triggers = ['wildcard'];
  assert.equal(project(graph).stats.deferred, 1);
  graph.lessons.quotes.scope = 'always';
  assert.equal(project(graph).stats.indexed, 0);
  delete graph.lessons.quotes.scope;
  graph.lessons.quotes.triggers = ['dangling'];
  assert.deepEqual(project(graph).stats.warnings, ['Lesson "quotes" names a trigger that does not exist: dangling.']);
});

test('missing optional links work and a later addition counts at once', async t => {
  const { root, links } = fixture(t);
  rmSync(links);
  sync(root);
  const opts = { binary, root, files: [{ file: 'src/path.ts' }] };
  assert.equal((await recall(opts))[0].id, 'quotes');
  assert.deepEqual(await recall({ ...opts, files }), []);
  writeFileSync(links, JSON.stringify([link]));
  assert.match(validate(root).stderr, /stale/);
  assert.equal((await recall({ ...opts, files }))[0].reason, 'symbol');
});

function crowded(t, ids = ['a', 'b', 'c']) {
  const f = fixture(t);
  const template = f.graph.lessons.quotes;
  f.graph.lessons = Object.fromEntries(ids.map(id => [id, { ...template, rule: 'Rule ' + id }]));
  writeFileSync(f.source, JSON.stringify(f.graph));
  writeFileSync(f.links, JSON.stringify(ids.map(id => ({ id, ...files[0] }))));
  sync(f.root);
  return { ...f, cache: join(f.root, '.oncebit/cache/agentsmesh.idx') };
}

const idsOf = rows => rows.map(row => row.id);

test('apply the cap after host exclusions, including duplicate ordinary candidates', async t => {
  const { root, graph } = crowded(t);
  const seen = new Set();
  const opts = { binary, root, files, seen, limit: 2 };
  const get = async () => idsOf((await augment([], graph, opts)).lessons);
  assert.deepEqual(await get(), ['a', 'b']);
  assert.equal(seen.size, 0);
  seen.add('a');
  assert.deepEqual(await get(), ['b', 'c']);
  seen.add('b');
  assert.deepEqual(await get(), ['c']);
  assert.deepEqual([...seen], ['a', 'b']);
  const rows = [{ id: 'a', rule: 'Already shown' }, ...base, ...base];
  assert.deepEqual(idsOf((await augment(rows, graph, opts)).lessons), ['c', 'other']);
  const offline = await augment(rows, graph, { ...opts, binary: join(root, 'absent') });
  assert.ok(offline.warning);
  assert.deepEqual(offline.lessons, base);
});

test('eligibility precedes selection even beyond the public 100-hit recall limit', async t => {
  const ids = Array.from({ length: 130 }, (_, i) => 'rule-' + String(i).padStart(3, '0'));
  const { root, graph } = crowded(t, ids);
  const opts = { binary, root, files, seen: new Set(ids.slice(0, 125)), limit: 2 };
  delete graph.lessons[ids[125]];
  graph.lessons[ids[126]].status = 'superseded';
  graph.lessons[ids[127]].scope = 'always';
  graph.lessons[ids[128]].rule = 'Use the host text';
  const result = await augment([], graph, opts);
  assert.deepEqual(idsOf(result.lessons), ids.slice(128));
  assert.equal(result.lessons[0].rule, 'Use the host text');
  assert.equal((await recall({ ...opts, limit: 100 })).length, 100);
});

test('reviewed file links work without a symbol and do not promote other copied paths', async t => {
  const { root, graph, links } = fixture(t);
  const target = { file: 'tests/quoted.ts' };
  const fileLink = { id: 'quotes', ...target };
  writeFileSync(links, JSON.stringify([link, fileLink, fileLink]));
  sync(root);
  for (const file of [target, { ...target, symbol: 'testCase' }]) {
    const opts = { root, binary, files: [file], limit: 1 };
    assert.deepEqual(idsOf((await augment(base, graph, opts)).lessons), ['quotes']);
    assert.equal((await recall(opts))[0].reason, 'file');
    assert.deepEqual((await augment(base, graph, { ...opts, seen: new Set(['quotes']) })).lessons, base);
  }
  const ordinary = { root, binary, files: [{ file: 'src/path.ts' }] };
  assert.deepEqual((await augment(base, graph, ordinary)).lessons, base);
  writeFileSync(links, JSON.stringify([{ id: 'quotes', file: 'src/path.ts' }]));
  sync(root);
  assert.deepEqual(idsOf((await augment(base, graph, ordinary)).lessons), ['quotes', 'other']);
  assert.equal((await recall(ordinary)).length, 1);
});

test('checks precede symbols, reviewed files and host rows regardless of query order', async t => {
  const { root, graph, links } = crowded(t);
  const testFile = { file: 'test.ts' };
  writeFileSync(links, JSON.stringify([
    { id: 'a', ...testFile }, { id: 'b', ...files[0] }, { id: 'c', check: 'test' },
  ]));
  sync(root);
  for (const patch of [[...files, testFile], [testFile, ...files]]) {
    const opts = { root, binary, files: patch, failedChecks: ['test'], limit: 4 };
    assert.deepEqual(idsOf((await augment(base, graph, opts)).lessons), ['c', 'b', 'a', 'other']);
  }
});

test('validate reports whole-record loss, equal-size damage, bad count and old headers; recall passes them over', async t => {
  const { root, graph, cache } = crowded(t);
  const original = readFileSync(cache, 'utf8');
  const [header] = original.split('\n');
  const opts = { binary, root, files };
  assert.equal(validate(root).status, 0);
  for (const bad of [
    original.slice(0, original.lastIndexOf('lesson\tc\t')),
    original.replace('Rule a', 'Rule x'),
    original.replace(header, header.split(' ').slice(0, -1).join(' ') + ' 4'),
    original.replace(header, 'agentsmesh-v1 ' + header.split(' ').slice(1, 3).join(' ')),
  ]) {
    assert.notEqual(bad, original);
    writeFileSync(cache, bad);
    const check = validate(root);
    assert.equal(check.status, 2);
    assert.match(check.stderr, /sync/);
    const read = await recall(opts);
    assert.deepEqual(read.map(row => row.rule), ['Rule a', 'Rule b', 'Rule c']);
    assert.deepEqual(idsOf((await augment(base, graph, opts)).lessons), ['a', 'b', 'c', 'other']);
    sync(root);
    assert.equal(readFileSync(cache, 'utf8'), original);
    assert.deepEqual(idsOf(await recall(opts)), ['a', 'b', 'c']);
  }
});

test('all sync paths reject invalid graphs before publishing and preserve the last valid bytes', t => {
  const { root, graph, source, cache } = crowded(t);
  const good = readFileSync(cache);
  const run = () => spawnSync(process.execPath, [resolve('adapters/agentsmesh/sync.mjs'), root],
    { encoding: 'utf8' });
  assert.equal(run().status, 0);
  assert.throws(() => sync(root, () => { throw new Error('Rejected by host'); }), /Rejected by host/);
  assert.throws(() => sync(root, () => undefined));
  assert.deepEqual(readFileSync(cache), good);
  for (const change of [
    g => { delete g.topics; },
    g => { g.topics.paths.summary = ''; },
    g => { g.unknown = true; },
    g => { g.triggers.wildcard.kind = 'other'; },
    g => { g.lessons.c.createdAt = 'today'; },
    g => { g.lessons.c.topics = []; },
    g => { g.lessons.c.evidence = [null]; },
    g => { g.lessons.c.extra = 'unknown'; },
  ]) {
    const bad = structuredClone(graph);
    change(bad);
    writeFileSync(source, JSON.stringify(bad));
    assert.throws(() => project(bad));
    assert.throws(() => sync(root));
    assert.throws(() => sync(root, x => x));
    assert.throws(() => sync(root, () => graph));
    assert.equal(run().status, 2);
    assert.deepEqual(readFileSync(cache), good);
  }
});

test('lessons commands answer Node.js callers with data, and refusals keep code and data', async t => {
  const { root, graph } = fixture(t);
  const run = (...args) => lessons(args, { binary, root });
  assert.deepEqual(await run('topics'), JSON.parse(spawnSync(binary, ['topics', '--json'], { cwd: root }).stdout).data);
  const shown = await run('show', 'paths');
  assert.equal(shown.subject, 'paths');
  assert.ok(shown.markdown.includes(graph.lessons.quotes.rule));
  const refused = await run('show', 'nope').catch(error => error);
  const raw = JSON.parse(spawnSync(binary, ['show', 'nope', '--json'], { cwd: root }).stdout);
  assert.equal(raw.success, false);
  assert.deepEqual([refused.message, refused.code, refused.data], [raw.error, raw.code, raw.data]);
  await assert.rejects(lessons(['topics'], { binary: join(root, 'absent'), root }), /cannot start .*absent/);
});

test('the 0.1.1 cache format remains readable and byte-stable', async t => {
  const { root, links } = fixture(t);
  writeFileSync(links, JSON.stringify([link, { id: 'quotes', file: 'tests/path.ts' }]));
  // Captured with the 0.1.1 writer. Compare UTF-8 bytes including the final LF.
  const snapshot = [
    'agentsmesh-v2 0821ce2ec41c8841 988eb9d5dee8099c 166 01904973b6bf0e6d 1',
    'oncebit-v1',
    'lesson\tquotes\tKeep "ä" intact. Пример 🚀',
    'evidence\tpr-5',
    'check\tpaths.quoted',
    'file\tsrc/path.ts',
    'linked-file\ttests/path.ts',
    'symbol\tsrc/token.ts\tclassify',
    '',
  ].join('\n');
  const folder = join(root, '.oncebit/cache');
  const cache = join(folder, 'agentsmesh.idx');
  mkdirSync(folder);
  writeFileSync(cache, snapshot);
  const hits = await recall({ binary, root, files });
  assert.deepEqual(idsOf(hits), ['quotes']);
  assert.equal(hits[0].reason, 'symbol');
  sync(root);
  assert.deepEqual(readFileSync(cache), Buffer.from(snapshot));
});
