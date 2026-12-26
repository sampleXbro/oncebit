// Writes effect.json: what the outcome and recall logs say about lessons, and why a graph cannot be read.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { summarizeEffectiveness } = await load('lessons/stats-effectiveness');
const { effectivenessScores } = await load('lessons/effectiveness');
const { loadEffectiveness, recurringFailure } = await load('lessons/outcome-log');
const { collectHealthFindings } = await load('lessons/validate-health');
const { loadLessonsGraphResilient } = await load('lessons/graph-store');
const { problemFromLoad } = await load('lessons/graph-problem');

const { int, pick } = random(11);
const some = <T,>(list: readonly T[], max: number): T[] => Array.from({ length: int(max + 1) }, () => pick(list));
const root = mkdtempSync(join(tmpdir(), 'oncebit-export-'));
mkdirSync(join(root, '.agentsmesh/lessons'), { recursive: true });
const put = (name: string, text: string | undefined) => {
  const path = join(root, '.agentsmesh/lessons', name);
  rmSync(path, { force: true });
  if (text !== undefined) writeFileSync(path, text);
};

const TRIGGERS = { f1: ['file_glob', 'src/*.ts'], f2: ['file_glob', 'docs/**'], c1: ['command_pattern', '\\bgit push\\b'], c2: ['command_pattern', '^npm'], k1: ['keyword', 'deploy'], k2: ['keyword', 'git push'], bad: ['command_pattern', '(x)\\1'] };
const KEYS = ['file:src/a.ts', 'file:src/deep/a.ts', 'file:docs/x.md', 'file:deploy/run.sh', 'cmd:git push', 'cmd:npm test', 'cmd:ls', 'cmd:', 'none', 'odd', 'file:'];
const LESSONS = ['a', 'b', 'c', '7', '10'];
// A lesson is [triggers, status, createdAt, always], an event [minutes, session, action, lesson or null].
type Row = [string[], string, string, boolean];
type Event = [number | null, string | null, string, string | null];
const START = Date.UTC(2026, 1, 1);
const expand = (rows: Record<string, Row>) => ({
  version: 2, topics: { t: { summary: 's' } },
  triggers: Object.fromEntries(Object.entries(TRIGGERS).map(([id, [kind, pattern]]) => [id, { kind, pattern }])),
  lessons: Object.fromEntries(Object.entries(rows).map(([id, [triggers, status, createdAt, always]]) => [id, { rule: `Rule ${id}.`, topics: ['t'], triggers, evidence: [], status, createdAt, ...(always ? { scope: 'always' } : {}) }])),
});
const event = ([minutes, session, contextKey, lessonId]: Event) => ({
  ts: minutes === null ? 'no date' : new Date(START + minutes * 60_000).toISOString(), contextKey, ...(session ? { session } : {}),
  ...(lessonId === null ? { kind: 'failure', errorClass: 'E' } : { kind: 'delivered', lessonId, rank: 0 }),
});
const makeRows = (): Record<string, Row> => Object.fromEntries(LESSONS.map((id) => [id, [[...new Set([pick(Object.keys(TRIGGERS)), ...some([...Object.keys(TRIGGERS), 'missing'], 2)])], pick(['active', 'active', 'active', 'deprecated']), pick(['2026-01-01', '2026-03-01T00:00:00Z']), int(6) === 0]]));
const makeEvents = (): Event[] => {
  let minutes = 0;
  const [keys, ids, failures] = [some(KEYS, 1).concat(pick(KEYS)), some(LESSONS, 1).concat(pick([...LESSONS, 'gone'])), 2 + int(3)];
  const sessions = pick([['s1'], ['s1', 's1', 's2', null]]);
  return Array.from({ length: int(16) }, () => {
    minutes += pick([0, 0, 1, 1, 5, 29, 30, 31, -3]);
    return [int(20) === 0 ? null : minutes, pick(sessions), pick(keys), int(failures) === 0 ? null : pick(ids)];
  });
};
/** A lesson that is shown before every failure it is about, now and then with one that comes too late. */
const makeBlamed = (rows: Record<string, Row>): Event[] => {
  const [trigger, ...matching] = pick([['f1', 'file:src/a.ts'], ['c1', 'cmd:git push'], ['k1', 'file:deploy/run.sh', 'cmd:deploy'], ['k2', 'cmd:git push', 'file:git/push.md']]);
  rows.a = [[trigger!], pick(['active', 'active', 'deprecated']), '2026-01-01', false];
  const late = int(8);
  let minutes = 0;
  return Array.from({ length: 1 + int(5) }, (_, i): Event[] => {
    minutes += 40;
    const failure = pick(int(9) ? matching : KEYS);
    return [[minutes, 's1', 'none', 'a'], [minutes + (i === late ? 31 : pick([0, 1, 30])), 's1', failure, null]];
  }).flat();
};
const lines = (rows: unknown[]) => rows.map((row) => `${JSON.stringify(row)}\n`).join('');
const plain = (findings: unknown) => rename(JSON.stringify(findings));
const pairs = (scores: ReadonlyMap<string, number>) => [...scores].sort(([a], [b]) => (a < b ? -1 : 1));
const effects = Array.from({ length: cases }, (_, i) => {
  const rows = makeRows();
  const events = i % 2 ? makeBlamed(rows) : makeEvents();
  const [graph, all] = [expand(rows), events.map(event)];
  put('outcome-log.jsonl', lines(all));
  put('recall-log.jsonl', undefined);
  const wanted = some(LESSONS, 3);
  return { rows, events, wanted, stats: JSON.stringify(summarizeEffectiveness(all, graph)), scores: pairs(effectivenessScores(all, graph)), some: pairs(loadEffectiveness(root, graph, new Set(wanted))), findings: plain(collectHealthFindings(root, graph)) };
});

