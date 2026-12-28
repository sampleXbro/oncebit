import type { Answers, StatusAnswer } from './answers.d.mts';

export type * from './answers.d.mts';

/** Schema accepted by the v2 projection. A version 1 graph must be migrated first. */
export interface Graph {
  readonly version: number;
  readonly topics: Readonly<Record<string, { readonly summary: string }>>;
  readonly lessons: Readonly<Record<string, {
    readonly status: string;
    readonly scope?: string;
    readonly rule: string;
    readonly rationale?: string;
    readonly supersededBy?: string;
    readonly createdAt: string;
    readonly topics: readonly string[];
    readonly evidence: readonly string[];
    readonly triggers: readonly string[];
  }>>;
  readonly triggers: Readonly<Record<string, { readonly kind: string; readonly pattern: string }>>;
}
export type Link = { id: string } & (
  { file: string; symbol?: string; check?: string } |
  { check: string; file?: never; symbol?: never }
);
/** What a host program sets for a run. */
export interface Host {
  /** The project. Without it `hook` finds the project from its input, and other commands from the current folder. */
  root?: string;
  /** The folder of the rules, relative to the project. Default: `.oncebit`. */
  folder?: string;
  /** The command that texts show in place of `oncebit`, such as `tool rules`. */
  command?: string;
  /** The name of the file that marks a project of the host, such as `tool.yaml`. The first rule goes beside it. */
  marker?: string;
}
export interface Program {
  /** A trusted program, or a function that finds it. A relative path starts from the current folder, never from `root`. */
  binary: string | (() => string | Promise<string>);
}
export interface Run extends Host {
  /** The text for standard input. */
  input?: string;
  /** Milliseconds. Default: 30,000. */
  timeout?: number;
}
export interface Done { exitCode: number; stdout: string; stderr: string }

/** Run any command. Resolves also when the exit code is not 0, and rejects with an `OncebitError` when there is none. */
export function run(args: readonly string[], options: Program & Run): Promise<Done>;
/** The program and its arguments, for a host that starts it itself: `mcp` stays, and a hook can take over your streams. */
export function commandLine(args: readonly string[], options: { binary: string } & Host): { file: string; args: string[] };
/** The version of the program. Rejects with `WRONG_VERSION` when it is not of the same minor version as `version`. */
export function checkProgram(options: Program & { version: string; timeout?: number }): Promise<string>;

/**
 * `code` stays the same between versions. A refused command has its own one, such as `UNKNOWN_LESSON`, or `FAILED`.
 * The message is for people and may change.
 */
export class OncebitError extends Error {
  constructor(message: string, more?: { code?: string; cause?: unknown; exitCode?: number; stderr?: string; data?: unknown });
  code: 'PROGRAM_MISSING' | 'TIMEOUT' | 'WRONG_VERSION' | 'FAILED' | (string & {});
  exitCode?: number;
  stderr?: string;
  data?: unknown;
}

export interface Ask extends Run {
  /** Gets what the program tells people beside a good answer. */
  onNotice?: (text: string) => void;
}

export interface Options extends Program, Host {
  root: string;
  /** Paths from `root`, or absolute ones. */
  files?: readonly { file: string; symbol?: string }[];
  failedChecks?: readonly string[];
  limit?: number;
}
/**
 * Run one command of Oncebit, such as `lessons(['query', '--file', path], options)`, and get the
 * data of its `--json` answer. A refused command rejects with an `OncebitError`.
 */
export function lessons<C extends keyof Answers>(args: readonly [C, ...string[]], options: Program & Ask): Promise<Answers[C]>;
export function lessons(args: readonly string[], options: Program & Ask): Promise<unknown>;
/** Where the rules are, and whether they can be read. It resolves for unreadable rules too. */
export function status(options: Program & Ask): Promise<StatusAnswer>;
export type LessonsFailure = OncebitError;
export interface Advice { id: string; rule: string }
export interface Hit extends Advice {
  reason: 'file' | 'symbol' | 'check';
  evidence: string | null;
  checks: string[];
}
export interface Counts {
  active: number;
  indexed: number;
  /** Indexed lessons that also have a glob, command or keyword, which only `oncebit query` can match. */
  partial: number;
  linked: number;
  deferred: number;
  /** Links and lessons that were left out, and links to files that are gone. */
  warnings?: string[];
}
export function project(graph: Graph, links?: readonly Link[]): { text: string; stats: Counts };
export function sync(root: string, validate?: (input: unknown) => Graph, options?: { folder?: string }): Counts;
export function recall(options: Options): Promise<Hit[]>;
/**
 * Promote reviewed links, exclude seen IDs, then apply the limit. Without a limit, up to three
 * promoted rows come before all ordinary ones. The caller owns delivery. `warning` names a failed lookup,
 * a broken link or a damaged snapshot. It comes with each call, so show it once.
 */
export function augment(
  base: readonly Advice[],
  graph: Graph,
  options: Options & { seen?: ReadonlySet<string> },
): Promise<{ lessons: Advice[]; warning?: string }>;
