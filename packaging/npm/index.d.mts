import type { Advice, Graph, Hit, Options } from './adapters/agentsmesh/index.mjs';

export { project, sync } from './adapters/agentsmesh/index.mjs';
export type { Advice, Counts, Graph, Hit, LessonsFailure, Link } from './adapters/agentsmesh/index.mjs';

export interface Place {
  /** The folder of the project. Default: the current folder. */
  root?: string;
  /** Another program. Default: the one that was installed with this package. */
  binary?: string;
}
type Search = Omit<Options, keyof Place> & Place;

/** The absolute path of the installed program. Throws when the package of this system is missing. */
export function programPath(): string;
/**
 * Run one command, such as `lessons(['query', '--file', path])`, and get the data of its `--json` answer.
 * A refused command rejects with a `LessonsFailure`.
 */
export function lessons(args: readonly string[], options?: Place & { timeout?: number }): Promise<unknown>;
/** The rules of the exact index for files, functions and failed checks. */
export function recall(options: Search): Promise<Hit[]>;
/** Put rules with a reviewed link in front of your own rows. */
export function augment(
  base: readonly Advice[],
  graph: Graph,
  options: Search & { seen?: ReadonlySet<string> },
): Promise<{ lessons: Advice[]; warning?: string }>;
