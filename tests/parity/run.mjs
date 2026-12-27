// Runs every scenario with two builds of this program: the same steps in two equal projects must give the same exit
// codes, output and files, and what the scenario itself expects. Each one runs twice: once with one build per project,
// once with the builds taking turns in both projects, which shows that each can read what the other wrote.
//
// Usage: node tests/parity/run.mjs OLD [NEW] [--only PART_OF_A_NAME]... [--jobs 4]
// Without NEW the build runs against itself. That still checks what the scenarios expect, and that an answer does not
// depend on the folder or the time.
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { talk } from './mcp.mjs';
import { difference, normalize } from './normalize.mjs';
import { Side, builds } from './side.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { only: { type: 'string', multiple: true, default: [] }, jobs: { type: 'string', default: '4' } },
});
if (positionals.length < 1 || positionals.length > 2) throw new Error('usage: run.mjs OLD [NEW] [--only PART]... [--jobs N]');
const PROGRAMS = builds(positionals[0], positionals[1] ?? positionals[0]);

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
  if (step.mcp) return talk(side, command, step.mcp, step, (inner) => perform(side, other, inner));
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

/** A project of its own, unless the scenario has rules, a repository or `place: false`. */
function placeOf({ files = {}, place = true }) {
  const isProject = Object.keys(files).some((name) => name.startsWith('.oncebit') || name.startsWith('.git/'));
  return isProject || !place ? {} : { '.oncebit/config.json': '{}\n' };
}

/** Differences of one scenario; `turns` lets the programs take turns. */
async function compare(scenario, turns, base) {
  const sides = ['a', 'b'].map((name) => new Side(base, name, PROGRAMS));
  const found = [];
  for (const side of sides) side.write({ ...placeOf(scenario), ...scenario.files });
  for (const [i, step] of scenario.steps.entries()) {
    const order = turns && i % 2 ? ['new', 'old'] : ['old', 'new'];
    const run = (side, s) => perform(side, order[s], step, order[turns ? 1 - s : s]);
    const [a, b] = await Promise.all(sides.map(run));
    const say = (what, x, y) => found.push(`step ${i + 1} ${label(step)}\n  ${what} differs, ${difference(x, y)}`);
    for (const key of ['status', 'stdout', 'stderr']) {
      const clean = (r, side) => (step.view ?? ((t) => t))(normalize(String(r[key]), side), key);
      const [x, y] = [clean(a, sides[0]), clean(b, sides[1])];
      if (x !== y) say(key, x, y);
    }
    const [s, t] = sides.map((side) => side.tree());
    for (const name of new Set([...Object.keys(s), ...Object.keys(t)])) {
      if (s[name] !== t[name] && !scenario.ignoreFiles?.some((p) => name.includes(p))) {
        say(`file ${name}`, s[name] ?? '(missing)', t[name] ?? '(missing)');
      }
    }
    if (found.length) break;
    try {
      step.expect?.(normalize(b.stdout, sides[1]), b.status, normalize(b.stderr, sides[1]));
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

const files = readdirSync(join(here, 'scenarios')).filter((f) => f.endsWith('.mjs')).sort();
const scenarios = [];
for (const file of files) {
  const { default: list } = await import(join(here, 'scenarios', file));
  scenarios.push(...list.map((s) => ({ ...s, name: `${file.slice(0, -4)}: ${s.name}` })));
}
const chosen = scenarios.filter((s) => !values.only.length || values.only.some((w) => s.name.includes(w)));
const queue = [...chosen];
let failed = 0;
await Promise.all(
  Array.from({ length: Number(values.jobs) }, async () => {
    for (let scenario = queue.shift(); scenario; scenario = queue.shift()) {
      const found = await check(scenario);
      if (found.length) {
        failed += 1;
        console.log(`WRONG ${scenario.name}`);
        for (const difference of found) console.log(`  ${difference.replaceAll('\n', '\n  ')}`);
      }
    }
  }),
);
console.log(`${chosen.length - failed} of ${chosen.length} scenarios are right`);
if (failed || !chosen.length) process.exitCode = 1;
