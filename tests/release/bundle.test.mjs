// A host can be one single file. The bundler must find every file of the package, because none is there later.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { root, tempDir } from './release.mjs';
import { unpacked, version } from './registry.mjs';

const isWindows = process.platform === 'win32';
const hasBun = spawnSync('bun', ['--version'], { shell: isWindows }).status === 0;
const skip = (isWindows && 'the small programs of this test are shell scripts') || (!hasBun && 'no bun here');

const HOST = `import * as oncebit from 'oncebit';
async function main([binary]) {
  const attempt = async call => { try { return await call(); } catch (error) { return [error.code, error instanceof oncebit.OncebitError]; } };
  console.log(JSON.stringify([
    oncebit.version, oncebit.tools,
    await attempt(() => oncebit.programPath()), await attempt(() => oncebit.run(['topics'])),
    await oncebit.run(['in'], { binary, input: 'é' }), oncebit.commandLine(['mcp'], { binary, folder: 'x' }).args,
  ]));
}
main(process.argv.slice(2));`;

for (const format of ['esm', 'cjs']) {
  test(`a host in one file works without its packages (${format})`, { skip }, t => {
    const { dir, program } = unpacked(t, true);
    writeFileSync(join(dir, 'host.mjs'), HOST);
    const alone = tempDir(t);
    const file = join(alone, format === 'esm' ? 'host.mjs' : 'host.cjs');
    const built = spawnSync('bun', ['build', 'host.mjs', '--target=node', `--format=${format}`, `--outfile=${file}`], { cwd: dir, encoding: 'utf8' });
    assert.equal(built.status, 0, built.stderr);
    assert.equal(readdirSync(alone).length, 1);
    // The file may hold the path of the package on the computer that built it.
    rmSync(join(dir, 'node_modules/oncebit'), { recursive: true });
    const done = spawnSync(process.execPath, [file, program], { cwd: alone, encoding: 'utf8', env: { PATH: '/usr/bin:/bin' } });
    assert.equal(done.status, 0, done.stderr);
    assert.deepEqual(JSON.parse(done.stdout), [
      version, JSON.parse(readFileSync(join(root, 'src/mcp/tools.json'), 'utf8')),
      ['PROGRAM_MISSING', true], ['PROGRAM_MISSING', true],
      { exitCode: 0, stdout: 'é', stderr: '' }, ['--folder=x', 'mcp'],
    ]);
  });
}
