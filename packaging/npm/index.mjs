// Oncebit for Node.js. Each call starts the program of this package, unless `binary` names another one.
import * as adapter from './adapters/agentsmesh/index.mjs';
import program from './lib/program.cjs';

export { project, sync } from './adapters/agentsmesh/index.mjs';
export const { programPath } = program;

/** Without the package of this system the one on PATH is the next best. */
function installed() {
  try { return programPath(); } catch { return 'oncebit'; }
}

const complete = options => ({ root: process.cwd(), ...options, binary: options?.binary ?? installed() });

export const lessons = (args, options) => adapter.lessons(args, complete(options));
export const recall = options => adapter.recall(complete(options));
export const augment = (base, graph, options) => adapter.augment(base, graph, complete(options));
