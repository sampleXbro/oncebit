// The public functions. The host program owns the session and the final delivery.
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { OncebitError } from './errors.mjs';
import { field, inside, placeOf } from './fields.mjs';
import { plain, run } from './program.mjs';

export { OncebitError } from './errors.mjs';
export { lessons, status } from './lessons.mjs';
export { checkProgram, commandLine, run } from './program.mjs';
export { project } from './projection.mjs';
export { sync } from './cache.mjs';

async function invoke({ binary, root, folder, command, marker, files = [], failedChecks = [] }, args) {
  for (const { file, symbol } of files) {
    args.push('--file', inside(root, file));
    if (symbol !== undefined) args.push('--symbol', field(symbol, 512));
  }
  for (const check of failedChecks) args.push('--check', field(check, 1024));
  const { exitCode, stdout, stderr } = await run(args, { binary, root, folder, command, marker, timeout: 3000 });
  const said = plain(stderr, command);
  if (exitCode !== 0) throw new OncebitError(said || `exit code ${exitCode}`, { exitCode, stderr });
  return { answer: JSON.parse(stdout), said };
}

/** The files a link can name. One outside the project says nothing about the others. */
function linkable({ root, files = [] }) {
  return files.filter(({ file }) => {
    try { return inside(root, file); } catch { return false; }
  });
}

/** Native recall includes ordinary file matches and retains the public CLI limit. */
export async function recall(options) {
  return (await invoke(options, ['index', 'query', '--project', '--limit', String(options.limit ?? 3)])).answer;
}

/**
 * Optional enrichment for a host with its own recall. Base rows are compact
 * {id, rule} values, before rendering. Keep session and delivery in the host.
 * The host supplies a current, validated graph, never trust cached advice as policy.
 */
export async function augment(base, graph, options) {
  const { limit } = options;
  if (limit !== undefined && (!Number.isInteger(limit) || limit < 1 || limit > 100)) throw new RangeError('Invalid limit');
  // Without a limit every ordinary row stays, and up to three reviewed ones come before them.
  const rows = limit ?? Infinity;
  const promoted = limit ?? 3;
  const ordinary = new Map();
  for (const row of base) {
    if (options.seen?.has(row.id) || ordinary.has(row.id)) continue;
    if (Object.hasOwn(graph.lessons, row.id) && graph.lessons[row.id].status !== 'active') continue;
    ordinary.set(row.id, row);
    if (ordinary.size === rows) break;
  }
  const fallback = [...ordinary.values()];
  const files = linkable(options);
  const asked = options.failedChecks?.length || files.length;
  // Only links promote rows. A project without them costs no program start.
  if (!asked || !existsSync(join(options.root, placeOf(options.folder), 'links.json'))) return { lessons: fallback };
  try {
    // Request only ranked IDs. No fixed overfetch can account for an arbitrary seen set.
    const { answer: ids, said } = await invoke({ ...options, files }, ['index', 'candidates', '--project']);
    if (!Array.isArray(ids) || !ids.every(id => typeof id === 'string'))
      throw new Error('Invalid candidate response');
    const selected = new Map();
    for (const id of ids) {
      if (options.seen?.has(id) || !Object.hasOwn(graph.lessons, id)) continue;
      const current = graph.lessons[id];
      if (current.status !== 'active' || current.scope) continue;
      selected.set(id, { id, rule: current.rule });
      if (selected.size === promoted) break;
    }
    for (const item of fallback) {
      if (selected.size === rows) break;
      if (!selected.has(item.id)) selected.set(item.id, item);
    }
    return { lessons: [...selected.values()], ...(said && { warning: 'Oncebit: ' + said }) };
  } catch (error) {
    return { lessons: fallback, warning: 'Oncebit lookup failed: ' + error.message };
  }
}
