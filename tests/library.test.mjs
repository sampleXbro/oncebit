// The Node.js library as a host program uses it: any command, its input and exit code, stable error codes, own settings.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import {
  OncebitError, augment, checkProgram, commandLine, lessons, recall, run, status, sync,
} from '../adapters/node/index.mjs';

const binary = resolve(process.env.ONCEBIT_BIN ?? 'target/release/oncebit');
const OWN = '.host/rules';
const noScripts = process.platform === 'win32' && 'the small programs of this test are shell scripts';

/** A project with rules in the usual folder or in the one of a host. */
function project(t, { folder = '.oncebit', rules = { first: 'Rule first.' } } = {}) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-library-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const graph = {
    version: 2, topics: { t: { summary: 'S.' } }, triggers: { f: { kind: 'file_glob', pattern: 'src/*.ts' } },
    lessons: Object.fromEntries(Object.entries(rules).map(([id, rule]) => [id, {
      rule, topics: ['t'], triggers: ['f'], evidence: [], status: 'active', createdAt: '2026-01-01',
    }])),
  };
  const write = (name, text) => {
    mkdirSync(dirname(join(root, name)), { recursive: true });
    writeFileSync(join(root, name), text);
  };
  write(`${folder}/lessons.json`, JSON.stringify(graph));
  write('src/a.ts', '');
  return { root, graph, write };
}

