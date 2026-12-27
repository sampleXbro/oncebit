// Oncebit for Node.js. Each call starts the program of this package, unless `binary` names another one.
import * as adapter from './adapters/node/index.mjs';
import about from './lib/about.cjs';
import program from './lib/program.cjs';

export { OncebitError, project, sync } from './adapters/node/index.mjs';
/** `tools` is what the MCP server answers to `tools/list`. */
export const { version, tools } = about;

export function programPath() {
  try {
    return program.programPath();
  } catch (cause) {
    throw new adapter.OncebitError(cause.message, { code: 'PROGRAM_MISSING', cause });
  }
}

let onPath;
/** Without the package of this system the program on PATH is the next best, when it fits this package. */
async function installed() {
  try {
    return programPath();
  } catch (missing) {
    onPath ??= checkProgram({ binary: 'oncebit' });
    try {
      await onPath;
    } catch (error) {
      onPath = undefined;
      // This one says what to install.
      throw error.code === 'PROGRAM_MISSING' ? missing : error;
    }
    return 'oncebit';
  }
}

const started = options => ({ ...options, binary: options?.binary ?? installed });
const placed = options => ({ ...started(options), root: options?.root ?? process.cwd() });

export const run = (args, options) => adapter.run(args, started(options));
export const lessons = (args, options) => adapter.lessons(args, started(options));
export const status = options => adapter.status(started(options));
export const checkProgram = options => adapter.checkProgram({ version, ...started(options) });
export const commandLine = (args, options) => adapter.commandLine(args, { ...options, binary: options?.binary ?? programPath() });
export const recall = options => adapter.recall(placed(options));
export const augment = (base, graph, options) => adapter.augment(base, graph, placed(options));
