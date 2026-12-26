// Two equal copies of a real graph, one for AgentsMesh and one for this program.
//   ONCEBIT_AGENTSMESH_CLI  dist/cli.js of a trusted AgentsMesh build
//   ONCEBIT_GRAPH           the lessons.json to copy, such as the pinned one of VALIDATION.md
//   ONCEBIT_BIN             the program to test (default: target/release/oncebit)
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { GRAPH } from '../parity/steps.mjs';
import { normalize } from '../parity/normalize.mjs';
import { Side, yamlOf } from '../parity/side.mjs';

const { ONCEBIT_AGENTSMESH_CLI: cli, ONCEBIT_GRAPH: source, ONCEBIT_BIN: bin = 'target/release/oncebit' } = process.env;
if (!cli || !source) throw new Error('set ONCEBIT_AGENTSMESH_CLI and ONCEBIT_GRAPH, see VALIDATION.md');

export const binary = resolve(bin);
export const original = readFileSync(source, 'utf8');
const programs = { agentsmesh: [process.execPath, resolve(cli)], oncebit: [binary], yaml: yamlOf(resolve(cli)) };

export class Both {
  /** Copies of the graph in a Git repository, which are removed after the test. */
  static async start(t, files = {}) {
    const base = mkdtempSync(join(tmpdir(), 'oncebit-reference-'));
    t.after(() => rmSync(base, { recursive: true, force: true }));
    const both = new Both();
    both.host = new Side(base, 'host', programs);
    both.ours = new Side(base, 'ours', programs);
    both.host.program = 'agentsmesh';
    both.ours.program = 'oncebit';
    for (const side of [both.host, both.ours]) {
      side.write({ 'package.json': '{}', [GRAPH]: original, ...files });
      for (const args of [['init', '-q', '-b', 'main'], ['add', '-A'], ['commit', '-qm', 'start']]) {
        assert.equal((await side.exec(['git', ...args])).status, 0);
      }
    }
    return both;
  }

  /** One lessons command on both sides: the same exit code, output and graph. Returns what our side said. */
  async lessons(args, options = {}) {
    const label = `lessons ${JSON.stringify(args)}`;
    const [host, ours] = await Promise.all([this.host, this.ours].map((side) => run(side, args, options)));
    assert.deepEqual(ours, host, label);
    assert.equal(graphOf(this.ours), graphOf(this.host), `${label}: the saved graph`);
    return ours;
  }
}

export async function run(side, args, options) {
  const { status, stdout, stderr } = await side.exec([...programs[side.program], 'lessons', ...args], options);
  return { status, stdout: normalize(stdout, side), stderr: normalize(stderr, side) };
}

export const graphOf = (side) => readFileSync(side.path(GRAPH), 'utf8');

/** Every `n`th of a list, at most `count` of them. */
export const spread = (list, count) => list.filter((_, i) => i % Math.max(1, Math.floor(list.length / count)) === 0).slice(0, count);

/** A path that a glob matches, for the usual forms of a glob. */
export const pathFor = (glob) =>
  glob.replace(/\{([^,}]*)[^}]*\}/g, '$1').replaceAll('**/', 'some/').replaceAll('**', 'some/file.ts').replaceAll('*', 'name');

/** Active lessons with the patterns of one kind of trigger: `[id, pattern]`. */
export function triggersOf(graph, kind) {
  return Object.entries(graph.lessons)
    .filter(([, lesson]) => lesson.status === 'active')
    .flatMap(([id, lesson]) => lesson.triggers.map((trigger) => [id, graph.triggers[trigger]]))
    .filter(([, trigger]) => trigger?.kind === kind)
    .map(([id, trigger]) => [id, trigger.pattern]);
}
