// The roadmap's acceptance tests for recall, on a real graph (see both.mjs).
import assert from 'node:assert/strict';
import { readdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, test } from 'node:test';
import { lessons as fromNode } from '../../adapters/agentsmesh/lessons.mjs';
import { talk } from '../parity/mcp.mjs';
import { answers, bash, call, edit, failed } from '../parity/steps.mjs';
import { Both, binary, original, pathFor, run, spread, triggersOf } from './both.mjs';

const graph = JSON.parse(original);
const globs = triggersOf(graph, 'file_glob').filter(([, glob]) => !/[[\]!(]/.test(glob));
const files = spread([...new Set(globs.map(([, glob]) => pathFor(glob)))], 24);
const words = triggersOf(graph, 'keyword').map(([, text]) => text);
/** Commands from patterns of plain words, such as `\bgit commit\b`. */
const commands = triggersOf(graph, 'command_pattern')
  .map(([, pattern]) => pattern.replace(/\\b|[\^$]/g, '').replace(/\\s[+*]?/g, ' '))
  .filter((text) => /^[\w -]+$/.test(text));
const CALLS = 11;
const idsIn = (stdout) => [...stdout.matchAll(/- \[([^\]]+)\] /g)].map((match) => match[1]);

/** One hook call on both sides: the same answer. Returns what our side said. */
async function hook(both, step) {
  const sides = [both.host, both.ours];
  const [host, ours] = await Promise.all(sides.map((side) => run(side, ['hook'], { stdin: step.stdin })));
  assert.deepEqual(ours, host, step.stdin);
  return ours.stdout;
}

describe('recall from a real graph', { concurrency: 3 }, () => {
  test('0.3.0: the same queries and budgets give the same ids, order and text', async (t) => {
    const both = await Both.start(t);
    const budgets = [[], ['--limit', '3'], ['--max-tokens', '150'], ['--all'], ['--ids', '--limit', '25'], ['--always']];
    const queries = [
      ...files.map((file) => ['--file', file]),
      ...spread(commands, 8).map((command) => ['--cmd', command]),
      ...spread(words, 8).map((text) => ['--keyword', text]),
      ...spread(words, 4).map((text, i) => ['--keyword', `${text} before a commit`, '--file', files[i], '--cmd', 'git commit -m x']),
    ];
    let found = 0;
    const work = queries.entries();
    await Promise.all(Array.from({ length: 3 }, async () => {
      for (const [i, query] of work) {
        const { stdout } = await both.lessons(['query', ...query, ...budgets[i % budgets.length]]);
        if (stdout !== '(no matching lessons)\n') found += 1;
        await both.lessons(['query', ...query, ...budgets[(i + 1) % budgets.length], '--json']);
      }
    }));
    t.diagnostic(`${queries.length} queries, ${found} with lessons`);
    assert.ok(found > queries.length * 0.7);
  });

  test('0.3.0: the third match still appears after two were shown', async (t) => {
    const both = await Both.start(t);
    const ask = async (...more) => {
      const { stdout } = await both.lessons(['query', '--file', files[0], '--session', 's1', '--json', ...more]);
      return JSON.parse(stdout).data.lessons.map((lesson) => lesson.id);
    };
    const { stdout } = await both.lessons(['query', '--file', files[0], '--all', '--json']);
    const all = JSON.parse(stdout).data.lessons.map((lesson) => lesson.id);
    assert.ok(all.length > 2, `only ${all.length} lessons for ${files[0]}`);
    assert.deepEqual(await ask('--limit', '2'), all.slice(0, 2));
    assert.deepEqual(await ask('--limit', '1'), all.slice(2, 3));
  });

  test('0.4.0: only a matching failure that comes back shows a lesson again', async (t) => {
    const both = await Both.start(t);
    const command = commands[0];
    const first = idsIn(await hook(both, bash(command)));
    assert.ok(first.length, `nothing for ${command}`);
    assert.deepEqual(idsIn(await hook(both, bash(command))).filter((id) => first.includes(id)), []);
    for (let i = 0; i < 2; i += 1) await hook(both, failed({ command: 'curl example.invalid' }, 'Exit code 1\nno network'));
    assert.deepEqual(idsIn(await hook(both, bash(command))).filter((id) => first.includes(id)), []);
    for (let i = 0; i < 2; i += 1) await hook(both, failed({ command }, 'Exit code 1\nlock held'));
    const again = await hook(both, bash(command));
    assert.match(again, /RECURRENT FAILURE/);
    assert.ok(idsIn(again).some((id) => first.includes(id)));
    // The logs of both programs hold the same deliveries, so only shown lessons count.
    await both.lessons(['stats', '--json']);
    const logs = [both.host, both.ours].map((side) => side.tree()['project/.agentsmesh/lessons/outcome-log.jsonl']);
    assert.equal(logs[1], logs[0]);
  });

  test('0.5.0: command line, MCP server, hook and Node.js give the same lessons', async (t) => {
    const both = await Both.start(t);
    for (const file of files.slice(0, 5)) {
      const { stdout } = await both.lessons(['query', '--file', file, '--limit', '5', '--json']);
      const expected = JSON.parse(stdout).data.lessons.map((lesson) => lesson.id);
      const [, served] = answers((await talk(both.ours, [binary], [call('query', { file, limit: 5 })], {})).stdout);
      assert.deepEqual(served.lessons.map((lesson) => lesson.id), expected, `MCP, ${file}`);
      const shown = idsIn(await hook(both, edit(file, { session_id: file })));
      assert.deepEqual(shown, expected.slice(0, shown.length), `hook, ${file}`);
      const data = await fromNode(['query', '--file', file, '--limit', '5'], { binary, root: both.ours.root });
      assert.deepEqual(data.lessons.map((lesson) => lesson.id), expected, `Node.js, ${file}`);
    }
  });

  test('0.5.0: damaged caches change nothing', async (t) => {
    const both = await Both.start(t);
    const before = await hook(both, edit(files[1], { session_id: 'one' }));
    assert.ok(idsIn(before).length);
    await hook(both, bash('ls', { session_id: 'one' }));
    for (const side of [both.host, both.ours]) spoil(join(side.dir, 'tmp'));
    assert.equal(await hook(both, edit(files[1], { session_id: 'one' })), before);
    await hook(both, bash('ls', { session_id: 'one' }));
  });
});

// Alone, after the others, so that they do not disturb the clock.
test('0.5.0: how long an agent waits', async (t) => {
  const both = await Both.start(t);
  const steps = {
    'an edit': (i) => edit(files[i], { session_id: `s${i}` }),
    'a command without lessons': (i) => bash('ls', { session_id: `s${i}` }),
  };
  for (const [name, step] of Object.entries(steps)) {
    const [host, ours] = [await wait(both.host, step), await wait(both.ours, step)];
    t.diagnostic(`${name}: AgentsMesh ${host.toFixed(0)} ms, Oncebit ${ours.toFixed(0)} ms, median of ${CALLS}`);
    assert.ok(ours <= host * 1.2, `${name} takes longer than with AgentsMesh`);
  }
});

async function wait(side, step) {
  const times = [];
  for (let i = 0; i < CALLS; i += 1) {
    const began = performance.now();
    await run(side, ['hook'], { stdin: step(i).stdin });
    times.push(performance.now() - began);
  }
  return times.sort((a, b) => a - b)[times.length >> 1];
}

/** Replaces the content of every file in a folder by half a JSON text. */
function spoil(folder) {
  for (const name of readdirSync(folder)) {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) spoil(path);
    else writeFileSync(path, '{"version":1,"ses');
  }
}
