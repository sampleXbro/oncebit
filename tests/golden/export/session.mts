// Writes session.json: what a session has seen after a list of steps, and what its file holds.
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { cases, load, random, save } from './host.mjs';

process.env.TMPDIR = mkdtempSync(join(tmpdir(), 'oncebit-export-'));
for (const name of ['AGENTSMESH_SESSION_ID', 'CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'AGENTSMESH_LESSONS_CONTEXT']) delete process.env[name];
const { clearSeenForSessionStart, commitSeen, openSessionDedup } = await load('lessons/seen-cache');
const { seenStorePath } = await load('lessons/seen-store');
const { dayBucketId } = await load('lessons/session-window');

const { int, pick } = random(5);
const HOUR = 60 * 60_000;
const IDS = ['a', 'b', 'c', '7', '10'];
const some = (max: number) => Array.from({ length: int(max + 1) }, () => pick(IDS));
const minutes = [-90, -0.5, 0, 1, 20, 29, 31, 59, 61, 500];
type Step = Record<string, any>;
// Times are minutes before now. `last` is the time of the last recall.
const stamps = () => Object.fromEntries(some(4).map((id) => [id, pick(minutes)]));
const content = () => pick<Step | string>([{ seen: stamps(), last: pick(minutes) }, { seen: stamps(), last: pick(minutes) }, { seen: stamps() }, some(4), '{', '[1,"a",null]', '{"v":2}', '{"v":2,"seen":{"a":"x"}}', '']);
const makeStep = (): Step => {
  const session = pick(['s1', 's1', 's1', ' s1 ', 'S/2']);
  const ttl = pick([true, true, false]);
  return pick<() => Step>([
    () => ({ put: content(), session }),
    () => ({ open: true, session, ttl }), () => ({ show: some(3), session, ttl }), () => ({ show: some(3), session, ttl }), () => ({ show: [], session, ttl }),
    () => ({ start: pick(['resume', 'compact', 'clear', 'startup', 'other', undefined]), session: pick([session, undefined]) }),
    // A second recall that finished between the two halves of this one.
    () => ({ show: some(2), session, ttl, between: { show: some(2), session, ttl: pick([true, false]) } }),
  ])();
};
const at = (m: number) => Date.now() - m * 60_000;
/** Times as whole minutes before now. */
const relative = (text: string) => text.replace(/\b1[5-9]\d{11}(?:\.\d+)?\b/g, (t) => `<${Math.round((Date.now() - Number(t)) / 60_000)}>`);

/** A recall that ends in the same millisecond as another one counts as the earlier one. */
const nextMillisecond = (): void => {
  for (const start = Date.now(); Date.now() === start; );
};

const runs = Array.from({ length: cases }, (_, i) => {
  const root = `/project/${i}`;
  const file = (session: string) => seenStorePath(session.trim(), root);
  const shows = ({ show, session, ttl, between }: Step): void => {
    const dedup = openSessionDedup({ explicit: session, projectRoot: root, ...(ttl ? { ttlMs: HOUR } : {}) })!;
    if (between) {
      nextMillisecond();
      shows(between);
    }
    commitSeen(dedup, show);
  };
  const steps = Array.from({ length: 1 + int(7) }, makeStep);
  if (int(3)) steps.unshift({ put: content(), session: 's1' });
  const answers = steps.map((step) => {
    const path = file(step.session ?? 's1');
    if (step.put !== undefined) {
      const { put } = step;
      const text = typeof put === 'string' ? put : Array.isArray(put) ? JSON.stringify(put) : JSON.stringify({ v: 2, ...(put.last === undefined ? {} : { lastAt: at(put.last) }), seen: Object.fromEntries(Object.entries(put.seen).map(([id, m]) => [id, at(m as number)])) });
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
    }
    if (step.show) shows(step);
    if ('start' in step) clearSeenForSessionStart(step.start, step.session, root);
    const seen = openSessionDedup({ explicit: step.session ?? 's1', projectRoot: root, ...(step.ttl ? { ttlMs: HOUR } : {}) })!;
    return [[...seen.seen].sort(), existsSync(path) ? relative(readFileSync(path, 'utf8')) : null];
  });
  return { steps, answers };
});
// The agent's own recalls use the day, and a start of the host's session forgets them too.
const own = ['resume', 'clear', undefined].map((source) => {
  const path = seenStorePath(dayBucketId(), '/own');
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, '["a"]');
  clearSeenForSessionStart(source, 's1', '/own');
  return [source ?? null, existsSync(path)];
});
rmSync(process.env.TMPDIR!, { recursive: true });
save({ runs, own });
