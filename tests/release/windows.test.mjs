// install.ps1 with a real archive, in Windows PowerShell 5.1 and in PowerShell 7.
import { spawn, spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, truncateSync, writeFileSync } from 'node:fs';
import { once } from 'node:events';
import { join } from 'node:path';
import { publish, root, serve, tempDir } from './release.mjs';

const script = join(root, 'install.ps1');
const dist = process.env.ONCEBIT_DIST;
const skip = (process.platform !== 'win32' && 'install.ps1 is for Windows') || (!dist && 'set ONCEBIT_DIST to a folder made by scripts/package.sh');
const archive = skip ? '' : readdirSync(dist).find(name => name.endsWith('-windows-msvc.zip'));
const version = archive.match(/^oncebit-([\d.]+)-/)?.[1];
const shells = ['powershell.exe', 'pwsh.exe'].filter(name => !skip && spawnSync(name, ['-NoProfile', '-Command', '1']).status === 0);

async function place(t) {
  const dir = tempDir(t);
  for (const name of ['tmp', 'releases']) mkdirSync(join(dir, name));
  const releases = join(dir, 'releases');
  publish(releases, version, [join(dist, archive)]);
  const { url } = await serve(t, releases);
  const folder = join(dir, 'my programs');
  // PSModulePath of one PowerShell breaks the other one.
  const { PSModulePath, ...rest } = process.env;
  const env = { ...rest, TEMP: join(dir, 'tmp'), TMP: join(dir, 'tmp'), ONCEBIT_BASE_URL: url, ONCEBIT_INSTALL_DIR: folder, ONCEBIT_VERSION: '' };
  return { dir, releases, env, folder, program: join(folder, 'oncebit.exe') };
}

