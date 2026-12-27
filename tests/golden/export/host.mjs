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
export const rename = (text) => OWN.reduce((out, [from, to]) => out.replaceAll(from, to), renamed(text));

const renamed = (text) =>
  text
    .replace(/(\\n|\b)agentsmesh lessons(?=:)/g, '$1oncebit')
    .replace(/(\\n|\b)(?:oncebit )?agentsmesh (?:lessons (?=(?:query|add|list|topics|show|stats|validate|prune|deprecate|merge|untrigger|resolve|import|strip-markers|hook|help|<command>|--help)(?:[^\w-]|$))|(?=init\b))/g, '$1oncebit ')
    .replace(/\binit --lessons\b/g, 'init')
    .replace(/\b(Recalled )?agentsmesh lessons (?=for |merge-driver )/g, '$1oncebit lessons ')
    .replace(/\blessons merge-driver:/g, 'oncebit merge-driver:')
    .replace(/\b(this|installed|Upgrade) agentsmesh\b/g, '$1 oncebit')
    .replace(/\bagentsmesh (only writes|does not write)\b/g, 'oncebit $1')
    .replace(/\b([Tt]he) agentsmesh one\b/g, '$1 oncebit one')
    .replace(/(^|\\n)agentsmesh: /gm, '$1oncebit: ');

/** Texts of AgentsMesh that would send people to a program they may not have, or name a version that is not ours. */
const OWN = [
  ['This is your home folder: its .agentsmesh holds the global agentsmesh config, not a lessons project.', 'This is your home folder, not a project.'],
  [/the installed oncebit \(([^()\n]*)\) is older than the one this project was generated with \(([^()\n]*)\), so (.*?)\. Upgrade oncebit\./g,
    'this project was generated with AgentsMesh $2, newer than the $1 that this oncebit follows, so $3. Look for a newer oncebit.'],
  ['lessons is not fully set up here — run `oncebit init`, then `agentsmesh generate`, to wire recall + capture into your AI tools.',
    'Oncebit is not fully set up here. Run `oncebit init` to connect your agents.'],
  ['Run `oncebit init`, then `agentsmesh generate`, so agents recall this automatically.',
    'Run `oncebit init` and do the next step that it names, so agents recall this automatically.'],
];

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
