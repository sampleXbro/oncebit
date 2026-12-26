// Writes sys.json: what the host makes of lock folders, links, leftovers, JSONL logs and session files.
// See host.mjs for the usage; SEED picks other random cases.
//
// Folders are described, not copied, so both programs build them with their own process ids and times:
// `<pid>` is the running process, `<dead>` one that ended, `<host>` this machine, `<start>` the start
// identity of `<pid>` and `<now-90000>` a time 90 s ago. A quote is written as `'`, which JSON need not escape.
import { spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import { mkdir } from 'node:fs/promises';
import { hostname, tmpdir } from 'node:os';
import { join, relative } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { acquireProcessLock, lockRetryDelayMs } = await load('utils/filesystem/process-lock');
const { evict } = await load('utils/filesystem/process-lock-ops');
const { describeHolder, inspectLock, isStale } = await load('utils/filesystem/process-lock-state');
const { linuxStartIdentity, selfIdentity } = await load('utils/filesystem/process-identity');
const { assertPathInsideRoot, resolvesInsideRootSync } = await load('utils/filesystem/path-containment');
const { LockAcquisitionError } = await load('core/errors');
const { LessonsLockLostError } = await load('lessons/lessons-lock');
const { assertLessonsDirInsideProject } = await load('lessons/lessons-dir-guard');
const { sweepLessonsLeftovers } = await load('lessons/leftovers');
const { appendJsonl, capJsonl, readJsonl } = await load('lessons/jsonl-log');
const { readSeenStore, seenStorePath, shortHash, writeSeenStore } = await load('lessons/seen-store');

const base = fs.realpathSync(fs.mkdtempSync(join(tmpdir(), 'oncebit-export-')));
const { int, pick } = random(Number(process.env.SEED ?? 7));
const some = <T,>(count: number, make: () => T): T[] => Array.from({ length: count }, make);

// ---------------------------------------------------------------------------------------- locks

interface Folder {
  /** Nothing there, or a file in its place. */
  kind?: 'none' | 'file';
  tokens?: string[];
  raw?: string | null;
  /** Milliseconds since the folder changed. */
  age?: number;
}

const live: Record<string, string> = {
  '<pid>': String(process.pid),
  '<dead>': String(spawnSync('true').pid),
  '<host>': hostname(),
  '<start>': (await selfIdentity())!,
};
const fill = (text: string, now: number): string =>
  text
    .replaceAll("'", '"')
    .replace(/<now([+-]\d+)>/g, (_, ms) => String(now + Number(ms)))
    .replace(/<(?:pid|dead|host|start)>/g, (name) => live[name]!);

const parent = join(base, 'locks');
const lock = join(parent, '.x.lock');
fs.mkdirSync(parent);

function build(folder: Folder, now = Date.now()): void {
  for (const name of fs.readdirSync(parent)) fs.rmSync(join(parent, name), { recursive: true });
  if (folder.kind === 'none') return;
  if (folder.kind === 'file') return fs.writeFileSync(lock, '');
  fs.mkdirSync(lock);
  for (const token of folder.tokens ?? []) fs.mkdirSync(join(lock, `owner-${token}`));
  if (typeof folder.raw === 'string') fs.writeFileSync(join(lock, 'holder.json'), fill(folder.raw, now));
  const changed = new Date(now - (folder.age ?? 0));
  fs.utimesSync(lock, changed, changed);
}

const UUID = /[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}/g;
/** A message without the values that differ from run to run. */
const clean = (text: string): string =>
  rename(text)
    .replaceAll(parent, '<parent>')
    .replace(UUID, '<id>')
    .replaceAll(`${hostname()}:pid`, '<host>:pid')
    .replaceAll(`pid ${process.pid} `, 'pid <pid> ')
    .replaceAll(`pid ${live['<dead>']} `, 'pid <dead> ')
    .replace(/running ([\w.+]+)ms/g, (_, ms) => `running ${Number(ms) < 4000 ? '<no>' : '<some>'}ms`);
/** Every path below the folder of the lock, which is written as `L`. */
const listing = (): string =>
  (fs.readdirSync(parent, { recursive: true }) as string[]).map((p) => p.replace(UUID, '<id>').replace('.x.lock', 'L')).sort().join(' ');
const failure = (e: unknown): string => clean((e as Error).message);
const UNREADABLE = describeHolder({ kind: 'gone' });
/** The text for a lock that stays busy; a case with exactly this text has the result `busy`. */
const busy = (holder: string): string => clean(new LockAcquisitionError(lock, holder, { label: 'test lock' }).message);

async function lockCase(folder: Folder, staleMs: number): Promise<object> {
  build(folder);
  let kind: string;
  let holder = '';
  let stale: boolean | undefined;
  try {
    const state = await inspectLock(lock);
    kind = state.kind;
    holder = clean(describeHolder(state));
    if ('meta' in state) stale = await isStale(state.meta, staleMs, new Map());
  } catch (e) {
    kind = failure(e);
  }
  build(folder);
  const taken = await acquireProcessLock(lock, { retries: 0, staleMs, label: 'test lock' }).catch(failure);
  const during = listing();
  if (typeof taken !== 'string') await taken();
  const after = listing();
  const result = typeof taken !== 'string' ? 'acquired' : taken === busy(holder) ? 'busy' : taken;
  return {
    folder, kind, stale, result, during,
    staleMs: staleMs === 60_000 ? undefined : staleMs,
    holder: holder === UNREADABLE ? undefined : holder,
    after: after === during ? undefined : after,
  };
}

/** `judged` is looked at, then replaced by `found` before the eviction starts. */
async function evictCase(judged: Folder, found: Folder): Promise<object> {
  const now = Date.now();
  build(judged, now);
  const state = await inspectLock(lock);
  build(found, now);
  const error = await evict(lock, state).then(() => null, failure);
  return { judged, found, error, after: listing() };
}

const json = (fields: Record<string, string | null>): string =>
  `{${Object.entries(fields).filter(([, v]) => v !== null).map(([k, v]) => `'${k}':${v}`).join(',')}}`;
const PAST = "'Thu Jan  1 00:00:00 1970'";
const mine = (more: Record<string, string | null> = {}): string =>
  json({ pid: '<pid>', started: '<now-0>', hostname: "'<host>'", token: "'a'", procStart: "'<start>'", ...more });
const values = {
  pid: ['<pid>', '<pid>', '<dead>', '1', '0', '-3', '1.5', '4000000000', '1e999', "'7'", null],
  started: ['<now-0>', '<now-5000>', '<now-90000>', '<now-90000000>', '<now+60000>', '<now+3600000>', '0', '1.5', '1e21', '-1e999', "'0'", null],
  hostname: ["'<host>'", "'<host>'", "'other.example'", "''", '7', null],
  token: ["'a'", "'a'", "'b'", "''", 'null', null],
  procStart: ["'<start>'", PAST, "''", 'false', null],
};
const raws = [null, '', '{not json', "'text'", 'null', '[1]', '{}', `\ufeff${mine()}`, ` ${mine()}\r\n`, `${mine()}x`, "{'token':'a'}", mine({ more: "{'x':[1]}" })];
const tokenSets = [[], ['a'], ['b'], ['a', 'b'], ['']];
const ages = [0, 5000, 3_600_000, -1000, -60_000, -3_600_000];
const staleTimes = [60_000, 1000, 6 * 60 * 60 * 1000];

const folders: Folder[] = [{ kind: 'none' }, { kind: 'file' }];
for (const age of ages) folders.push({ age }, { tokens: ['a'], age }, { raw: mine({ token: null }), age });
for (const raw of raws) folders.push({ raw }, { raw, age: 5000 }, { tokens: ['a'], raw }, { tokens: ['a'], raw, age: 5000 });
for (const [key, list] of Object.entries(values)) {
  for (const value of list) {
    folders.push({ tokens: ['a'], raw: mine({ started: '<now-5000>', [key]: value }) });
    folders.push({ raw: mine({ token: null, started: '<now-5000>', [key]: value }), age: 5000 });
  }
}
// Only a process of this machine can be found dead.
for (const hostname of ["'<host>'", "'other.example'", "''", null]) {
  folders.push({ tokens: ['a'], raw: mine({ pid: '<dead>', hostname }) }, { raw: mine({ pid: '<dead>', hostname, token: null }) });
}
const anyRaw = (): string | null => {
  if (int(6) === 0) return pick(raws);
  return json(Object.fromEntries(Object.entries(values).map(([key, list]) => [key, int(3) === 0 ? pick(list) : list[0]!])));
};
const anyFolder = (): Folder => (int(12) === 0 ? { kind: pick(['none', 'file']) } : { tokens: pick(tokenSets), raw: anyRaw(), age: pick(ages) });
const locks: object[] = [];
for (const folder of folders) locks.push(await lockCase(folder, 60_000));
for (const folder of some(cases, anyFolder)) locks.push(await lockCase(folder, pick(staleTimes)));

build({ kind: 'none' });
fs.chmodSync(parent, 0o555);
const denied = await acquireProcessLock(lock, { retryDelayMs: 1 }).then(() => null, failure);
fs.chmodSync(parent, 0o755);

const holding: Folder = { tokens: ['a'], raw: mine() };
const other: Folder = { tokens: ['b'], raw: mine({ token: "'b'" }) };
const old: Folder = { raw: mine({ token: null }) };
const crashed: Folder = { tokens: ['a'], age: 5000 };
const empty: Folder = { age: 5000 };
const known = [holding, other, old, crashed, empty, { ...old, raw: mine({ token: null, pid: '1' }) }, { tokens: ['a', 'b'], age: 5000 }, { kind: 'none' } as Folder];
const evictions: object[] = [];
for (const judged of known) for (const found of [...known, { kind: 'file' } as Folder, { tokens: ['a'], raw: mine({ token: "'b'" }) }]) evictions.push(await evictCase(judged, found));
const folderOnly = (): Folder => ({ ...anyFolder(), kind: undefined });
for (let i = 0; i < cases / 4; i++) evictions.push(await evictCase(folderOnly(), anyFolder()));

const delays = [[25, 250], [200, 200], [40, 10], [1, 20], [3, 1_000_000]].flatMap(([retryDelayMs, maxRetryDelayMs]) =>
  [1, 2, 3, 4, 5, 9, 60, 400, 1200].flatMap((n) =>
    [0, 0.25, 0.999].map((r) => [n, retryDelayMs, maxRetryDelayMs, r, lockRetryDelayMs(n, { retryDelayMs, maxRetryDelayMs, jitter: true }, () => r)]),
  ),
);
const tail = 'S 1 4242 4242 0 -1 4194560 120 0 0 0 7 3 0 0 20 0 1 0 987654 1234567 89';
const starts = [
  [`4242 (node) ${tail}`, 'boot-abc\n'], [`4242 (my (odd) proc name) ${tail}`, ' b \ufeff'], ['4242 (node) S 1 2 3', 'boot'], [`4242 (node) ${tail}`, '  \n'],
  [`4242 (node) ${tail.replace('987654', 'x')}`, 'b'], [`4242 (node) ${tail.replace('987654', '')}`, 'b'], [`4242 (node) ${tail.replace('987654', '1é')}`, 'b'], [`4242 (é) ${tail}\n`, 'b'],
  ['', 'b'], [')', 'b'], [`4242 (node)`, 'b'], [`4242 (node) ${tail.slice(0, tail.indexOf('987654') + 6)}\n`, 'b'],
].map(([stat, boot]) => [stat, boot, linuxStartIdentity(stat!, boot!)]);

// ---------------------------------------------------------------------------------------- links

const links = join(base, 'links');
const layout = {
  folders: ['root/in/deep', 'root2', 'outside/deep', 'root/closed/below', 'root/fixed'],
  files: ['root/file', 'outside/file'],
  // [link, where it leads]; a leading `/` means the test folder.
  links: [
    ['root/out', '../outside'], ['root/abs', '/outside'], ['root/inner', 'in'], ['root/dangling', '../missing'], ['root/dangling-in', 'in/missing'], ['root/loop', 'loop'],
    ['root/chain', 'out/deep'], ['outside/home', '../root/in'], ['root/back', 'out/home'], ['alias', 'root'], ['root/to-file', 'file'], ['root/self', '.'], ['root/up', '..'],
  ] as const,
  // Folders without some rights.
  modes: { 'root/closed': 0, 'root/fixed': 0o555 },
};
for (const name of layout.folders) fs.mkdirSync(join(links, name), { recursive: true });
for (const name of layout.files) fs.writeFileSync(join(links, name), '');
for (const [name, to] of layout.links) fs.symlinkSync(to.startsWith('/') ? join(links, to) : to, join(links, name));
for (const [name, mode] of Object.entries(layout.modes)) fs.chmodSync(join(links, name), mode);
const roots = ['root', 'alias', 'root/', 'root/.', 'missing', 'root/file', 'outside', 'root/dangling', '.', 'root/closed', 'root/self', 'root/up'];
const targets = [
  'root', 'root/in', 'root/in/new/leaf', 'root/out', 'root/out/new', 'root/abs/x', 'root/inner', 'root/inner/x/y', 'root/dangling', 'root/dangling/x', 'root/dangling-in', 'root/dangling-in/x',
  'root/loop', 'root/loop/x', 'root/file', 'root/file/child', 'root/to-file', 'root/to-file/x', 'root/chain/z', 'root/back/w', 'root/self/in', 'root/self/new', 'root/up/root/new', 'root/up/new', 'alias/in', 'alias/out/x',
  'root2', 'root2/x', 'root/../root2', 'root/in/../../outside', 'missing', 'missing/x', 'root/closed', 'root/closed/below', 'root/closed/new', 'outside/home', 'outside/home/new', '.', 'root/',
];
/** One letter per target: `i`nside, `o`utside, or `m`issing: only the check that allows a dangling link says inside. */
const contained: Record<string, string> = {};
for (const root of roots) {
  contained[root] = '';
  for (const target of targets) {
    const [r, t] = [`${links}/${root}`, `${links}/${target}`];
    const strict: boolean = resolvesInsideRootSync(r, t);
    const lenient: boolean = await assertPathInsideRoot(r, t).then(() => true, () => false);
    contained[root] += strict ? (lenient ? 'i' : 's') : lenient ? 'm' : 'o';
  }
}
// Pairs of a path and the error, for the two functions of Node.js: they name different folders.
const madeFolders = { mkdir: [] as unknown[], mkdirSync: [] as unknown[] };
const refusal = (e: unknown): string => (e as Error).message.replaceAll(links, '<base>');
const wanted = ['root/file/a/b', 'root/file', 'root/closed/x/y', 'root/fixed/a/b/c', 'root/fixed', 'root/loop/a', 'root/in', '.'];
for (const path of [...wanted, 'root/new/a/b', 'root/out/new']) {
  madeFolders.mkdir.push([path, await mkdir(join(links, path), { recursive: true }).then(() => null, refusal)]);
}
for (const path of [...wanted, 'root/newer/a/b', 'root/out/newer', 'root/dangling', 'root/dangling/x/y']) {
  try {
    fs.mkdirSync(join(links, path), { recursive: true });
    madeFolders.mkdirSync.push([path, null]);
  } catch (e) {
    madeFolders.mkdirSync.push([path, refusal(e)]);
  }
}
for (const name of Object.keys(layout.modes)) fs.chmodSync(join(links, name), 0o755);

// The lessons folder of a project, made from `[link, where it leads]` pairs.
const guards = [
  [], [['.agentsmesh', '/outside']], [['.agentsmesh/lessons', '/outside']], [['.agentsmesh/lessons', '/missing']], [['.agentsmesh', '/missing']], [['.agentsmesh/lessons', '/proj/shared']],
  [['.agentsmesh/lessons', '../shared']], [['.agentsmesh/lessons', '../../outside/deep']], [['.agentsmesh/lessons', '/proj/shared/file']], [['.agentsmesh/lessons', '/proj']], [['.agentsmesh/lessons', '/']],
].map((pairs, i) => {
  const dir = join(base, `guard${i}`);
  for (const name of ['proj/shared', 'outside/deep']) fs.mkdirSync(join(dir, name), { recursive: true });
  fs.writeFileSync(join(dir, 'proj/shared/file'), '');
  for (const [name, to] of pairs) {
    fs.mkdirSync(join(dir, 'proj', name!, '..'), { recursive: true });
    fs.symlinkSync(to!.startsWith('/') ? join(dir, to!) : to!, join(dir, 'proj', name!));
  }
  try {
    assertLessonsDirInsideProject(join(dir, 'proj'));
    return { links: pairs };
  } catch (e) {
    const { code, message } = e as { code: string; message: string };
    return { links: pairs, code, message: rename(message).replaceAll(dir, '<base>') };
  }
});

// ------------------------------------------------------------------------------------ leftovers

const leftoverNames = [
  'lessons.json', 'lessons.json.4242.tmp', 'lessons.json.tmp', 'x.12a.tmp', 'x.12.tmp.bak', 'x.12.TMP', '12.tmp', '.12.tmp', 'a b.7.tmp', 'x.1.2.tmp', 'x.١.tmp', '.lessons.lock',
  '.lessons.lock.0f3c.stale', '.lessons.lock.3b241101-e2bb-4255-8caf-4136c566a962.stale', 'x.stale', '.stale', 'a..stale', 'x.é.stale', 'x.a_b-c.stale', 'x.a b.stale', 'x.y.stale2', 'x.1.tmp\n', 'config.json',
];
const sweep = join(base, 'sweep');
const swept = join(sweep, '.agentsmesh/lessons');
fs.mkdirSync(swept, { recursive: true });
const at = (ms: number): Date => new Date(Date.now() - ms);
for (const name of leftoverNames) {
  fs.writeFileSync(join(swept, name), '');
  fs.utimesSync(join(swept, name), at(300_000), at(300_000));
}
sweepLessonsLeftovers(sweep);
const kept = fs.readdirSync(swept);
const leftovers = leftoverNames.map((name) => [name, kept.includes(name)]);

// ----------------------------------------------------------------------------------------- logs

// File contents are text with one character per byte.
const bytes = (text: string): Buffer => Buffer.from(text, 'latin1');
const utf8 = (text: string): string => Buffer.from(text, 'utf8').toString('latin1');
const log = join(base, 'logs', 'deep', 'log.jsonl');
const content = (): string | null => (fs.existsSync(log) ? fs.readFileSync(log, 'latin1') : null);
const isRecord = (v: unknown): v is { n: number } => typeof v === 'object' && v !== null && typeof (v as { n?: unknown }).n === 'number';

type Step = ['append', unknown, number, number] | ['cap', number, number | null] | ['read', number | null];
function logCase(start: string | null, steps: Step[]): object {
  fs.rmSync(join(base, 'logs'), { recursive: true, force: true });
  if (start !== null) {
    fs.mkdirSync(join(log, '..'), { recursive: true });
    fs.writeFileSync(log, bytes(start));
  }
  const results = steps.map((step) => {
    if (step[0] === 'append') appendJsonl(log, step[1], { maxRecords: step[2], trimTriggerBytes: step[3] });
    else if (step[0] === 'cap') capJsonl(log, step[1], step[2] ?? undefined);
    else return readJsonl(log, isRecord, step[1] === null ? {} : { maxBytes: step[1] }).map((v: unknown) => JSON.stringify(v));
    return content();
  });
  return { start, steps, results };
}
const lines = [
  '{"n":1}', '{"n":2,"s":"abc"}', '{"n":3}\r', ' {"n":4} ', '', '  ', '\t\r', '\u00a0', utf8('\u00a0\ufeff'), utf8('{"n":5,"s":"é😀"}'), '{"n":6,"s":"\xff\xc3"}', '\xf0\x9f\x98', '{"n":', 'null', '42', '[1]', '"n"', '{"n":"7"}', '{}',
  '{"n":8}{"n":9}', '{"n":1e999}', '{"b":1,"n":-0,"2":[],"1":{}}', `{"n":10,"pad":"${'p'.repeat(60)}"}`, '\x00', '{"n":11,"n":12}', '{"n":13}\x0b', utf8('{"n":14}\u2028{"n":15}'),
];
const records = [{ n: 1 }, { n: 2, s: 'é😀"\\\n\u2028' }, { n: 3.5, list: [1, null, { a: true }] }, {}, 'text', { n: 4, pad: 'x'.repeat(50) }];
const anyLog = (): string => some(int(9), () => pick(lines)).join('\n') + pick(['', '\n', '\n', '\n\n']);
const anyStep = (): Step => {
  const kind = int(4);
  if (kind < 2) return ['append', pick(records), int(7), pick([0, 1, 30, 61, 100, 200, 5000])];
  return kind === 2 ? ['cap', int(7), pick([null, 0, 1, 8, 9, 25, 60, 200])] : ['read', pick([null, 0, 1, 7, 8, 9, 20, 40, 100, 5000])];
};
const whole = lines.join('\n');
const logs = [
  logCase(null, [['read', null], ['cap', 3, null], ['append', { n: 1 }, 5, 5000], ['append', { n: 2 }, 5, 5000], ['read', 5000]]),
  logCase('', [['append', { n: 1 }, 5, 5000]]),
  logCase('{"a":1}', [['append', { b: 2 }, 5, 5000], ['read', null]]),
  logCase(null, some(8, () => ['append', { n: 5 }, 3, 60] as Step)),
  logCase(`{"n":1,"big":"${'x'.repeat(300)}"}\n`, [['append', { n: 1 }, 5000, 200]]),
  logCase(`{"big":"${'x'.repeat(300)}"}\n{"n":1}\n{"n":2}\n`, [['read', 100], ['read', 16], ['read', 17], ['read', 15], ['read', 8]]),
  logCase(whole, [['read', null], ['read', 120], ['cap', 1000, null], ['cap', 4, 120], ['read', null]]),
  logCase(`${whole}\n`, [['cap', 26, null], ['append', { n: 9 }, 10, 400]]),
  ...some(cases, () => logCase(int(10) === 0 ? null : anyLog(), some(1 + int(3), anyStep))),
];

// ------------------------------------------------------------------------------------- sessions

const texts = ['', 'a', 'abc', '/tmp/projA', '/Users/x/é', '😀', '\ud83d', 'x'.repeat(500), '\u0000\uffff'];
const hashes = [...texts.filter((t) => t !== '\ud83d'), ...some(cases, () => some(int(30), () => pick(['a', 'Z', '/', '.', ' ', 'é', '中', '😀', '~'])).join(''))].map((t) => [t, shortHash(t)]);
const ids = ['s1', 'auto-2026-12-23', 'a b/c\\d:e', 'é中😀x', '', '..', 'A_Z-09', 'y'.repeat(199) + '😀', 'z'.repeat(250), '\n'];
const places = [undefined, '/tmp/projA', '/tmp/../tmp/./projA/', '/', '/é/😀', '//a//b'];
const paths = ids.flatMap((id) => places.map((root) => [id, root ?? null, relative(tmpdir(), seenStorePath(id, root))]));

const session = join(base, 'sessions', 'deep', 's.json');
const seenTexts = [
  null, '', '[]', '["a","b","a"]', '["10","9","b","2"]', '["a",1,null,["b"],{"c":1},"d"]', '{}', 'null', '7', '"a"', '{"v":2,"seen":{}}', '{"v":2,"seen":{"a":1,"b":2}}', '{"v":2,"seen":{"b":2,"10":3,"a":1,"9":4}}',
  '{"v":2,"seen":{"a":1.5,"b":"2","c":null,"d":-3},"lastAt":9}', '{"seen":{"a":1},"lastAt":"9"}', '{"v":2,"seen":null}', '{"v":2,"seen":"ab"}', '{"v":2,"seen":["x",5,6]}', '{"v":2,"seen":{"a":1}', '{"seen":{"a":1,"a":2},"lastAt":0}',
  '\ufeff["a"]', ' ["a"]\n', '{"v":9,"seen":{"é":1790000000000},"lastAt":1790000000001}', '{"seen":{"__proto__":4,"constructor":5}}', '{"lastAt":5}',
];
fs.mkdirSync(join(session, '..'), { recursive: true });
const seen = seenTexts.map((text) => {
  fs.rmSync(session, { force: true });
  if (text !== null) fs.writeFileSync(session, text);
  const { ids, stamps, lastAt } = readSeenStore(session);
  return { text, ids: [...ids], stamps: stamps === null ? null : [...stamps], lastAt };
});
fs.rmSync(join(base, 'sessions'), { recursive: true });
const writes = [
  { ids: [] }, { ids: ['b', 'a', '10', '9'] }, { ids: ['é😀"\n'] }, { stamps: [] }, { stamps: [['b', 2], ['a', 1.5], ['10', 3], ['9', 4]] }, { stamps: [['x y', 1790000000000], ['é', 0]] },
].map((data) => {
  writeSeenStore(session, 'ids' in data ? data.ids : new Map(data.stamps as [string, number][]), 777);
  return { ...data, text: fs.readFileSync(session, 'utf8') };
});

const lost = new LessonsLockLostError().message;
save({
  delays, starts, locks, unreadable: UNREADABLE, busy: busy('<holder>'), denied, evictions, lost,
  layout: { ...layout, targets, contained, madeFolders }, guards, leftovers,
  logs, hashes, paths, seen, writes,
});
fs.rmSync(base, { recursive: true, force: true });
