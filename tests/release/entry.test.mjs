// The entry of the npm package for a host program, unpacked and with a program of this test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { root } from './release.mjs';
import { unpacked, version } from './registry.mjs';

const skip = process.platform === 'win32' && 'the small programs of this test are shell scripts';

function install(t, withProgram) {
  const { dir, program } = unpacked(t, withProgram);
  /** Runs this text as a module of the project. */
  const node = (text, path = '/usr/bin:/bin') => {
    const file = join(dir, 'app.mjs');
    writeFileSync(file, `import * as oncebit from 'oncebit';\nconst failed = promise => promise.then(() => 'fine', error => error);\n${text}`);
    const done = spawnSync(process.execPath, [file], { cwd: dir, encoding: 'utf8', env: { PATH: path } });
    assert.equal(done.status, 0, done.stderr);
    return JSON.parse(done.stdout);
  };
  return { dir, program, node };
}

test('a host gets the version, the tools and each way to start the program', { skip }, t => {
  const { dir, program, node } = install(t, true);
  const got = node(`const { version, tools, run, lessons, checkProgram, commandLine, programPath } = oncebit;
    console.log(JSON.stringify([version, tools, await checkProgram(), await run(['code', '3']), await run(['in'], { input: 'é' }),
      await lessons(['query', '--file', 'a.ts']), commandLine(['mcp'], { folder: 'x' }), programPath(), Object.keys(oncebit).sort()]));`);
  assert.deepEqual(got, [
    version, JSON.parse(readFileSync(join(root, 'src/mcp/tools.json'), 'utf8')), version,
    { exitCode: 3, stdout: '', stderr: 'to people\n' }, { exitCode: 0, stdout: 'é', stderr: '' },
    { folder: dir, file: 'a.ts' }, { file: program, args: ['--folder=x', 'mcp'] }, program,
    ['OncebitError', 'augment', 'checkProgram', 'commandLine', 'lessons', 'programPath', 'project', 'recall', 'run', 'status', 'sync', 'tools', 'version'],
  ]);
});

test('without its program the package takes the one on PATH only when it fits', { skip }, t => {
  const { dir, node } = install(t, false);
  const put = (name, text) => {
    mkdirSync(join(dir, name));
    writeFileSync(join(dir, name, 'oncebit'), `#!/bin/sh\n${text}\n`, { mode: 0o755 });
    return `${join(dir, name)}:/usr/bin:/bin`;
  };
  const ask = `const error = await failed(oncebit.run(['topics']));
    console.log(JSON.stringify([error.code ?? error, error.message ?? '', error instanceof oncebit.OncebitError]));`;
  const missing = node(ask);
  assert.deepEqual([missing[0], missing[2]], ['PROGRAM_MISSING', true]);
  assert.match(missing[1], /Install oncebit again on this computer, with optional dependencies/);
  assert.deepEqual(node(ask, put('old', 'echo 0.1.2')).slice(0, 1), ['WRONG_VERSION']);
  const same = put('same', `echo ${version}`);
  assert.deepEqual(node(ask, same), ['fine', '', false]);
  // A host that starts the program itself gets the same one, and the same errors.
  const line = `let got; try { got = oncebit.commandLine(['mcp']); } catch (error) { got = error.code; }
    console.log(JSON.stringify(got));`;
  assert.deepEqual(node(line, same), { file: 'oncebit', args: ['mcp'] });
  assert.equal(node(line, join(dir, 'old')), 'WRONG_VERSION');
  // npm puts the launcher of this package on PATH, and it fails too. A program that hangs is no help either.
  assert.equal(node(line, put('launcher', 'echo "Install me." >&2; exit 1')), 'PROGRAM_MISSING');
  assert.equal(node(line, put('other', 'echo something else')), 'PROGRAM_MISSING');
  const start = Date.now();
  assert.equal(node(line, put('hangs', "trap '' TERM; while :; do sleep 0.1; done")), 'PROGRAM_MISSING');
  assert.ok(Date.now() - start < 15_000);
  assert.equal(node(line), 'PROGRAM_MISSING');
  // A lookup that fails leaves the rows of the host.
  const rows = node(`import { mkdirSync, writeFileSync } from 'node:fs';
    mkdirSync('.oncebit'); writeFileSync('.oncebit/links.json', '[]');
    const base = [{ id: 'a', rule: 'A.' }];
    console.log(JSON.stringify(await oncebit.augment(base, { lessons: {} }, { failedChecks: ['x'] })));`);
  assert.deepEqual(rows.lessons, [{ id: 'a', rule: 'A.' }]);
  assert.match(rows.warning, /^Oncebit lookup failed: the package .* is missing/);
});
