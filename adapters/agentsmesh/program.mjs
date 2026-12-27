// Starts the Oncebit program. Arguments are a list, so no shell ever reads them.
import { execFile } from 'node:child_process';
import { statSync } from 'node:fs';
import { resolve, win32 } from 'node:path';
import { promisify } from 'node:util';

const exec = promisify(execFile);

function isFile(path) {
  try { return statSync(path).isFile(); } catch { return false; }
}

/** The program `name` in the folders of `path`, as Windows writes them. */
export function onPath(name, path = '', exists = isFile) {
  const names = [...(win32.extname(name) ? [name] : []), name + '.com', name + '.exe'];
  const folders = path.split(';').map(folder => folder.replaceAll('"', '')).filter(folder => win32.isAbsolute(folder));
  const found = folders.flatMap(folder => names.map(file => win32.join(folder, file))).find(exists);
  if (!found) throw Object.assign(new Error('not found on PATH: ' + name), { code: 'ENOENT' });
  return found;
}

/** The program to start. Never a file of the target project, where Windows would look before PATH. */
function locate(binary) {
  if (/[\\/]/.test(binary)) return resolve(binary);
  return process.platform === 'win32' ? onPath(binary, process.env.PATH) : binary;
}

/** Output of one run in `root`, and what the program says to people. */
export async function run(binary, args, root, timeout) {
  const program = locate(binary);
  const { stdout, stderr } = await exec(program, args, { cwd: root, timeout, maxBuffer: 32 * 1024 * 1024 });
  return { stdout, said: plain(stderr) };
}

const plain = text => text?.trim().replace(/^oncebit: /gm, '');

/** Why a run failed, in one line for people. */
export function reason(error, binary) {
  if (error.code === 'ENOENT' || error.code === 'EACCES') return 'cannot start ' + binary;
  if (error.killed) return 'no answer from ' + binary + ' in time';
  return plain(error.stderr) || error.message;
}