async function powershell(shell, args, env) {
  const child = spawn(shell, ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', ...args], { env, timeout: 120_000 });
  let output = '';
  for (const stream of [child.stdout, child.stderr]) stream.on('data', data => { output += data; });
  const [code] = await once(child, 'close');
  return { code, output };
}

// PowerShell breaks a long message anywhere, and version 7 draws a line before each part.
const flat = text => text.replace(/[\s|]+/g, '');
const tells = (output, message) => assert.ok(flat(output).includes(flat(message)), output);

const install = (shell, env, ...options) => powershell(shell, ['-File', script, ...options], env);
const says = program => spawnSync(program, ['--version'], { encoding: 'utf8' }).stdout.trim();

test('both kinds of PowerShell are here', { skip }, () => assert.deepEqual(shells, ['powershell.exe', 'pwsh.exe']));

for (const shell of shells) {
  test(`installs the newest and a given version, ${shell}`, { skip }, async t => {
    const computer = await place(t);
    for (const options of [[], ['-Version', version], ['-Version', `v${version}`]]) {
      const result = await install(shell, computer.env, ...options);
      assert.equal(result.code, 0, result.output);
      assert.equal(says(computer.program), version);
      assert.deepEqual(readdirSync(computer.folder), ['oncebit.exe']);
      assert.deepEqual(readdirSync(computer.env.TEMP), []);
      tells(result.output, '-AddToPath');
    }
    // The hint must lead to the same folder and version, not to a second program.
    const elsewhere = join(computer.dir, "it's here");
    const result = await install(shell, computer.env, '-InstallDir', elsewhere, '-Version', version);
    assert.equal(result.code, 0, result.output);
    assert.equal(says(join(elsewhere, 'oncebit.exe')), version);
    tells(result.output, `-InstallDir '${elsewhere.replaceAll("'", "''")}' -Version ${version} -AddToPath`);
  });

  test(`works through iex, and a cut script does nothing, ${shell}`, { skip }, async t => {
    const computer = await place(t);
    const text = readFileSync(script, 'utf8');
    const copy = join(computer.dir, 'part.ps1');
    const run = part => {
      writeFileSync(copy, part);
      return powershell(shell, ['-Command', `Get-Content -Raw -LiteralPath '${copy}' | Invoke-Expression`], computer.env);
    };
    for (const share of [0.2, 0.5, 0.8, 0.97]) {
      await run(text.slice(0, text.length * share));
      assert.ok(!existsSync(computer.folder), `cut at ${share}`);
    }
    await run(text.slice(0, text.trimEnd().lastIndexOf('\n') + 1));
    assert.ok(!existsSync(computer.folder), 'cut before the last line');
    const result = await run(text);
    assert.equal(result.code, 0, result.output);
    assert.equal(says(computer.program), version);
  });

  test(`refuses bad files and keeps the old program, ${shell}`, { skip }, async t => {
    const computer = await place(t);
    assert.equal((await install(shell, computer.env)).code, 0);
    const refused = async (reason, env = computer.env, ...options) => {
      const result = await install(shell, env, ...options);
      assert.notEqual(result.code, 0, result.output);
      tells(result.output, reason);
      assert.equal(says(computer.program), version);
      assert.deepEqual(readdirSync(computer.folder), ['oncebit.exe']);
      assert.deepEqual(readdirSync(computer.env.TEMP), []);
    };
    await refused('Cannot download', computer.env, '-Version', '9.9.9');
    await refused('not a version', computer.env, '-Version', '../1');
    await refused('must start with https', { ...computer.env, ONCEBIT_BASE_URL: 'http://example.com' });
    const file = join(computer.dir, archive);
    cpSync(join(dist, archive), file);
    publish(computer.releases, version, [file], { sums: `${'0'.repeat(64)}  ${archive}\n` });
    await refused('checksum');
    publish(computer.releases, version, [file], { sums: `${'0'.repeat(64)}  oncebit.json\n` });
    await refused('no program for');
    truncateSync(file, 1000);
    publish(computer.releases, version, [file]);
    await refused('Cannot unpack');
  });

  test(`replaces a program that runs, ${shell}`, { skip }, async t => {
    const computer = await place(t);
    assert.equal((await install(shell, computer.env)).code, 0);
    const old = spawn(computer.program, ['mcp'], { cwd: computer.dir });
    const ask = async id => {
      old.stdin.write(`{"jsonrpc":"2.0","id":${id},"method":"ping"}\n`);
      return String((await once(old.stdout, 'data', { signal: AbortSignal.timeout(20_000) }))[0]);
    };
    assert.match(await ask(1), /"id":1/);
    const result = await install(shell, computer.env);
    assert.equal(result.code, 0, result.output);
    assert.match(await ask(2), /"id":2/, 'the old program still runs');
    assert.equal(says(computer.program), version);
    old.stdin.end();
    await once(old, 'close');
    assert.equal((await install(shell, computer.env)).code, 0);
    assert.deepEqual(readdirSync(computer.folder), ['oncebit.exe'], 'the renamed program is gone');
  });

  // This one changes the account, so it runs only on a computer that is thrown away.
  test(`-AddToPath keeps the other entries as they are, ${shell}`, { skip: skip || (!process.env.CI && 'changes the PATH of the account') }, async t => {
    const computer = await place(t);
    const registry = (...args) => spawnSync('reg.exe', [...args], { encoding: 'utf8' });
    const read = () => registry('query', 'HKCU\\Environment', '/v', 'Path').stdout.match(/Path\s+(REG_\w+)\s+(.*)/);
    const before = read();
    registry('add', 'HKCU\\Environment', '/v', 'Path', '/t', 'REG_EXPAND_SZ', '/d', '%USERPROFILE%\\some tools', '/f');
    t.after(() => before && registry('add', 'HKCU\\Environment', '/v', 'Path', '/t', before[1], '/d', before[2].trim(), '/f'));
    for (let time = 0; time < 2; time++) {
      const result = await install(shell, computer.env, '-AddToPath');
      assert.equal(result.code, 0, result.output);
      const [, type, value] = read();
      assert.equal(type, 'REG_EXPAND_SZ');
      assert.equal(value.trim(), `%USERPROFILE%\\some tools;${computer.folder}`);
    }
    assert.notEqual(registry('query', 'HKCU\\Environment', '/v', 'ONCEBIT_PATH_CHANGED').status, 0);
  });
}
