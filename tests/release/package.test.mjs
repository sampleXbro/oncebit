// scripts/package.sh with a fake cargo: what is in an archive, and that the same commit gives the same bytes.
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { root, sum, tempDir } from './release.mjs';

const run = (command, args, options) => spawnSync(command, args, { encoding: 'utf8', timeout: 60_000, ...options });
const skip = process.platform === 'win32' && 'the workflow packs for real on Windows';
const hasZip = !skip && run('tar', ['--version']).stdout.includes('bsdtar');
const FILES = [
  'CHANGELOG.md', 'LICENSE', 'NOTICE', 'README.md',
  ...['cache.mjs', 'fields.mjs', 'graph.mjs', 'index.d.mts', 'index.mjs', 'lessons.mjs', 'program.mjs', 'projection.mjs', 'sync.mjs']
    .map(name => `adapters/agentsmesh/${name}`),
  'docs/commands.md', 'docs/contracts.md', 'docs/exact-index.md', 'docs/lessons.md',
  'examples/agentsmesh-links.json', 'examples/agentsmesh.mjs', 'examples/checkout.oncebit',
];

/** A project with a cargo that writes down its flags and makes a program with the given text. */
function project(t, text = dir => `flags of ${dir.length} letters`) {
  const dir = tempDir(t);
  for (const name of ['Cargo.toml', 'scripts', ...FILES]) cpSync(join(root, name), join(dir, name), { recursive: true });
  mkdirSync(join(dir, 'bin'));
  writeFileSync(join(dir, 'bin/cargo'), `#!/bin/sh
for target; do :; done
case "$target" in *windows*) exe=.exe ;; *) exe= ;; esac
mkdir -p "target/$target/release"
printf '%s' "$CARGO_ENCODED_RUSTFLAGS" >flags
printf '%s' '${text(dir)}' >"target/$target/release/oncebit$exe"\n`, { mode: 0o755 });
  const { CARGO_TARGET_DIR, ...env } = process.env;
  const pack = target => run('sh', ['scripts/package.sh', target], { cwd: dir, env: { ...env, PATH: `${join(dir, 'bin')}:${env.PATH}` } });
  return { dir, pack, version: readFileSync(join(dir, 'Cargo.toml'), 'utf8').match(/^version = "(.*)"$/m)[1] };
}

for (const [target, ending, program, isStatic] of [
  ['x86_64-unknown-linux-musl', '.tar.gz', 'oncebit', true], ['aarch64-apple-darwin', '.tar.gz', 'oncebit', false],
  ['x86_64-pc-windows-msvc', '.zip', 'oncebit.exe', true],
]) {
  test(`packs for ${target}`, { skip: skip || (ending === '.zip' && !hasZip && 'this tar cannot write a zip file') }, t => {
    const { dir, pack, version } = project(t);
    const first = pack(target);
    assert.equal(first.status, 0, first.stderr);
    const name = `oncebit-${version}-${target}`;
    assert.deepEqual(readdirSync(join(dir, 'dist')).sort(), ['SHA256SUMS', name + ending]);
    const file = join(dir, 'dist', name + ending);
    const digest = sum(file);
    assert.equal(readFileSync(join(dir, 'dist/SHA256SUMS'), 'utf8'), `${digest}  ${name}${ending}\n`);
    const listed = run('tar', ['-tf', file]).stdout.trim().split('\n');
    assert.deepEqual(listed, [...FILES, program].sort().map(entry => `${name}/${entry}`));
    mkdirSync(join(dir, 'out'));
    assert.equal(run('tar', ['-xf', file, '-C', join(dir, 'out')]).status, 0);
    assert.equal(statSync(join(dir, 'out', name, program)).mode & 0o777, 0o755);
    assert.equal(statSync(join(dir, 'out', name, 'README.md')).mode & 0o777, 0o644);
    const flags = readFileSync(join(dir, 'flags'), 'utf8').split('\x1f');
    assert.deepEqual(flags, [`--remap-path-prefix=${dir}=.`, ...(isStatic ? ['-Ctarget-feature=+crt-static'] : [])]);
    // Zip files hold times in steps of two seconds, so a second pack must not depend on the clock.
    run('sh', ['-c', 'sleep 2.1; touch README.md'], { cwd: dir });
    assert.equal(pack(target).status, 0);
    assert.equal(sum(file), digest);
  });
}

test('refuses a program that tells where it was built', { skip }, t => {
  const { dir, pack } = project(t, dir => `${dir}/src/main.rs`);
  const result = pack('x86_64-unknown-linux-musl');
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /holds the path of this folder/);
  assert.ok(!readdirSync(dir).includes('dist'));
});
