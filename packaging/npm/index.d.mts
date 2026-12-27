import type { Advice, Answers, Ask, Done, Graph, Hit, Host, Options, Program, Run, StatusAnswer } from './adapters/node/index.mjs';

export { OncebitError, project, sync } from './adapters/node/index.mjs';
export type * from './adapters/node/index.mjs';

/** Another program. Default: the one that was installed with this package. */
type Own = Partial<Program>;
type Search = Omit<Options, 'binary' | 'root'> & Own & { root?: string };

/** The version of this package and of its program. */
export const version: string;
/** The tools of the MCP server, for a host with a server of its own. */
export const tools: readonly Tool[];
export interface Tool {
  name: string;
  description: string;
  inputSchema: { type: 'object'; properties: Record<string, unknown>; required?: string[]; [more: string]: unknown };
  annotations: { title: string; readOnlyHint?: boolean; destructiveHint?: boolean; idempotentHint?: boolean; openWorldHint?: boolean };
}

/** The absolute path of the installed program. Throws `PROGRAM_MISSING` when the package of this system is not there. */
export function programPath(): string;
/** Run any command. Resolves also when the exit code is not 0, and rejects with an `OncebitError` when there is none. */
export function run(args: readonly string[], options?: Own & Run): Promise<Done>;
/**
 * Run one command, such as `lessons(['query', '--file', path])`, and get the data of its `--json` answer.
 * A refused command rejects with an `OncebitError`.
 */
export function lessons<C extends keyof Answers>(args: readonly [C, ...string[]], options?: Own & Ask): Promise<Answers[C]>;
export function lessons(args: readonly string[], options?: Own & Ask): Promise<unknown>;
/** Where the rules are, and whether they can be read. It resolves for unreadable rules too. */
export function status(options?: Own & Ask): Promise<StatusAnswer>;
/** The program and its arguments, for a host that starts it itself: `mcp` stays, and a hook can take over your streams. */
export function commandLine(args: readonly string[], options?: { binary?: string } & Host): { file: string; args: string[] };
/** The version of the program. Rejects with `WRONG_VERSION` when it does not fit this package. */
export function checkProgram(options?: Own & { version?: string; timeout?: number }): Promise<string>;
/** The rules of the exact index for files, functions and failed checks. */
export function recall(options: Search): Promise<Hit[]>;
/** Put rules with a reviewed link in front of your own rows. */
export function augment(
  base: readonly Advice[],
  graph: Graph,
  options: Search & { seen?: ReadonlySet<string> },
): Promise<{ lessons: Advice[]; warning?: string }>;
