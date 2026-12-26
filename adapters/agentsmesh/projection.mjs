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

/** All callers, including offline sync, pass through the same v2 checks. */
export function project(graph, links = []) {
  validateGraph(graph);
  if (!Array.isArray(links)) throw new Error('Expected an array of links');

  const extra = new Map();
  const warnings = [];
  for (const link of links) {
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
    // Lessons retire all the time. That must not cost the links of the others.
    const problem = unavailable(graph, id);
    if (problem) warnings.push('Ignored a link: ' + problem);
    else extra.set(id, new Set([...(extra.get(id) ?? []), ...found]));
  }

  const records = ['oncebit-v1'];
  const stats = { active: 0, indexed: 0, linked: extra.size, deferred: 0 };
  for (const id of Object.keys(graph.lessons).sort()) {
    const lesson = graph.lessons[id];
    if (lesson.status !== 'active') continue;
    stats.active++;
    if (id.length > 256) throw new Error('Lesson ID exceeds 256 bytes');
    if (lesson.scope === 'always') continue;
    const targets = extra.get(id) ?? new Set();
    for (const key of lesson.triggers) {
      if (!Object.hasOwn(graph.triggers, key)) throw new Error('Dangling trigger: ' + key);
      for (const target of literal(graph.triggers[key])) targets.add(target);
    }
    if (!targets.size) continue;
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
  }
  stats.deferred = stats.active - stats.indexed;
  if (warnings.length) stats.warnings = [...new Set(warnings)];
  return { text: records.join('\n') + '\n', stats };
}
