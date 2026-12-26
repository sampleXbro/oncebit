// The sync path owns local cache I/O. It never writes to the source graph.
import { existsSync, readFileSync, lstatSync, mkdirSync, renameSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { validateGraph } from './graph.mjs';
import { relative } from './fields.mjs';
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

function directory(path) {
  if (!lstatSync(path, { throwIfNoEntry: false })) mkdirSync(path, { mode: 0o700 });
  if (!lstatSync(path).isDirectory()) throw new Error('Refusing linked or non-directory cache path');
}

/** Links to files that are gone, for example after a move. */
function moved(root, graph, links) {
  return links.filter(({ id, file }) => file !== undefined && !unavailable(graph, id) && !existsSync(join(root, relative(file))))
    .map(({ id, file }) => `Check a link of lesson "${id}": ${file} does not exist.`);
}

/** Publish a complete snapshot atomically. No writes under .agentsmesh. */
export function sync(root, validate) {
  const out = join(root, '.oncebit');
  directory(out);
  const bytes = regular(join(root, '.agentsmesh', 'lessons', 'lessons.json'));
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
  const header = ['agentsmesh-v2', stamp(bytes), stamp(links), body.length, stamp(body), stats.indexed];
  const data = header.join(' ') + '\n' + text;
  if (Buffer.byteLength(data) > max) throw new Error('Snapshot too large');
  const cache = join(out, 'cache');
  directory(cache);
  const tmp = join(cache, randomUUID() + '.tmp');
  try {
    writeFileSync(tmp, data, { mode: 0o600, flag: 'wx' });
    renameSync(tmp, join(cache, 'agentsmesh.idx'));
  } finally {
    rmSync(tmp, { force: true });
  }
  const warnings = [...new Set([...(stats.warnings ?? []), ...moved(root, graph, targets)])];
  return warnings.length ? { ...stats, warnings } : stats;
}
