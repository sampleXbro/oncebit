// The scripts that put a release together, with small files and a fake gh. Nothing leaves this computer.
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { root, sum, tempDir } from './release.mjs';

const skip = process.platform === 'win32' && 'releases are put together on Linux';
const TARGETS = [
  'aarch64-apple-darwin.tar.gz', 'aarch64-pc-windows-msvc.zip', 'aarch64-unknown-linux-musl.tar.gz',
  'x86_64-apple-darwin.tar.gz', 'x86_64-pc-windows-msvc.zip', 'x86_64-unknown-linux-musl.tar.gz',
];
const BOTTLES = ['arm64_big_sur', 'arm64_linux', 'big_sur', 'x86_64_linux'].map(tag => `oncebit-1.2.3.${tag}.bottle.tar.gz`);
const address = 'https://github.com/sampleXbro/oncebit/releases/download/v1.2.3';

/** A copy of the scripts and templates in a project of version 1.2.3. */
function project(t, entry = '## [1.2.3] - 2026-02-01') {
  const dir = tempDir(t);
  for (const name of ['scripts', 'packaging', 'install.sh', 'install.ps1']) cpSync(join(root, name), join(dir, name), { recursive: true });
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').replace(/^version = .*$/m, 'version = "1.2.3"');
  writeFileSync(join(dir, 'Cargo.toml'), cargo);
  writeFileSync(join(dir, 'CHANGELOG.md'), `# Changelog\n\n${entry}\n\n### Added\n\n- New.\n\n## [1.2.2] - 2026-01-01\n\n- Old.\n\n[1.2.3]: https://x\n`);
  mkdirSync(join(dir, 'dist'));
  for (const name of [...BOTTLES, ...TARGETS.map(target => `oncebit-1.2.3-${target}`)]) writeFileSync(join(dir, 'dist', name), name);
  return dir;
}

function run(dir, args, env = {}) {
  const done = spawnSync('sh', ['scripts/release.sh', ...args], { cwd: dir, encoding: 'utf8', env: { ...process.env, ...env }, timeout: 30_000 });
  return { code: done.status, out: done.stdout, err: done.stderr };
}

test('a tag must fit the version and a dated entry of the changelog', { skip }, t => {
  const dir = project(t);
  assert.deepEqual(run(dir, ['check', 'v1.2.3']), { code: 0, out: '1.2.3\n', err: '' });
  assert.deepEqual(run(dir, ['check']), { code: 0, out: '1.2.3\n', err: '' });
  assert.match(run(dir, ['check', 'v1.2.4']).err, /tag v1\.2\.4 does not fit version 1\.2\.3/);
  assert.match(run(dir, ['check', '1.2.3']).err, /does not fit/);
  const open = project(t, '## [1.2.3] - Unreleased');
  assert.equal(run(open, ['check']).code, 0, 'a dry run needs no date');
  assert.match(run(open, ['check', 'v1.2.3']).err, /needs a date/);
  assert.match(run(project(t, '## [1.2.30] - 2026-02-01'), ['check']).err, /CHANGELOG\.md has no entry for 1\.2\.3/);
});

test('the notes are the entry of this version', { skip }, t => {
  assert.equal(run(project(t), ['notes']).out, '\n### Added\n\n- New.\n\n');
});

