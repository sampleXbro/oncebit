// The commands of Oncebit with their answers as data.
import { OncebitError } from './errors.mjs';
import { plain, run } from './program.mjs';

function parse(text) {
  try { return JSON.parse(text); } catch { return undefined; }
}

/** Run one command, such as `query`. Resolves with its data, rejects with an `OncebitError`. */
export async function lessons(args, options) {
  const { exitCode, stdout, stderr } = await run(['--json', ...args], options);
  const [answer, said] = [parse(stdout), plain(stderr, options.command)];
  if (exitCode === 0 && answer !== undefined) {
    if (said) options.onNotice?.(said);
    // The exact index answers without an envelope.
    return answer?.success === true ? answer.data : answer;
  }
  const { error, code, data } = answer ?? {};
  const message = error ?? (said || `no answer to \`${args.join(' ')}\`, exit code ${exitCode}`);
  throw new OncebitError(message, { code, data, exitCode, stderr });
}

/** Where the rules are, and whether they can be read. Unreadable rules are an answer too, with the next step as `message`. */
export async function status(options) {
  try {
    return await lessons(['status'], options);
  } catch (error) {
    if (error.data?.state === undefined) throw error;
    return { ...error.data, message: error.message };
  }
}
