// install.sh against a release on this computer, in each shell that this system has.
import { spawn, spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, symlinkSync, truncateSync, writeFileSync } from 'node:fs';
import { delimiter, join } from 'node:path';
import { packFakes, publish, root, serve, tempDir, UNIX_TARGETS } from './release.mjs';

const script = join(root, 'install.sh');
const skip = process.platform === 'win32' && 'install.ps1 is for Windows';
const which = name => process.env.PATH.split(delimiter).map(dir => join(dir, name)).find(existsSync);
const shells = [['sh'], ['dash'], ['bash', '--posix'], ['zsh', '--emulate', 'sh'], ['busybox', 'sh']].filter(([name]) => which(name));

/** One computer: its own home, temporary folder and release. */
async function place(t, version = '1.2.3') {
  const dir = tempDir(t);
  for (const name of ['home', 'tmp', 'pack', 'tools', 'releases']) mkdirSync(join(dir, name));
  const releases = join(dir, 'releases');
  const files = packFakes(join(dir, 'pack'), version);
  publish(releases, version, files);
  const { url, asked } = await serve(t, releases);
  const env = {
    PATH: `${join(dir, 'tools')}:${process.env.PATH}`, HOME: join(dir, 'home'), TMPDIR: join(dir, 'tmp'),
    SHELL: '/bin/zsh', ONCEBIT_BASE_URL: url,
  };
  return { dir, releases, files, url, asked, env, program: join(dir, 'home/.local/bin/oncebit') };
}

function install(env, shell = ['sh'], text) {
  const [name, ...options] = shell;
  const child = spawn(which(name), text === undefined ? [...options, script] : options, { env, timeout: 30_000 });
  // It can refuse something and end before this reaches it.
  child.stdin.on('error', () => {});
  child.stdin.end(text ?? '');
  const out = { output: '' };
  for (const stream of [child.stdout, child.stderr]) stream.on('data', data => { out.output += data; });
  return new Promise(done => child.on('close', code => done({ code, ...out })));
}

