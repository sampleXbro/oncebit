// The sync path owns local cache I/O. It never writes to the source graph.
import { existsSync, readFileSync, lstatSync, mkdirSync, renameSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { validateGraph } from './graph.mjs';
import { placeOf, relative } from './fields.mjs';
import { project, unavailable } from './projection.mjs';

const max = 32 * 1024 * 1024;

function regular(path, optional = false) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat && optional) return null;
  if (!stat?.isFile() || stat.size > max) throw new Error('Missing, oversized or non-regular file: ' + path);
  return readFileSync(path);
}

// Non-security change detector. This must match the Rust reader byte for byte.
function stamp(bytes) {
  if (bytes === null) return '-';
  let n = 0xcbf29ce484222325n;
  for (const byte of bytes) n = BigInt.asUintN(64, (n ^ BigInt(byte)) * 0x100000001b3n);
  return n.toString(16).padStart(16, '0');
}

/** Makes the folder below `root` when it is missing, and follows no link on the way. */
function directory(root, below) {
  return below.split('/').reduce((parent, name) => {
    const path = join(parent, name);
    if (!lstatSync(path, { throwIfNoEntry: false })) mkdirSync(path, { mode: 0o700 });
    if (!lstatSync(path).isDirectory()) throw new Error('Refusing linked or non-directory cache path');
    return path;
  }, root);
}

/** Links to files that are gone, for example after a move. */
function moved(root, graph, links) {
  return links.filter(({ id, file }) => file !== undefined && !unavailable(graph, id) && !existsSync(join(root, relative(file))))
    .map(({ id, file }) => `Check a link of lesson "${id}": ${file} does not exist.`);
}

/** Rename a file. Windows refuses that for a moment while a virus scanner or an editor has one of the two open. */
export function move(from, to, { rename = renameSync, windows = process.platform === 'win32' } = {}) {
  for (let wait = 25; ; wait *= 2) {
    try {
      return rename(from, to);
    } catch (error) {
      if (!windows || wait > 200 || !['EPERM', 'EACCES', 'EBUSY'].includes(error.code)) throw error;
    }
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, wait);
  }
}

/** Publish a complete snapshot atomically. The lessons are only read. */
export function sync(root, validate, { folder } = {}) {
  const out = directory(root, placeOf(folder));
  const bytes = regular(join(out, 'lessons.json'));
  const links = regular(join(out, 'links.json'), true);
  const parse = buf => JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(buf));
  const raw = parse(bytes);
  // A host parser cannot silently fill in missing fields in an invalid source.
  if (validate) validateGraph(raw);
  const graph = validate ? validate(raw) : raw;
  const targets = links ? parse(links) : [];
  const { text, stats } = project(graph, targets);
  const body = Buffer.from(text);
  if (body.length > max) throw new Error('Snapshot too large');
  const header = ['oncebit-project-v1', stamp(bytes), stamp(links), body.length, stamp(body), stats.indexed];
  const data = header.join(' ') + '\n' + text;
  if (Buffer.byteLength(data) > max) throw new Error('Snapshot too large');
  const cache = directory(out, 'cache');
  const tmp = join(cache, randomUUID() + '.tmp');
  try {
    writeFileSync(tmp, data, { mode: 0o600, flag: 'wx' });
    move(tmp, join(cache, 'project.idx'));
  } finally {
    rmSync(tmp, { force: true });
  }
  const warnings = [...new Set([...(stats.warnings ?? []), ...moved(root, graph, targets)])];
  return warnings.length ? { ...stats, warnings } : stats;
}
