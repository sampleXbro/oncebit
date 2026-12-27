// Compares this program with AgentsMesh: the same steps in two equal projects must give the same exit
// codes, output and files. Every scenario runs twice: once with one program per project, once with the
// programs taking turns in both projects, which shows that each can read what the other wrote.
//
// Usage: ONCEBIT_AGENTSMESH_CLI=AGENTSMESH/dist/cli.js node tests/parity/run.mjs [part of a scenario name]...
//   ONCEBIT_BIN   the program to test (default: target/release/oncebit)
//   ONCEBIT_JOBS  scenarios at once (default: 4)
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { rename } from '../golden/export/host.mjs';
import { talk } from './mcp.mjs';
import { difference, normalize } from './normalize.mjs';
import { Side, yamlOf } from './side.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const cli = process.env.ONCEBIT_AGENTSMESH_CLI;
const bin = resolve(process.env.ONCEBIT_BIN ?? join(here, '../../target/release/oncebit'));
if (!cli || !existsSync(cli)) throw new Error('set ONCEBIT_AGENTSMESH_CLI to the dist/cli.js of an AgentsMesh build');
if (!existsSync(bin)) throw new Error(`no program at ${bin}; build it or set ONCEBIT_BIN`);

/** AgentsMesh stands in for our program when a scenario itself is checked; it keeps its own name. */
const standIn = execFileSync(bin, ['--version'], { encoding: 'utf8' }).startsWith('agentsmesh ');

const PROGRAMS = { agentsmesh: [process.execPath, resolve(cli)], oncebit: [bin], yaml: yamlOf(resolve(cli)) };

/**
 * Run one step on one side with one program and return what a user sees. `other` does the steps inside an
 * `mcp` step, while the server of `program` runs.
 */
async function perform(side, program, step, other = program) {
  const command = PROGRAMS[program];
  side.program = program;
  if (step.files) side.write(step.files);
  if (step.edit) side.edit(step.edit, step.change);
  for (const [name, minutes] of Object.entries(step.age ?? {})) side.age(name, minutes);
  for (const [name, bits] of Object.entries(step.mode ?? {})) side.mode(name, bits);
  if (step.git) return side.exec(['git', ...side.fill(step.git)], step);
  if (step.sh) return side.exec(['/bin/sh', '-c', side.fill(step.sh)], step);
  if (step.mcp) return talk(side, command, step.mcp, step, (inner) => perform(side, inner.with ?? other, inner));
  if (step.together) {
    const all = await Promise.all(step.together.map((args) => side.exec([...command, ...side.fill(args)], step)));
    const sorted = (key) => all.map((r) => r[key]).sort().join('\n');
    return { status: sorted('status'), stdout: sorted('stdout'), stderr: sorted('stderr') };
  }
  if (step.run) return side.exec([...command, ...side.fill(step.run)], step);
  return { status: 0, stdout: '', stderr: '' };
}

function label(step) {
  const what = step.run ?? step.git ?? step.sh ?? step.mcp ?? step.together ?? Object.keys(step.files ?? step);
  return `${JSON.stringify(what)}${step.stdin === undefined ? '' : ` < ${step.stdin}`}`.slice(0, 400);
}

/** Our program has a folder of its own for the rules of a new project. This file makes it a project of AgentsMesh. */
function placeOf({ files = {}, place = true }) {
  const isOfAgentsMesh = Object.keys(files).some((name) => name === 'agentsmesh.yaml' || name.startsWith('.agentsmesh/lessons'));
  return isOfAgentsMesh || !place ? {} : { 'agentsmesh.yaml': 'version: 1\ntargets: [claude-code]\n' };
}

