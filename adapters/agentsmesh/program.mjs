// Starts the Oncebit program. Arguments are a list, so no shell ever reads them.
import { execFile } from 'node:child_process';
import { resolve } from 'node:path';
import { promisify } from 'node:util';

const exec = promisify(execFile);

/** Output of one run in `root`. A relative program path must not start a file of that project. */
export async function run(binary, args, root, timeout) {
  const program = /[\\/]/.test(binary) ? resolve(binary) : binary;
  const { stdout } = await exec(program, args, { cwd: root, timeout, maxBuffer: 32 * 1024 * 1024 });
  return stdout;
}

/** Why a run failed, in one line for people. */
export function reason(error, binary) {
  if (error.code === 'ENOENT' || error.code === 'EACCES') return 'cannot start ' + binary;
  if (error.killed) return 'no answer from ' + binary + ' in time';
  return error.stderr?.trim().replace(/^oncebit: /, '') || error.message;
}