function script(t, body) {
  const dir = mkdtempSync(join(tmpdir(), 'oncebit-program-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const path = join(dir, 'program');
  writeFileSync(path, `#!/bin/sh\n${body}\n`, { mode: 0o755 });
  return path;
}

const failed = promise => promise.then(() => assert.fail('it did not fail'), error => error);

test('what stands behind -- stays a word, and the answer is still data', async t => {
  const { root } = project(t);
  const { id } = await lessons(['add', '--topic', 't', '--always', '--', '--force is not enough'], { binary, root });
  assert.match(readFileSync(join(root, '.oncebit/lessons.json'), 'utf8'), /"--force is not enough"/);
  assert.equal((await lessons(['show', '--', id], { binary, root })).subject, id);
});

test('run gives the output, what the program says to people, and the exit code', async t => {
  const { root } = project(t);
  const good = await run(['query', '--file', 'src/a.ts'], { binary, root });
  assert.deepEqual([good.exitCode, good.stderr], [0, '']);
  assert.match(good.stdout, /Rule first\./);
  const bad = await run(['show', 'nothing'], { binary, root });
  assert.deepEqual([bad.exitCode, bad.stdout], [1, '']);
  assert.match(bad.stderr, /Unknown topic or lesson id: nothing/);
  assert.equal((await run(['frob'], { binary, root })).exitCode, 2);
});

test('run passes text to the program, and one that does not read it does no harm', async t => {
  const { root } = project(t);
  const other = project(t, { rules: { other: 'Rule other.' } });
  const input = JSON.stringify({ session_id: 's', cwd: root, tool_name: 'Edit', tool_input: { file_path: 'src/a.ts' } });
  // The payload names the project, unless the host does.
  assert.match((await run(['hook'], { binary, input })).stdout, /Rule first\./);
  assert.equal((await run(['hook'], { binary, input, root: other.root })).stdout, '');
  assert.equal((await run(['--version'], { binary, input: 'x'.repeat(5_000_000) })).exitCode, 0);
  // Without input the program must not wait for some.
  assert.deepEqual(await run(['hook'], { binary, root, timeout: 5000 }), { exitCode: 0, stdout: '', stderr: '' });
});

test('each failure has a code that stays the same', async t => {
  const { root } = project(t);
  const missing = await failed(run(['topics'], { binary: join(root, 'absent') }));
  assert.ok(missing instanceof OncebitError && missing instanceof Error);
  assert.deepEqual([missing.name, missing.code], ['OncebitError', 'PROGRAM_MISSING']);
  assert.match(missing.message, /cannot start .*absent/);
  assert.equal((await failed(run(['topics'], { binary: 'oncebit-that-nobody-has' }))).code, 'PROGRAM_MISSING');
  const refused = await failed(lessons(['deprecate', 'nothing'], { binary, root }));
  assert.deepEqual([refused.code, refused.exitCode, refused.data], ['UNKNOWN_LESSON', 1, { id: '', supersededBy: null }]);
  assert.match(refused.message, /^Unknown lesson: nothing/);
  const plain = await failed(lessons(['show', 'nothing'], { binary, root }));
  assert.deepEqual([plain.code, plain.exitCode], ['FAILED', 1]);
  // The commands of the exact index tell people only.
  const index = await failed(lessons(['index', 'validate', '--project'], { binary, root }));
  assert.deepEqual([index.code, index.exitCode], ['FAILED', 2]);
  assert.match(index.message, /^no snapshot in /);
  assert.match(index.stderr, /^oncebit: no snapshot in /);
  const folder = await failed(lessons(['topics'], { binary, root: join(root, 'gone') }));
  assert.match(folder.message, /gone is not a folder/);
});

test('a program that the system refuses to start is missing too', { skip: noScripts }, async t => {
  // Node.js throws these errors at once, and does not pass them on like the others.
  const refused = await failed(run(['x'.repeat(4_000_000)], { binary }));
  assert.ok(refused instanceof OncebitError);
  assert.equal(refused.code, 'PROGRAM_MISSING');
  assert.equal(refused.message, `cannot start ${binary} (E2BIG)`);
  assert.equal(refused.cause.code, 'E2BIG');
  // A mistake of the caller stays one.
  assert.ok((await failed(run(['a\0b'], { binary }))) instanceof TypeError);
});

test('a program that hangs or breaks has a code too', { skip: noScripts }, async t => {
  const slow = await failed(run(['topics'], { binary: script(t, 'exec sleep 20'), timeout: 200 }));
  assert.equal(slow.code, 'TIMEOUT');
  assert.match(slow.message, /^no answer from .* in time$/);
  const killed = await failed(run(['topics'], { binary: script(t, 'echo why >&2; kill -9 $$') }));
  assert.deepEqual([killed.code, killed.stderr], ['FAILED', 'why\n']);
  const words = await failed(lessons(['topics'], { binary: script(t, 'echo no data') }));
  assert.equal(words.code, 'FAILED');
});

test('a program of another version is named', { skip: noScripts }, async t => {
  const { version } = await status({ binary, root: project(t).root });
  assert.equal(await checkProgram({ binary, version }), version);
  const [major, minor] = version.split('.');
  const near = script(t, `echo ${major}.${minor}.99`);
  assert.equal(await checkProgram({ binary: near, version }), `${major}.${minor}.99`);
  const other = await failed(checkProgram({ binary: script(t, 'echo 0.1.2'), version }));
  assert.equal(other.code, 'WRONG_VERSION');
  assert.match(other.message, new RegExp(`is version 0\\.1\\.2, and ${major}\\.${minor} is needed`));
});

test('a host keeps the rules in its own folder and under its own name', async t => {
  const { root, graph, write } = project(t, { folder: OWN });
  const host = { binary, root, folder: OWN, command: 'host rules' };
  assert.equal((await lessons(['query', '--file', 'src/a.ts'], host)).lessons[0].rule, 'Rule first.');
  assert.match((await failed(lessons(['show', 'nothing'], host))).message, /Run `host rules topics`/);
  const input = JSON.stringify({ cwd: tmpdir(), tool_name: 'Edit', tool_input: { file_path: join(root, 'src/a.ts') } });
  assert.match((await run(['hook'], { ...host, input })).stdout, /Rule first\./);

  write(`${OWN}/links.json`, JSON.stringify([{ id: 'first', check: 'tests.a' }]));
  const at = { ...host, failedChecks: ['tests.a'] };
  assert.equal((await recall(at))[0].id, 'first');
  assert.deepEqual(await augment([], graph, at), { lessons: [{ id: 'first', rule: 'Rule first.' }] });
  assert.equal(sync(root, undefined, { folder: OWN }).linked, 1);
  assert.ok(existsSync(join(root, OWN, 'cache/project.idx')) && !existsSync(join(root, '.oncebit')));
  assert.deepEqual(await lessons(['index', 'validate', '--project'], host), { lessons: 1 });
  for (const folder of ['../rules', '/rules', '.git/rules', '']) {
    assert.throws(() => sync(root, undefined, { folder }), /folder/, folder);
  }
});

test('the first rule goes to the project that the file of the host marks', async t => {
  const { root, write } = project(t, { folder: 'other/.oncebit' });
  write('.git/HEAD', '');
  write('part/host.yaml', '');
  write('part/src/a.ts', '');
  const host = { binary, root: join(root, 'part/src'), marker: 'host.yaml' };
  const at = async options => (await status({ ...host, ...options })).root;
  assert.equal(await at(), join(root, 'part').replaceAll('\\', '/'));
  assert.equal(await at({ marker: undefined }), root.replaceAll('\\', '/'));
  await lessons(['add', 'Keep it.', '--topic', 't', '--topic-summary', 'T.', '--file', 'a.ts'], host);
  assert.ok(existsSync(join(root, 'part/.oncebit/lessons.json')) && !existsSync(join(root, '.oncebit')));
  assert.match((await failed(status({ ...host, marker: 'part/host.yaml' }))).message, /^--marker: "part\/host\.yaml" is no name of a file/);
});

test('what the program says has neither its name nor the one of a host in front', async t => {
  const { root, graph, write } = project(t);
  write('.oncebit/links.json', JSON.stringify([{ id: 'first', check: 'tests.a' }, { id: 'first' }]));
  for (const [command, name] of [[undefined, 'oncebit'], ['host', 'host'], ['host.v1+x rules', 'host.v1+x']]) {
    const host = { binary, root, command };
    const said = [];
    await lessons(['index', 'candidates', '--check', 'tests.a'], { ...host, onNotice: text => said.push(text) });
    assert.match(said.join('\n'), /^\.oncebit\/links\.json: link 2 is left out/);
    const { warning } = await augment([], graph, { ...host, failedChecks: ['tests.a'] });
    assert.match(warning, /^Oncebit: \.oncebit\/links\.json: link 2/);
    const index = await failed(lessons(['index', 'validate', '--project'], host));
    assert.match(index.message, /^no snapshot in /);
    assert.ok(index.stderr.startsWith(`${name}: no snapshot in `), index.stderr);
    const empty = await failed(recall({ ...host, root: join(root, 'src'), folder: 'a/b', failedChecks: ['x'] }));
    assert.match(empty.message, /^there are no rules here/);
  }
  // A command that the program refuses still gives its answer.
  assert.match((await failed(lessons(['topics'], { binary, root, command: '(x' }))).message, /^--as: /);
});

test('status tells about unreadable rules and does not fail', async t => {
  const { root, write } = project(t);
  const graph = join(root, '.oncebit/lessons.json').replaceAll('\\', '/');
  const ready = await status({ binary, root });
  assert.deepEqual([ready.state, ready.lessons, ready.graph, ready.isSetUp], ['ready', 1, graph, false]);
  write('.oncebit/lessons.json', '{');
  const broken = await status({ binary, root });
  assert.deepEqual([broken.state, broken.problem], ['unreadable', 'CORRUPT_GRAPH']);
  assert.match(broken.message, /could not be parsed/);
  assert.equal((await failed(status({ binary: join(root, 'absent') }))).code, 'PROGRAM_MISSING');
});

test('a host gets the command line to start the server or a hook itself', t => {
  const { root } = project(t);
  const { file, args } = commandLine(['mcp'], { binary, root, folder: OWN, command: 'host rules', marker: 'host.yaml' });
  assert.deepEqual([file, args], [binary, [`--root=${root}`, `--folder=${OWN}`, '--as=host rules', '--marker=host.yaml', 'mcp']]);
  const ask = '{"jsonrpc":"2.0","id":1,"method":"tools/list"}\n';
  const { stdout } = spawnSync(file, args, { input: ask, encoding: 'utf8' });
  assert.deepEqual(JSON.parse(stdout).result.tools, JSON.parse(readFileSync('src/mcp/tools.json', 'utf8')));
  assert.deepEqual(commandLine(['hook'], { binary }).args, ['hook']);
});

test('what the program says beside a good answer is not lost', async t => {
  const { root, write } = project(t);
  write('.oncebit/links.json', JSON.stringify([{ id: 'first', check: 'tests.a' }, { id: 'first' }]));
  const said = [];
  const ids = await lessons(['index', 'candidates', '--check', 'tests.a'], { binary, root, onNotice: text => said.push(text) });
  assert.deepEqual(ids, ['first']);
  assert.equal(said.length, 1);
  assert.match(said[0], /^\.oncebit\/links\.json: link 2 is left out/);
});