test('assemble renders both manifests with the real checksums and lists every file', { skip }, t => {
  const dir = project(t);
  const result = run(dir, ['assemble', 'dist']);
  assert.equal(result.code, 0, result.err);
  const names = [...BOTTLES, ...TARGETS.map(target => `oncebit-1.2.3-${target}`), 'install.ps1', 'install.sh', 'oncebit.json', 'oncebit.rb'].sort();
  assert.deepEqual(readdirSync(join(dir, 'dist')).sort(), ['SHA256SUMS', ...names]);
  const hash = name => sum(join(dir, 'dist', name));
  assert.equal(readFileSync(join(dir, 'dist/SHA256SUMS'), 'utf8'), names.map(name => `${hash(name)}  ${name}\n`).join(''));

  const formula = readFileSync(join(dir, 'dist/oncebit.rb'), 'utf8');
  const pairs = [...formula.matchAll(/url "(\S+\.tar\.gz)"\n\s+sha256 "(\w+)"/g)].map(([, url, sha]) => [url, sha]);
  const expected = TARGETS.filter(target => target.endsWith('.tar.gz')).map(target => `oncebit-1.2.3-${target}`);
  assert.deepEqual(Object.fromEntries(pairs), Object.fromEntries(expected.map(name => [`${address}/${name}`, hash(name)])));
  const bottles = Object.fromEntries([...formula.matchAll(/any_skip_relocation, (\w+): +"(\w+)"/g)].map(([, tag, sha]) => [`oncebit-1.2.3.${tag}.bottle.tar.gz`, sha]));
  assert.deepEqual(bottles, Object.fromEntries(BOTTLES.map(name => [name, hash(name)])));
  assert.match(formula, new RegExp(`root_url "${address}"`));
  assert.doesNotMatch(formula, /\{\{/);

  assert.deepEqual(JSON.parse(readFileSync(join(dir, 'dist/oncebit.json'), 'utf8')), {
    version: '1.2.3',
    description: 'Lessons for coding agents, shown before the same mistake happens again',
    homepage: 'https://github.com/sampleXbro/oncebit',
    license: 'MIT',
    architecture: Object.fromEntries([['64bit', 'x86_64'], ['arm64', 'aarch64']].map(([key, cpu]) => {
      const name = `oncebit-1.2.3-${cpu}-pc-windows-msvc`;
      return [key, { url: `${address}/${name}.zip`, hash: hash(`${name}.zip`), extract_dir: name }];
    })),
    bin: 'oncebit.exe',
  });
});

test('a formula with one bottle has no spaces that brew style refuses', { skip }, t => {
  const dir = project(t);
  for (const name of BOTTLES) {
    writeFileSync(join(dir, 'dist/SHA256SUMS'), `${sum(join(dir, 'dist', name))}  ${name}\n`);
    const args = ['scripts/render.sh', 'packaging/homebrew/oncebit.rb.tmpl', 'dist', 'file:///there'];
    const { stdout } = spawnSync('sh', args, { cwd: dir, encoding: 'utf8' });
    const lines = stdout.split('\n').filter(line => line.includes('cellar:'));
    const tag = name.split('.').at(-4);
    assert.deepEqual(lines, [`    sha256 cellar: :any_skip_relocation, ${tag}: "${sum(join(dir, 'dist', name))}"`]);
  }
});

test('assemble stops when an archive or a bottle is missing', { skip }, t => {
  const dir = project(t);
  for (const name of ['oncebit-1.2.3-x86_64-pc-windows-msvc.zip', BOTTLES[0]]) {
    spawnSync('rm', [join(dir, 'dist', name)]);
    const result = run(dir, ['assemble', 'dist']);
    assert.notEqual(result.code, 0);
    assert.ok(result.err.includes(`${name} is missing`), result.err);
  }
});

/** A gh that writes down its calls. It has a release in the given state and counts the uploaded files. */
function fakeGh(dir, state, uploaded) {
  mkdirSync(join(dir, 'bin'));
  writeFileSync(join(dir, 'bin/gh'), `#!/bin/sh
[ "$2" = create ] && cat > "${dir}/notes"
echo "$1 $2 $3 $4" >> "${dir}/calls"
case "$*" in
  *isDraft*) ${state === undefined ? 'echo "release not found" >&2; exit 1' : `echo ${state}`} ;;
  *assets*) echo ${uploaded} ;;
esac\n`, { mode: 0o755 });
  const calls = () => readFileSync(join(dir, 'calls'), 'utf8').trim().split('\n');
  return { env: { PATH: `${join(dir, 'bin')}:${process.env.PATH}` }, calls };
}

test('publish makes a draft with all files first', { skip }, t => {
  for (const [state, deleted] of [[undefined, []], ['true', ['release delete v1.2.3 --yes']]]) {
    const dir = project(t);
    const gh = fakeGh(dir, state, 10);
    const result = run(dir, ['publish', 'v1.2.3', 'dist'], gh.env);
    assert.equal(result.code, 0, result.err);
    assert.deepEqual(gh.calls(), [
      'release view v1.2.3 --json', ...deleted, 'release create v1.2.3 --draft', 'release view v1.2.3 --json', 'release edit v1.2.3 --draft=false',
    ]);
    assert.equal(readFileSync(join(dir, 'notes'), 'utf8'), '\n### Added\n\n- New.\n\n');
  }
});

test('publish never touches a release that is out, and none with a missing file', { skip }, t => {
  const out = project(t);
  const old = fakeGh(out, 'false', 10);
  assert.match(run(out, ['publish', 'v1.2.3', 'dist'], old.env).err, /already published/);
  assert.deepEqual(old.calls(), ['release view v1.2.3 --json']);
  const half = project(t);
  const gh = fakeGh(half, undefined, 9);
  assert.match(run(half, ['publish', 'v1.2.3', 'dist'], gh.env).err, /9 of 10 files/);
  assert.ok(!gh.calls().some(call => call.startsWith('release edit')));
});

test('npm gets the programs first, and a second run skips what is out', { skip }, t => {
  const dir = project(t);
  const systems = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-arm64', 'win32-x64'];
  const names = [...systems.map(system => `@oncebit/${system}`), 'oncebit'];
  mkdirSync(join(dir, 'npm/package'), { recursive: true });
  const files = names.map(name => {
    const file = `npm/${name.replace('@', '').replace('/', '-')}-1.2.3.tgz`;
    writeFileSync(join(dir, 'npm/package/package.json'), `${JSON.stringify({ name, version: '1.2.3' }, null, 2)}\n`);
    spawnSync('tar', ['-czf', file, '-C', 'npm', 'package/package.json'], { cwd: dir });
    return file;
  });
  spawnSync('rm', ['-r', join(dir, 'npm/package')]);
  mkdirSync(join(dir, 'bin'));
  // It knows a package after it was published, and refuses the fourth one the first time.
  writeFileSync(join(dir, 'bin/npm'), `#!/bin/sh
case "$1" in
  view) grep -qxF "$2" out 2>/dev/null && echo 1.2.3 ;;
  publish)
    if [ "$2" = "${files[3]}" ] && [ ! -e failed ]; then touch failed; echo 'no answer' >&2; exit 1; fi
    echo "$*" >>calls
    echo "$(tar -xOzf "$2" package/package.json | sed -n 's/.*"name": "\\(.*\\)",/\\1/p')@1.2.3" >>out ;;
esac\n`, { mode: 0o755 });
  const env = { PATH: `${join(dir, 'bin')}:${process.env.PATH}` };
  const calls = () => readFileSync(join(dir, 'calls'), 'utf8').trim().split('\n');
  assert.notEqual(run(dir, ['npm', 'npm'], env).code, 0);
  assert.equal(calls().length, 3);
  const second = run(dir, ['npm', 'npm'], env);
  assert.equal(second.code, 0, second.err);
  assert.equal(second.out, names.slice(0, 3).map(name => `${name} 1.2.3 is out already.\n`).join(''));
  assert.deepEqual(calls(), files.map(file => `publish ${file} --access public`));

  spawnSync('rm', [join(dir, files[2])]);
  assert.match(run(dir, ['npm', 'npm'], env).err, /6 of 7 packages are here\. Nothing is published\./);
});
