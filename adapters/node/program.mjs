// Starts the Oncebit program. Arguments are a list, so no shell ever reads them.
import { execFile } from 'node:child_process';
import { statSync } from 'node:fs';
import { resolve, win32 } from 'node:path';
import { OncebitError } from './errors.mjs';

function isFile(path) {
  try { return statSync(path).isFile(); } catch { return false; }
}

function missing(binary, cause) {
  // Without a reason there is no such program. Everything else is worth a word.
  const reason = cause.code && cause.code !== 'ENOENT' ? ` (${cause.code})` : '';
  return new OncebitError(`cannot start ${binary}${reason}`, { code: 'PROGRAM_MISSING', cause });
}

/** Node.js says `spawn` or `spawn NAME`, and Bun `posix_spawn`. */
const isStart = error => /spawn/.test(error.syscall);

/** The program `name` in the folders of `path`, as Windows writes them. */
export function onPath(name, path = '', exists = isFile) {
  const names = [...(win32.extname(name) ? [name] : []), name + '.com', name + '.exe'];
  const folders = path.split(';').map(folder => folder.replaceAll('"', '')).filter(folder => win32.isAbsolute(folder));
  const found = folders.flatMap(folder => names.map(file => win32.join(folder, file))).find(exists);
  if (!found) throw missing(name, new Error('not found on PATH: ' + name));
  return found;
}

/** The program to start. Never a file of the target project, where Windows would look before PATH. */
function locate(binary) {
  if (/[\\/]/.test(binary)) return resolve(binary);
  return process.platform === 'win32' ? onPath(binary, process.env.PATH) : binary;
}

/** The program and its arguments, for a host that starts it itself: a server that stays, or a hook with its own streams. */
export function commandLine(args, { binary, root, folder, command, marker }) {
  const settings = { root: root === undefined ? root : resolve(root), folder, as: command, marker };
  const given = Object.entries(settings).filter(([, value]) => value !== undefined);
  // In front of the command, because everything behind `--` is a plain word.
  return { file: locate(binary), args: [...given.map(([name, value]) => `--${name}=${value}`), ...args] };
}

/** Some errors of the start come at once and not to `answer`, for example when the system refuses the program. */
function start(file, words, settings, answer) {
  try {
    return execFile(file, words, settings, answer);
  } catch (error) {
    if (!isStart(error)) throw error;
    answer(error, '', '');
    return undefined;
  }
}

/** One run with its output, what it says to people, and its exit code. It fails only when there is no exit code. */
export async function run(args, options) {
  const binary = typeof options.binary === 'function' ? await options.binary() : options.binary;
  const { file, args: words } = commandLine(args, { ...options, binary });
  const { input = '', timeout = 30_000 } = options;
  return new Promise((done, fail) => {
    const settings = { timeout, maxBuffer: 32 * 1024 * 1024, windowsHide: true };
    const child = start(file, words, settings, (error, stdout, stderr) => {
      if (!error || typeof error.code === 'number') return done({ exitCode: error?.code ?? 0, stdout, stderr });
      if (isStart(error)) return fail(missing(binary, error));
      const isLate = error.killed && error.code === null;
      const message = isLate ? `no answer from ${binary} in time` : plain(stderr, options.command) || error.message;
      return fail(new OncebitError(message, { code: isLate ? 'TIMEOUT' : 'FAILED', cause: error, stderr }));
    });
    // The program may end before it has read everything.
    child?.stdin?.on('error', () => {});
    child?.stdin?.end(input);
  });
}

/** What the program says to people, without its name in front. With the command of a host that is the first word of it. */
export function plain(text, command = 'oncebit') {
  const name = `${command.split(' ')[0]}: `;
  return text.trim().split('\n').map(line => line.startsWith(name) ? line.slice(name.length) : line).join('\n');
}

const line = version => version.split('.').slice(0, 2).join('.');

/** Another minor version may have other commands. */
export function mustFit(binary, found, version) {
  if (line(found) === line(version)) return;
  throw new OncebitError(`${binary} is version ${found}, and ${line(version)} is needed`, { code: 'WRONG_VERSION' });
}

/** The version of a program that did not come with this package. */
export async function checkProgram({ binary, version, timeout }) {
  const found = (await run(['--version'], { binary, timeout })).stdout.trim();
  mustFit(binary, found, version);
  return found;
}
