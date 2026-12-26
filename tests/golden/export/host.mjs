// Shared by the exporters: loads modules of a checked-out AgentsMesh and writes a golden file.
// Usage of an exporter: cd AGENTSMESH && node_modules/.bin/tsx EXPORTER OUT [AGENTSMESH]
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const [out, host = process.cwd()] = process.argv.slice(2);

/** How many random cases to make; set CASES for a wider local check. */
export const cases = Number(process.env.CASES ?? 150);

/** The same for an area with large cases: the file in the repository holds only `few`. */
export const casesOr = (few) => Number(process.env.CASES ?? few);

/** Import `src/<path>.ts` of AgentsMesh. */
export const load = (path) => import(`${resolve(host)}/src/${path}.ts`);

export const save = (data) => writeFileSync(out, `${JSON.stringify(data)}\n`);

/** AgentsMesh texts with the name of this program (see docs/agentsmesh-port.md), also right after `\n` in JSON. */
export const rename = (text) =>
  text
    .replace(/(\\n|\b)(?:oncebit )?agentsmesh (lessons|init)\b/g, '$1oncebit $2')
    .replace(/\b(this|installed|Upgrade) agentsmesh\b/g, '$1 oncebit')
    .replace(/\bagentsmesh only writes\b/g, 'oncebit only writes')
    .replace(/\b([Tt]he) agentsmesh one\b/g, '$1 oncebit one')
    .replace(/(^|\\n)agentsmesh: /gm, '$1oncebit: ');

/** The result of a call, or its error text. */
export const attempt = (run) => {
  try {
    return run();
  } catch (e) {
    return { error: rename(e.message), code: e.code };
  }
};

/** Repeatable random choices. */
export function random(seed = 1) {
  let state = seed;
  const int = (n) => {
    state = (Math.imul(state, 1103515245) + 12345) & 0x7fffffff;
    return (state >>> 8) % n;
  };
  const pick = (list) => list[int(list.length)];
  return { int, pick, text: (list, max) => Array.from({ length: int(max + 1) }, () => pick(list)).join('') };
}