const tool = (dir, name, body) => writeFileSync(join(dir, 'tools', name), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
const uname = (dir, system, cpu) => tool(dir, 'uname', `case "$1" in -m) echo ${cpu} ;; *) echo ${system} ;; esac`);
const says = (program, word = '--version') => spawnSync(program, [word], { encoding: 'utf8' }).stdout.trim();
const list = dir => readdirSync(dir, { recursive: true }).map(String).sort();

/** A failed run names its reason and leaves nothing behind. */
function refused(computer, result, reason) {
  assert.notEqual(result.code, 0, result.output);
  assert.match(result.output, reason);
  assert.deepEqual(list(computer.env.HOME).filter(name => name !== '.local' && name !== '.local/bin'), []);
  assert.deepEqual(list(computer.env.TMPDIR), []);
}

for (const shell of shells) {
  test(`installs the newest version, ${shell.join(' ')}`, { skip }, async t => {
    const computer = await place(t);
    const result = await install(computer.env, shell);
    assert.equal(result.code, 0, result.output);
    assert.equal(says(computer.program), '1.2.3');
    assert.equal(statSync(computer.program).mode & 0o777, 0o755);
    // Nothing else in the home folder, so no profile was touched.
    assert.deepEqual(list(computer.env.HOME), ['.local', '.local/bin', '.local/bin/oncebit']);
    assert.deepEqual(list(computer.env.TMPDIR), []);
    assert.match(result.output, /echo 'export PATH="\$HOME\/\.local\/bin:\$PATH"' >> ~\/\.zshrc/);
  });

  test(`refuses a wrong checksum and keeps the old program, ${shell.join(' ')}`, { skip }, async t => {
    const computer = await place(t);
    assert.equal((await install(computer.env, shell)).code, 0);
    publish(computer.releases, '1.2.4', packFakes(join(computer.dir, 'pack'), '1.2.4'), {
      sums: UNIX_TARGETS.map(target => `${'0'.repeat(64)}  oncebit-1.2.4-${target}.tar.gz\n`).join(''),
    });
    const result = await install(computer.env, shell);
    assert.notEqual(result.code, 0);
    assert.match(result.output, /checksum/i);
    assert.equal(says(computer.program), '1.2.3');
    assert.deepEqual(list(computer.env.TMPDIR), []);
  });
}

test('takes the file of each system, and the arm64 one under Rosetta', { skip }, async t => {
  const systems = [
    ['Darwin', 'arm64', 'aarch64-apple-darwin', 0], ['Darwin', 'x86_64', 'x86_64-apple-darwin', 0],
    ['Darwin', 'x86_64', 'aarch64-apple-darwin', 1], ['Linux', 'x86_64', 'x86_64-unknown-linux-musl', 0],
    ['Linux', 'amd64', 'x86_64-unknown-linux-musl', 0], ['Linux', 'aarch64', 'aarch64-unknown-linux-musl', 0],
    ['Linux', 'arm64', 'aarch64-unknown-linux-musl', 0],
  ];
  for (const [system, cpu, target, translated] of systems) {
    const computer = await place(t);
    uname(computer.dir, system, cpu);
    tool(computer.dir, 'sysctl', `echo ${translated}`);
    const result = await install(computer.env);
    assert.equal(result.code, 0, result.output);
    assert.equal(says(computer.program, '--target'), target);
    assert.deepEqual(computer.asked, ['/latest/download/SHA256SUMS', `/download/v1.2.3/oncebit-1.2.3-${target}.tar.gz`]);
  }
});

test('explains what to do on a system without a file', { skip }, async t => {
  for (const [system, cpu, reason] of [
    ['FreeBSD', 'x86_64', /FreeBSD.*cargo install/s], ['Linux', 'riscv64', /riscv64.*cargo install/s],
    ['MINGW64_NT-10.0', 'x86_64', /install\.ps1/],
  ]) {
    const computer = await place(t);
    uname(computer.dir, system, cpu);
    refused(computer, await install(computer.env), reason);
    assert.deepEqual(computer.asked, []);
  }
});

test('takes a given version, with or without v', { skip }, async t => {
  const computer = await place(t);
  publish(computer.releases, '1.1.0', packFakes(join(computer.dir, 'pack'), '1.1.0'), { latest: false });
  for (const version of ['1.1.0', 'v1.1.0']) {
    assert.equal((await install({ ...computer.env, ONCEBIT_VERSION: version })).code, 0);
    assert.equal(says(computer.program), '1.1.0');
  }
  const other = await place(t);
  refused(other, await install({ ...other.env, ONCEBIT_VERSION: '9.9.9' }), /Cannot download .*v9\.9\.9\/SHA256SUMS/);
  refused(other, await install({ ...other.env, ONCEBIT_VERSION: '../1' }), /not a version/);
});

test('refuses a missing, cut or unlisted archive', { skip }, async t => {
  const missing = await place(t);
  publish(missing.releases, '1.2.3', [], { sums: readFileSync(join(missing.releases, 'latest/download/SHA256SUMS'), 'utf8') });
  spawnSync('rm', ['-r', join(missing.releases, 'download')]);
  refused(missing, await install(missing.env), /Cannot download/);

  const cut = await place(t);
  for (const file of cut.files) truncateSync(join(cut.releases, 'download/v1.2.3', file.split('/').at(-1)), 100);
  refused(cut, await install(cut.env), /checksum/i);

  const broken = await place(t);
  for (const file of broken.files) truncateSync(file, 100);
  publish(broken.releases, '1.2.3', broken.files);
  refused(broken, await install(broken.env), /Cannot unpack/);

  const unlisted = await place(t);
  publish(unlisted.releases, '1.2.3', unlisted.files, { sums: `${'0'.repeat(64)}  oncebit.rb\n` });
  refused(unlisted, await install(unlisted.env), /no program for/);
});

test('works with wget alone, and names both tools when none is there', { skip }, async t => {
  const computer = await place(t);
  const tools = join(computer.dir, 'only');
  mkdirSync(tools);
  for (const name of ['uname', 'sysctl', 'mktemp', 'rm', 'mkdir', 'cp', 'chmod', 'mv', 'tar', 'gzip', 'awk', 'sha256sum', 'shasum', 'sh', 'cut']) {
    if (which(name)) symlinkSync(which(name), join(tools, name));
  }
  const env = { ...computer.env, PATH: tools };
  refused(computer, await install(env), /curl or wget/);
  if (which('wget')) symlinkSync(which('wget'), join(tools, 'wget'));
  else writeFileSync(join(tools, 'wget'), `#!/bin/sh\n[ "$1 $2" = '-q -O' ] && exec ${which('curl')} -fsS -o "$3" "$4"\nexit 9\n`, { mode: 0o755 });
  const result = await install(env);
  assert.equal(result.code, 0, result.output);
  assert.equal(says(computer.program), '1.2.3');
});
