// Where install.sh puts the program, what it replaces and what it says about PATH.
import { spawn, spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { once } from 'node:events';
import { join } from 'node:path';
import { packFakes, publish, root, tempDir } from './release.mjs';

const script = join(root, 'install.sh');
const skip = process.platform === 'win32' && 'install.ps1 is for Windows';
const version = program => spawnSync(program, ['--version'], { encoding: 'utf8' }).stdout.trim();

function place(t) {
  const dir = tempDir(t);
  for (const name of ['home', 'tmp', 'pack', 'releases']) mkdirSync(join(dir, name));
  const release = (name, program) => publish(join(dir, 'releases'), name, packFakes(join(dir, 'pack'), name, program));
  release('1.2.3');
  const env = {
    PATH: process.env.PATH, HOME: join(dir, 'home'), TMPDIR: join(dir, 'tmp'), SHELL: '/bin/sh',
    ONCEBIT_BASE_URL: `file://${encodeURI(join(dir, 'releases'))}`,
  };
  return { dir, release, env, program: join(dir, 'home/.local/bin/oncebit') };
}

const run = (env, options = {}) => {
  const done = spawnSync('sh', [script], { env, encoding: 'utf8', timeout: 30_000, ...options });
  return { code: done.status, output: done.stdout + done.stderr };
};

test('uses a folder with spaces, and a relative one', { skip }, t => {
  const { dir, env } = place(t);
  for (const [setting, folder] of [[join(dir, 'my programs/bin'), 'my programs/bin'], ['here/bin', 'here/bin']]) {
    const result = run({ ...env, ONCEBIT_INSTALL_DIR: setting }, { cwd: dir });
    assert.equal(result.code, 0, result.output);
    assert.equal(version(join(dir, folder, 'oncebit')), '1.2.3');
    assert.deepEqual(readdirSync(join(dir, folder)), ['oncebit']);
  }
});

test('a slash at the end of the folder changes nothing', { skip }, t => {
  const { dir, env } = place(t);
  const folder = join(dir, 'bin');
  const result = run({ ...env, PATH: `${folder}:${env.PATH}`, ONCEBIT_INSTALL_DIR: `${folder}/` });
  assert.equal(result.code, 0, result.output);
  assert.ok(result.output.includes(`Installed ${folder}/oncebit\n`), result.output);
  assert.doesNotMatch(result.output, /export PATH/);
});

test('replaces an older program, also a link, but never a folder', { skip }, t => {
  const { dir, release, env, program } = place(t);
  assert.equal(run(env).code, 0);
  release('1.3.0');
  assert.equal(run(env).code, 0);
  assert.equal(version(program), '1.3.0');
  spawnSync('sh', ['-c', 'mv "$1" "$2/elsewhere" && ln -s "$2/elsewhere" "$1"', 'x', program, dir]);
  release('1.4.0');
  assert.equal(run(env).code, 0);
  assert.equal(version(program), '1.4.0');
  assert.equal(version(join(dir, 'elsewhere')), '1.3.0');
  mkdirSync(join(dir, 'taken/oncebit'), { recursive: true });
  const result = run({ ...env, ONCEBIT_INSTALL_DIR: join(dir, 'taken') });
  assert.notEqual(result.code, 0);
  assert.match(result.output, /is a folder/);
  assert.deepEqual(readdirSync(join(dir, 'taken'), { recursive: true }), ['oncebit']);
});

test('keeps the old program when the new one does not start or is another version', { skip }, t => {
  const { release, env, program } = place(t);
  assert.equal(run(env).code, 0);
  for (const [name, text, reason] of [
    ['1.3.0', '#!/bin/sh\nexit 126\n', /does not start/], ['1.4.0', '#!/bin/sh\necho 1.2.0\n', /says it is version 1\.2\.0/],
  ]) {
    release(name, () => text);
    const result = run(env);
    assert.notEqual(result.code, 0);
    assert.match(result.output, reason);
    assert.equal(version(program), '1.2.3');
    assert.deepEqual(readdirSync(join(program, '..')), ['oncebit']);
  }
});

test('gives the PATH line of the shell, and none when the folder is on PATH', { skip }, t => {
  const { dir, env, program } = place(t);
  const folder = join(program, '..');
  for (const [shell, line] of [
    ['/usr/bin/fish', 'fish_add_path "$HOME/.local/bin"'], ['/bin/dash', 'export PATH="$HOME/.local/bin:$PATH"'],
    ['/bin/bash', process.platform === 'darwin' ? '~/.bash_profile' : '~/.bashrc'], ['/bin/zsh', '~/.zshrc'],
  ]) {
    assert.ok(run({ ...env, SHELL: shell }).output.includes(line), shell);
  }
  const ready = run({ ...env, PATH: `${folder}:${env.PATH}` });
  assert.doesNotMatch(ready.output, /PATH/);
  const first = join(dir, 'first');
  mkdirSync(first);
  writeFileSync(join(first, 'oncebit'), '#!/bin/sh\n', { mode: 0o755 });
  assert.ok(run({ ...env, PATH: `${first}:${folder}:${env.PATH}` }).output.includes(`${first}/oncebit`));
});

test('takes files only over https, or from this computer', { skip }, t => {
  const { env } = place(t);
  for (const base of ['http://example.com/releases', 'ftp://example.com']) {
    const result = run({ ...env, ONCEBIT_BASE_URL: base });
    assert.notEqual(result.code, 0);
    assert.match(result.output, /must start with https/);
  }
});

test('a cut download of the script does nothing', { skip }, t => {
  const { env } = place(t);
  const text = readFileSync(script, 'utf8');
  const cuts = [...Array(60).keys()].map(part => Math.floor((text.length - 1) * part / 60));
  // The last cuts are inside the line that starts the work.
  for (const end of [...cuts, text.trimEnd().length - 1, text.trimEnd().lastIndexOf('\n') + 1]) {
    spawnSync('sh', [], { env, input: text.slice(0, end), timeout: 30_000 });
    assert.deepEqual(readdirSync(env.HOME), [], `cut at ${end}`);
    assert.deepEqual(readdirSync(env.TMPDIR), [], `cut at ${end}`);
  }
  assert.equal(spawnSync('sh', [], { env, input: text }).status, 0);
  assert.ok(existsSync(join(env.HOME, '.local/bin/oncebit')));
});

const dist = process.env.ONCEBIT_DIST;
test('installs the real archive over a program that runs', { skip: skip || (!dist && 'set ONCEBIT_DIST to a folder made by scripts/package.sh') }, async t => {
  const { dir, env, program } = place(t);
  const archives = readdirSync(dist).filter(name => /^oncebit-[\d.]+-.+\.tar\.gz$/.test(name));
  const number = archives[0].match(/^oncebit-([\d.]+)-/)[1];
  const real = join(dir, 'real');
  publish(real, number, archives.map(name => join(dist, name)));
  const settings = { ...env, ONCEBIT_BASE_URL: `file://${encodeURI(real)}` };
  assert.equal(run(settings).code, 0);
  assert.equal(version(program), number);
  const old = spawn(program, ['mcp'], { cwd: env.HOME, env });
  const ask = async id => {
    old.stdin.write(`{"jsonrpc":"2.0","id":${id},"method":"ping"}\n`);
    return String((await once(old.stdout, 'data', { signal: AbortSignal.timeout(10_000) }))[0]);
  };
  assert.match(await ask(1), /"id":1/);
  assert.equal(run(settings).code, 0);
  assert.match(await ask(2), /"id":2/, 'the old program still runs');
  assert.equal(version(program), number);
  old.stdin.end();
  assert.equal((await once(old, 'close'))[0], 0);
});
