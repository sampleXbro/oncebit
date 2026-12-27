// Pure graph-to-record conversion. All targets use the same path and field rules as queries.
import { validateGraph } from './graph.mjs';
import { field, relative } from './fields.mjs';

function object(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/** Why a link cannot apply to a lesson. */
export function unavailable(graph, id) {
  if (!Object.hasOwn(graph.lessons, id)) return `there is no lesson "${id}".`;
  const { status, scope } = graph.lessons[id];
  if (status !== 'active') return `lesson "${id}" is ${status}.`;
  return scope ? `lesson "${id}" is shown with every task.` : '';
}

/** Text for one record, or undefined when the format cannot hold it. */
function line(text, size) {
  const clean = text?.replace(/\p{Cc}/gu, ' ');
  return clean?.trim() && Buffer.byteLength(clean) <= size ? clean : undefined;
}

/** A path without wildcards. Never approximate glob or command semantics. */
function literal({ kind, pattern }) {
  if (kind !== 'file_glob' || !/^[a-zA-Z0-9_. /-]+$/.test(pattern)) return [];
  try { return ['file\t' + relative(pattern)]; } catch { return []; }
}

/** The lesson of a link, and its records. */
function targetsOf(link, number) {
  try {
    if (!object(link) || Object.keys(link).some(k => !['id','file','symbol','check'].includes(k)))
      throw new Error('Invalid link fields');
    const id = field(link.id, 256);
    if (link.file === undefined && (link.symbol !== undefined || link.check === undefined))
      throw new Error('A link needs a file or check. Symbols need a file.');
    const found = [];
    if (link.file !== undefined) {
      const file = relative(link.file);
      found.push(link.symbol === undefined ? 'linked-file\t' + file :
        ['symbol', file, field(link.symbol, 512)].join('\t'));
    }
    if (link.check !== undefined) found.push('check\t' + field(link.check, 1024));
    return [id, found];
  } catch (error) {
    throw new Error(`Link ${number}: ${error.message}`);
  }
}

/** All callers, including offline sync, pass through the same v2 checks. */
export function project(graph, links = []) {
  validateGraph(graph);
  if (!Array.isArray(links)) throw new Error('Expected an array of links');

  const extra = new Map();
  const warnings = [];
  for (const [at, link] of links.entries()) {
    const [id, found] = targetsOf(link, at + 1);
    // Lessons retire all the time. That must not cost the links of the others.
    const problem = unavailable(graph, id);
    if (problem) warnings.push('Ignored a link: ' + problem);
    else extra.set(id, new Set([...(extra.get(id) ?? []), ...found]));
  }

  const records = ['oncebit-v1'];
  const stats = { active: 0, indexed: 0, partial: 0, linked: extra.size, deferred: 0 };
  for (const id of Object.keys(graph.lessons).sort()) {
    const lesson = graph.lessons[id];
    if (lesson.status !== 'active') continue;
    stats.active++;
    if (lesson.scope === 'always') continue;
    const targets = extra.get(id) ?? new Set();
    let partial = false;
    for (const key of lesson.triggers) {
      const known = Object.hasOwn(graph.triggers, key);
      if (!known) warnings.push(`Lesson "${id}" names a trigger that does not exist: ${key}.`);
      const exact = known ? literal(graph.triggers[key]) : [];
      if (!exact.length) partial = true;
      for (const target of exact) targets.add(target);
    }
    if (!targets.size) continue;
    if (id.length > 256) {
      warnings.push(`Left out lesson "${id}": its ID is longer than 256 bytes.`);
      continue;
    }
    const rule = line(lesson.rule, 8192);
    if (!rule) {
      warnings.push(`Left out lesson "${id}": its rule is blank or longer than 8192 bytes.`);
      continue;
    }
    records.push('lesson\t' + id + '\t' + rule);
    const note = line(lesson.evidence[0], 4096);
    if (note) records.push('evidence\t' + note);
    for (const target of [...targets].sort()) records.push(target);
    stats.indexed++;
    if (partial) stats.partial++;
  }
  stats.deferred = stats.active - stats.indexed;
  if (warnings.length) stats.warnings = [...new Set(warnings)];
  return { text: records.join('\n') + '\n', stats };
}