// A long recall log: row i has key i, stamp i and one id of these lists, going round.
const unused = Array.from({ length: Math.ceil(cases / 3) }, (_, i) => {
  const rows = makeRows();
  if (i % 3 === 0) for (let n = 0; n < pick([8, 9, 12]); n++) rows[`many-${n}`] = [['f1'], 'active', '2026-01-01', false];
  const log = { count: pick([499, 500, 500, 620]), keys: some(KEYS, 4).concat(int(2) ? 'file:src/a.ts' : []), ids: some([...LESSONS, 'gone'], 1), ts: some(['2026-02-01T00:00:00.000Z', '2026-04-01T10:00:00.000Z', '2026-04-02T10:00:00.000Z', 'no date'], 3).concat(int(8) ? '2026-01-01T00:00:00.001Z' : []) };
  if (int(3)) log.ts = ['2026-02-01T00:00:00.000Z', '2026-04-01T10:00:00.000Z'];
  const round = (list: string[], n: number) => (list.length ? list[n % list.length] : undefined);
  const recall = (n: number) => ({ ts: round(log.ts, n) ?? 'x', hasFile: true, hasCommand: false, hasKeyword: false, totalMatches: 0, returnedCount: 0, returnedTokens: 0, truncated: false, contextKey: round(log.keys, n), matchedByKind: { file: 0, command: 0, keyword: 0 }, lessonIds: [round(log.ids, n)].filter(Boolean) });
  put('outcome-log.jsonl', undefined);
  put('recall-log.jsonl', lines(Array.from({ length: log.count }, (_, n) => recall(n))));
  return { rows, log, findings: plain(collectHealthFindings(root, expand(rows))) };
});

// Repeated failures; the first number is minutes before now.
const recurring = [[], [[1, 'cmd:git', 'E']], [[1, 'cmd:git', undefined]], [[5, 'cmd:git', 'E'], [1, 'cmd:git', 'E']], [[5, 'cmd:git', 'E'], [1, 'cmd:git', 'F']], [[5, 'cmd:git', 'E'], [3, 'cmd:git', undefined], [1, 'cmd:ls', 'E']], [[1439, 'cmd:git', 'E'], [1, 'cmd:git', 'E']], [[1441, 'cmd:git', 'E'], [1, 'cmd:git', 'E']], [[-60, 'cmd:git', 'E'], [1, 'cmd:git', 'E']]]
  .map((rows) => {
    put('outcome-log.jsonl', lines(rows.map(([m, contextKey, errorClass]) => ({ ts: new Date(Date.now() - (m as number) * 60_000).toISOString(), kind: 'failure', contextKey, errorClass }))));
    const { errorClass, sameClassCount } = recurringFailure(root, 'cmd:git');
    return { rows: rows.map((row) => row.map((cell) => cell ?? null)), errorClass, sameClassCount };
  });

const good = expand({ a: [['f1'], 'active', '2026-01-01', false] });
const wrong = { ...good, extra: 1, lessons: { a: { ...good.lessons.a!, rule: '', status: 'x', topics: 3, evidence: [1] } } };
const mark = '<<<<<<< HEAD\n{}\n=======\n{ }\n>>>>>>> other\n';
const problems = [undefined, '', '{', '{"version":2,}', 'null', '[]', '{"version":3}', '{"version":2.5}', '{"version":1e30}', '{"version":"2"}', '\ufeff{"version":2}', mark, `x\n${mark}`, JSON.stringify(good), JSON.stringify(wrong), JSON.stringify({ ...wrong, topics: { t: {} }, lessons: {} }), 'a\tb', '{"a":\u0001}']
  .map((text) => {
    put('lessons.json', text);
    const problem = problemFromLoad(root, loadLessonsGraphResilient(root));
    return { text, kind: problem?.kind, message: problem === null ? undefined : rename(problem.message) };
  });
rmSync(root, { recursive: true });
save({ triggers: TRIGGERS, effects, unused, recurring, problems });
