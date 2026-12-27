// The types of the answers against real ones: a literal with a missing, a wrong or an unknown field does not compile.
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { lessons, status } from '../adapters/node/index.mjs';

const binary = resolve(process.env.ONCEBIT_BIN ?? 'target/release/oncebit');
const shell = process.platform === 'win32';
const noTypes = spawnSync('tsc', ['--version'], { shell }).status !== 0 && 'tsc is not here';

/** Every command, each kind of answer once. */
const CALLS = [
  ['status'], ['init', '--agent', 'claude'], ['init', '--agent', 'claude'], ['status'],
  ['add', 'Keep it.', '-t', 'build', '-S', 'Build.', '-f', 'src/*.ts', '-k', 'type check', '-e', 'commit:abc'],
  ['add', 'Keep it.', '-t', 'build', '-c', '^npm run x', '-k', 'state of the art'],
  ['add', 'Second one.', '-t', 'build', '-A'], ['add', 'Third one about the parser.', '-t', 'build', '-f', 'src/*.ts'],
  ['query', '-f', 'src/a.ts', '-i'], ['query', '-f', 'src/a.ts', '-f', 'src/b.ts', '-s', 's1'], ['query', '-f', 'src/a.ts', '-s', 's1'],
  ['query', '-k', 'parser', '-A'], ['query', '-c', 'npm run x'], ['topics'], ['list'], ['show', 'build'], ['stats'], ['validate'],
  ['untrigger', 'build-keep-it', 'nothing'], ['deprecate', 'build-keep-it', '--superseded-by', 'build-second-one'],
  ['merge', 'build-third-one-about-the-parser', 'build-second-one'], ['list'], ['prune', '--cap', '1'], ['prune', '--apply'],
  ['strip-markers', '-n'], ['resolve'], ['add', 'No topic.'], ['show', 'nothing'],
];

test('the types of the answers fit what the program says', { skip: noTypes }, async t => {
  const dir = mkdtempSync(join(tmpdir(), 'oncebit-answers-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const root = join(dir, 'project');
  mkdirSync(join(root, 'src'), { recursive: true });
  spawnSync('git', ['init', '-q', root]);
  writeFileSync(join(root, 'src/a.ts'), '');
  const seen = [['status', await status({ binary, root: dir })]];
  for (const args of CALLS) {
    // A refusal has the same fields with empty values.
    seen.push([args[0], await lessons(args, { binary, root }).catch(error => error.data)]);
  }
  writeFileSync(join(root, '.oncebit/config.json'), '{ "telemetry": true }');
  for (const args of [['query', '-f', 'src/a.ts'], ['stats']]) seen.push([args[0], await lessons(args, { binary, root })]);
  writeFileSync(join(root, '.oncebit/lessons.json'), '{');
  seen.push(['status', await status({ binary, root })], ['query', await lessons(['query', '-f', 'a'], { binary, root })]);

  const types = resolve('adapters/node/answers.d.mts').replaceAll('\\', '/');
  const lines = seen.map(([name, data], i) => `export const a${i}: Answers['${name}'] = ${JSON.stringify(data)};`);
  const file = join(dir, 'answers.mts');
  writeFileSync(file, [`import type { Answers } from ${JSON.stringify(types)};`, ...lines].join('\n'));
  const { status: code, stdout } = spawnSync('tsc', ['--strict', '--noEmit', '--allowImportingTsExtensions', '--target', 'es2022', '--module', 'nodenext', file], { shell, encoding: 'utf8' });
  const problems = stdout.replace(/\((\d+),\d+\)/g, (at, line) => `${at} ${lines[line - 2]?.slice(0, 300)}`);
  assert.equal(code, 0, problems);
  const missing = ['query', 'add', 'list', 'topics', 'show', 'status', 'stats', 'validate', 'prune', 'deprecate', 'merge', 'untrigger', 'resolve', 'strip-markers', 'init']
    .filter(name => !seen.some(([seenName]) => seenName === name));
  assert.deepEqual(missing, []);
});