/** Differences of one scenario; `turns` lets the programs take turns. */
async function compare(scenario, turns, base) {
  const sides = [new Side(base, 'a', PROGRAMS), new Side(base, 'b', PROGRAMS)];
  const found = [];
  for (const side of sides) side.write({ ...placeOf(scenario), ...scenario.files });
  for (const [i, step] of scenario.steps.entries()) {
    const order = turns && i % 2 ? ['oncebit', 'agentsmesh'] : ['agentsmesh', 'oncebit'];
    const programs = order.map((program) => step.with ?? program);
    const run = (side, s) => perform(side, programs[s], step, order[turns ? 1 - s : s]);
    const [a, b] = await Promise.all(sides.map(run));
    const say = (what, x, y) => found.push(`step ${i + 1} ${label(step)}\n  ${what} differs, ${difference(x, y)}`);
    for (const key of ['status', 'stdout', 'stderr']) {
      const clean = (r, side) => (step.view ?? ((t) => t))(normalize(String(r[key]), side), key);
      const [x, y] = [clean(a, sides[0]), clean(b, sides[1])];
      if (x !== y && !step.ignore?.includes(key)) say(key, x, y);
    }
    // Both sides are renamed before the comparison, so a wrong name in our own texts needs a look of its own.
    const ours = [a, b][programs.indexOf('oncebit')];
    const mixed = step.git || step.sh || step.mcp?.some((request) => (request.atOnce ?? [request]).some((inner) => inner.step));
    if (ours && !standIn && !mixed && !step.ignore?.includes('name')) {
      // hooks.yaml holds the first spelling, so that AgentsMesh finds the entry (docs/decisions.md). The second one
      // sends people to AgentsMesh on purpose.
      const text = `${ours.stdout}${ours.stderr}`
        .replaceAll('oncebit agentsmesh lessons hook', 'oncebit lessons hook')
        .replaceAll('If you use AgentsMesh, run `agentsmesh init`', '');
      if (rename(text) !== text) say('program name', rename(text), text);
    }
    const [s, t] = sides.map((side) => side.tree());
    for (const name of new Set([...Object.keys(s), ...Object.keys(t)])) {
      if (s[name] !== t[name] && !scenario.ignoreFiles?.some((p) => name.includes(p))) {
        say(`file ${name}`, s[name] ?? '(missing)', t[name] ?? '(missing)');
      }
    }
    if (found.length) break;
    try {
      step.expect?.(normalize(a.stdout, sides[0]), a.status, normalize(a.stderr, sides[0]));
    } catch (e) {
      return [`step ${i + 1} ${label(step)}\n  not as expected: ${e.message}`];
    }
  }
  return found;
}

async function check(scenario) {
  const found = [];
  for (const turns of scenario.turns === false ? [false] : [false, true]) {
    const base = mkdtempSync(join(tmpdir(), 'oncebit-parity-'));
    try {
      const differences = await compare(scenario, turns, base);
      found.push(...differences.map((d) => `${turns ? '(taking turns) ' : ''}${d}`));
    } catch (e) {
      found.push(`stopped: ${e.stack}`);
    } finally {
      rmSync(base, { recursive: true, force: true });
    }
  }
  return found;
}

const wanted = process.argv.slice(2);
const files = readdirSync(join(here, 'scenarios')).filter((f) => f.endsWith('.mjs')).sort();
const scenarios = [];
for (const file of files) {
  const { default: list } = await import(join(here, 'scenarios', file));
  scenarios.push(...list.map((s) => ({ ...s, name: `${file.slice(0, -4)}: ${s.name}` })));
}
const chosen = scenarios.filter((s) => !wanted.length || wanted.some((w) => s.name.includes(w)));
const queue = [...chosen];
let failed = 0;
await Promise.all(
  Array.from({ length: Number(process.env.ONCEBIT_JOBS ?? 4) }, async () => {
    for (let scenario = queue.shift(); scenario; scenario = queue.shift()) {
      const found = await check(scenario);
      if (found.length) failed += 1;
      console.log(`${found.length ? 'DIFFERENT' : 'same     '} ${scenario.name}`);
      for (const difference of found) console.log(`  ${difference.replaceAll('\n', '\n  ')}`);
    }
  }),
);
console.log(`${chosen.length - failed} of ${chosen.length} scenarios are the same`);
if (failed || !chosen.length) process.exitCode = 1;
