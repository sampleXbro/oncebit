// The lessons commands for Node.js callers.
import { reason, run } from './program.mjs';

function answer(text) {
  try { return JSON.parse(text); } catch { return undefined; }
}

/** Run one `oncebit lessons` command. Resolves with its data, rejects with its message, code and data. */
export async function lessons(args, { binary, root, timeout = 30_000 }) {
  try {
    return JSON.parse(await run(binary, ['lessons', ...args, '--json'], root, timeout)).data;
  } catch (cause) {
    const refused = answer(cause.stdout);
    if (!refused) throw new Error('Oncebit failed: ' + reason(cause, binary), { cause });
    throw Object.assign(new Error(refused.error), { code: refused.code, data: refused.data });
  }
}
