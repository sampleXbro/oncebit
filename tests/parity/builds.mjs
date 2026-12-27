// Compares two builds of this program on random calls: the same calls in two equal projects must give the same exit codes,
// output and files. This is the check for a change that must not be seen, such as a faster one. Unlike run.mjs it needs no
// AgentsMesh, and it also makes damaged and hostile files, where the two programs may differ on purpose.
//
// Usage: node tests/parity/builds.mjs OLD NEW [--calls 5000] [--seed 1] [--jobs 4] [--graph lessons.json --log outcome-log.jsonl]
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { talk } from './mcp.mjs';
import { difference } from './normalize.mjs';
import { odd, real } from './odd.mjs';
import { Side } from './side.mjs';

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    calls: { type: 'string', default: '5000' }, seed: { type: 'string', default: '1' }, jobs: { type: 'string', default: '4' },
    graph: { type: 'string' }, log: { type: 'string' },
  },
});
if (positionals.length !== 2) throw new Error('usage: builds.mjs OLD NEW [--calls N] [--seed N] [--jobs N] [--graph FILE --log FILE]');
const [old, now] = positionals.map((path) => [resolve(path)]);
const programs = { agentsmesh: old, oncebit: now };
const sample = values.graph && { graph: readFileSync(values.graph, 'utf8'), log: readFileSync(values.log, 'utf8') };

/** The other random sequences, made for the comparison with AgentsMesh. */
Object.assign(process.env, { ONCEBIT_RANDOM: '1', ONCEBIT_SEED: values.seed });
process.env.ONCEBIT_RANDOM = String(Math.ceil(Number(values.calls) / 250));
const lists = await Promise.all(['random', 'hook-random'].map((name) => import(`./scenarios/${name}.mjs`)));
const known = lists.flatMap((list) => list.default);

/** Endless scenarios: of six, four are odd ones, one is a known one and one has the real graph. */
function scenario(turn) {
  const seed = Number(values.seed) * 100_000 + turn;
  if (sample && turn % 6 === 5) return real(seed, sample);
  return (turn % 6 === 4 && known[Math.floor(turn / 6)]) || odd(seed);
}

async function perform(side, command, step) {
  if (step.files) side.write(step.files);
  if (step.edit) side.edit(step.edit, step.change);
  if (step.git) return side.exec(['git', ...side.fill(step.git)], step);
  if (step.mcp) return talk(side, command, step.mcp, step);
  if (step.run) return side.exec([...command, ...side.fill(step.run)], step);
  return { status: 0, stdout: '', stderr: '' };
}

/**
 * A text without what differs between two equal runs: folders, ids of processes, and times from after `since`. Unlike
 * normalize.mjs it leaves every other time as it is, because both projects start with the same files.
 */
function clean(text, side, since) {
  const time = (at) => (raw) => (at(raw) >= since ? '<now>' : raw);
  return side.names.reduce((out, dir) => out.replaceAll(dir, '<side>'), text)
    .replace(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z/g, time(Date.parse))
    .replace(/\b1[5-9]\d{11}(?:\.\d+)?\b/g, time(Number))
    .replace(/(__|cmdidx\/)[0-9a-z]+\.json\b/g, '$1<root>.json')
    .replace(/\bmcp-\d+-[0-9a-z]+/g, 'mcp-<id>')
    .replace(/\.\d+\.tmp\b/g, '.<temp file>')
    .replace(/\.merge_file_\w+/g, '.merge_file_<id>');
}

/** The files of a side, without those of Git. Bytes that are no text stay visible in `latin1`. */
function filesOf(side, since) {
  const found = {};
  for (const entry of readdirSync(side.dir, { recursive: true, withFileTypes: true })) {
    const path = join(entry.parentPath, entry.name);
    const name = clean(relative(side.dir, path), side, since);
    if (/^bin|\/\.git(\/|$)/.test(name)) continue;
    found[name] = entry.isFile() ? clean(readFileSync(path, 'latin1'), side, since) : 'no file';
  }
  return found;
}

const count = { calls: 0, projects: 0, recalled: 0, warned: 0 };

/** The first difference of a scenario, or nothing. */
async function compare({ files, steps }, base) {
  const since = Date.now();
  const sides = ['a', 'b'].map((name) => new Side(base, name, programs));
  sides[0].program = 'agentsmesh';
  sides[1].program = 'oncebit';
  for (const side of sides) side.write(files ?? {});
  for (const [i, step] of steps.entries()) {
    const results = await Promise.all(sides.map((side) => perform(side, programs[side.program], step)));
    if (step.run || step.mcp) count.calls += 1;
    if (/- \[|"id"/.test(results[0].stdout)) count.recalled += 1;
    if (results[0].stdout.includes('RECURRENT FAILURE')) count.warned += 1;
    const seen = sides.map((side, at) => {
      const said = ['status', 'stdout', 'stderr'].map((key) => [key, clean(String(results[at][key]), side, since)]);
      return { ...Object.fromEntries(said), ...filesOf(side, since) };
    });
    for (const name of new Set(seen.flatMap(Object.keys))) {
      const [a = '(missing)', b = '(missing)'] = seen.map((all) => all[name]);
      if (a !== b) return `step ${i + 1} ${JSON.stringify(step).slice(0, 600)}\n  ${name}: ${difference(a, b)}`;
    }
  }
  return null;
}

const began = Date.now();
let turn = 0;
let different = 0;
await Promise.all(Array.from({ length: Number(values.jobs) }, async () => {
  while (count.calls < Number(values.calls) && different < 5) {
    const made = scenario(turn++);
    const base = mkdtempSync(join(tmpdir(), 'oncebit-builds-'));
    try {
      const found = await compare(made, base);
      count.projects += 1;
      if (found) {
        different += 1;
        console.log(`DIFFERENT ${made.name}, ${found}`);
      }
    } finally {
      rmSync(base, { recursive: true, force: true });
    }
  }
}));
const seconds = ((Date.now() - began) / 1000).toFixed(0);
console.log(
  `${count.calls} calls in ${count.projects} projects, ${count.recalled} gave lessons, ${count.warned} warned of a failure that came back; `
  + `${different} projects differ, ${seconds} s`,
);
if (different || !count.calls) process.exitCode = 1;
