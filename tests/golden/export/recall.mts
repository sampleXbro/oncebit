// Writes recall.json: series of recalls in small projects, with the answers and the log of AgentsMesh.
// Usage: cd AGENTSMESH && CASES=44 SEED=6 node_modules/.bin/tsx recall.mts OUT
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative } from 'node:path';
import { casesOr, load, random, save } from './host.mjs';

for (const name of ['AGENTSMESH_SESSION_ID', 'CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'AGENTSMESH_LESSONS_CONTEXT', 'AGENTSMESH_LESSONS_TELEMETRY', 'AGENTSMESH_LESSONS_OUTCOME_LOG']) delete process.env[name];
const { recallLessons } = await load('lessons/recall');
const { recallAlwaysLessons } = await load('lessons/recall-always');
const { recallFromGraph } = await load('lessons/recall-core');
const { readGraphSnapshot } = await load('lessons/graph-snapshot');
const { seenStorePath } = await load('lessons/seen-store');

type Obj = Record<string, any>;
const { int, pick } = random(Number(process.env.SEED ?? 6));
const some = <T,>(max: number, list: readonly T[]): T[] => [...new Set(Array.from({ length: int(max + 1) }, () => pick(list)))];
const HOUR = 3_600_000;

const patterns: Record<string, string[]> = {
  file_glob: ['src/**', 'src/**', 'src/*.ts', 'src/*.ts', 'src/a.ts', '**/*.md', 'docs/**', '**/*', 'src/{a,b}.ts', '[bad', 'src/**/*.ts'],
  command_pattern: ['\\bgit commit\\b', '^pnpm', '\\btest\\b', 'git', '(bad'],
  keyword: ['release notes', 'lock file', 'git', 'installer', 'paths'],
};
const files = ['src/a.ts', 'src/a.ts', 'src/a.ts', 'src/b.ts', './src/a.ts', '$ROOT/src/lib/c.ts', 'docs/x.md', 'README.md', '/elsewhere/a.ts', 'src\\a.ts'];
const commands = ['git commit -m "x"', 'git commit -m "x"', 'pnpm test', 'pnpm test', 'npm run build', 'git push', 'ls'];
const tasks = ['Prepare the release notes', 'Update the installer and the lock file', 'normalize paths in git output', 'Write the changelog for a release', 'hello', ''];
const rules = [
  'Check the lock file before a release.', 'Write release notes in simple words.', 'Never edit the lock file by hand.', 'Normalize paths in the output to forward slashes.',
  'Run the tests before git commit.', 'Update the installer when a file moves.', `Keep the changelog short. ${'More words follow here. '.repeat(4)}`, 'Pr\u00fcfe die Pfade \u{1f600}.',
];
const days = ['2026-01-01', '2026-02-01', '2026-02-01T10:00:00Z', '2026-03-05'];

function makeGraph(): string {
  const odd = int(24);
  if (odd === 0) return pick(['{ nope', '{"version":2,"lessons":[],"topics":{},"triggers":{}}', '{"version":9,"what":1}', '']);
  const triggers: Obj = Object.fromEntries(Array.from({ length: 3 + int(7) }, (_, i) => {
    const kind = pick(Object.keys(patterns));
    return [`${pick(['t', 'u'])}-${i}`, { kind, pattern: pick(patterns[kind]!) }];
  }));
  const lessons: Obj = {};
  for (let i = 0, n = 3 + int(7); i < n; i++) {
    const status = pick(['active', 'active', 'active', 'active', 'deprecated']);
    lessons[pick([`l-${i}`, `m-${20 - i}`, String(i)])] = { rule: pick(rules), topics: [pick(['git', 'docs', 'paths']), ...(int(3) ? [] : ['all'])], triggers: [...new Set([pick(Object.keys(triggers)), ...some(2, Object.keys(triggers))])], evidence: [], status, createdAt: pick(days), ...(int(6) ? {} : { scope: 'always' }) };
  }
  const topics = Object.fromEntries(['git', 'docs', 'paths', 'all'].map((id) => [id, { summary: id }]));
  return JSON.stringify({ version: pick([1, 2, 2]), lessons, topics, triggers });
}
const several = (): string[] => Array.from({ length: 2 + int(3) }, () => pick(files));
const query = (): Obj => pick<() => Obj>([
  () => ({ file: pick(files) }), () => ({ file: pick(files) }), () => ({ command: pick(commands) }), () => ({ keyword: pick(tasks) }), () => ({ keyword: pick(tasks) }),
  () => ({ file: pick(files), command: pick(commands), keyword: pick(tasks) }), () => ({}),
  // One recall for several files, as the command line does it.
  () => ({ files: several() }), () => ({ files: several(), command: pick(commands), keyword: pick(tasks) }),
])();
function makeStep(): Obj {
  const session = pick([undefined, 's1', 's1', 's1', 's1', 's1', 's2', ' ']);
  const step: Obj = { session, noDedup: int(8) ? undefined : true, ttl: int(3) ? undefined : true, maxTokens: pick([undefined, undefined, undefined, null, 0, 12, 40]) };
  if (int(5) === 0) return { ...step, always: true };
  return { ...step, query: query(), limit: pick([undefined, undefined, undefined, 1, 3]), all: int(10) ? undefined : true, trim: int(10) ? undefined : int(3) };
}
/** A lesson that was shown three times, each time followed by a failure; `at` is minutes before now. */
const history = (id: string): Obj[] => [200, 150, 100].flatMap((at) => {
  const key = pick(['file:src/a.ts', 'cmd:git commit', 'file:docs/x.md']);
  return [{ at, kind: 'delivered', lessonId: id, contextKey: key, session: `h${at}` }, ...(int(4) ? [{ at: at - 5, kind: 'failure', contextKey: key, session: `h${at}` }] : [])];
});
const settings = ['{"telemetry":true}', '{"telemetry":true}', '{"recallLimit":2}', '{"recallMaxTokens":15}', '{"outcomeLog":false}', '{"recallLimit":"x","telemetry":true}', '{ nope', undefined];

const runs = [];
for (let i = 0; i < casesOr(44); i++) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-recall-')));
  const at = (name: string) => join(root, '.agentsmesh/lessons', name);
  mkdirSync(at(''), { recursive: true });
  const graph = int(30) ? makeGraph() : undefined;
  const config = pick(settings);
  const ids = [...(graph ?? '').matchAll(/"([\w-]+)":\{"rule"/g)].map((m) => m[1]!);
  const outcomes = int(2) ? some(2, ids).flatMap(history) : [];
  if (graph !== undefined) writeFileSync(at('lessons.json'), graph);
  if (config !== undefined) writeFileSync(at('config.json'), config);
  const now = Date.now();
  if (outcomes.length > 0) writeFileSync(at('outcome-log.jsonl'), outcomes.map(({ at: minutes, ...row }) => `${JSON.stringify({ ts: new Date(now - minutes * 60_000).toISOString(), ...row })}\n`).join(''));
  // The same action comes back often, or no lesson would be left out as seen.
  const usual = query();
  const steps = Array.from({ length: 2 + int(6) }, makeStep).map((step) => (step.query && int(3) ? { ...step, query: usual } : step));
  const answers = [];
  for (const { session, noDedup, ttl, maxTokens, always, query: asked, limit, all, trim } of steps) {
    const own = { sessionId: session, noDedup, ...(ttl ? { ttlMs: HOUR } : {}), ...(maxTokens === undefined ? {} : { maxTokens }) };
    if (always) {
      const got = await recallAlwaysLessons(root, own);
      answers.push({ always: got.lessons.map((l: Obj) => l.id), total: got.total, suppressed: got.suppressed });
      continue;
    }
    const { files: together, ...one } = asked;
    const queries = (together ?? [one.file]).map((name: string | undefined) => ({ ...one, ...(name === undefined ? {} : { file: name.replace('$ROOT', root) }) }));
    const options = { ...own, limit, all, ...(trim === undefined ? {} : { trim: (l: Obj[]) => l.slice(0, trim) }) };
    const snapshot = readGraphSnapshot(root);
    const many = queries.length > 1 && snapshot.load.status === 'ok';
    const got = many ? recallFromGraph(root, snapshot.load.graph, queries, options, snapshot.stamp) : await recallLessons(root, queries[0], options);
    answers.push({
      lessons: got.lessons.map((l: Obj) => [l.id, l.score, l.reason.matchedTriggers, l.reason.bm25, l.reason.specificity, l.reason.topicCoherence, l.reason.lexical === true]),
      total: got.totalMatches, suppressed: got.suppressed, corrupt: got.corrupt, newer: got.newerVersion,
    });
  }
  // The way up to `/` depends on the temp folder of the machine.
  const up = `file:${relative(root, '/')}/`;
  const log = existsSync(at('recall-log.jsonl')) ? readFileSync(at('recall-log.jsonl'), 'utf8').replace(/"ts":"[^"]+"/g, '"ts":""').replaceAll(up, 'file:$UP/') : undefined;
  runs.push({ graph, config, outcomes, steps, answers, log });
  for (const name of ['s1', 's2']) rmSync(seenStorePath(name, root), { force: true });
  rmSync(root, { recursive: true, force: true });
}
save(runs);
