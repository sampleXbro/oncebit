// Oncebit for Node.js. Each call starts the program of this package, unless `binary` names another one.
import { spawnSync } from 'node:child_process';
import * as adapter from './adapters/node/index.mjs';
import { mustFit } from './adapters/node/program.mjs';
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

/** What the `oncebit` on PATH says about its version. Anything but a version is no answer, also from the launcher of this package. */
function versionOnPath() {
  const { file, args } = adapter.commandLine(['--version'], { binary: 'oncebit' });
  // A hook waits for this, so a program that hangs must not hold it up for long.
  const limits = { timeout: 3000, killSignal: 'SIGKILL' };
  const { status, stdout } = spawnSync(file, args, { encoding: 'utf8', env: process.env, windowsHide: true, ...limits });
  return status === 0 ? /^\d+\.\d+\.\d+\S*$/.exec(stdout.trim())?.[0] : undefined;
}

/** The program on PATH, when it fits this package. `missing` says what to install. */
function fitting(missing) {
  let found;
  try {
    found = versionOnPath();
  } catch {
    // Windows: there is none on PATH.
  }
  if (found === undefined) throw missing;
  mustFit('oncebit', found, version);
  return 'oncebit';
}

let onPath;
/** Without the package of this system the program on PATH is the next best. */
function installed() {
  try {
    return programPath();
  } catch (missing) {
    onPath ??= fitting(missing);
    return onPath;
  }
}

const started = options => ({ ...options, binary: options?.binary ?? installed });
const placed = options => ({ ...started(options), root: options?.root ?? process.cwd() });

export const run = (args, options) => adapter.run(args, started(options));
export const lessons = (args, options) => adapter.lessons(args, started(options));
export const status = options => adapter.status(started(options));
export const checkProgram = options => adapter.checkProgram({ version, ...started(options) });
export const commandLine = (args, options) => adapter.commandLine(args, { ...options, binary: options?.binary ?? installed() });
export const recall = options => adapter.recall(placed(options));
export const augment = (base, graph, options) => adapter.augment(base, graph, placed(options));
