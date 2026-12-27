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
export interface Options {
  /** A trusted program. A relative path starts from the current folder, never from `root`. */
  binary: string;
  root: string;
  /** Paths from `root`, or absolute ones. */
  files?: readonly { file: string; symbol?: string }[];
  failedChecks?: readonly string[];
  limit?: number;
}
/**
 * Run one command of Oncebit, such as `lessons(['query', '--file', path], options)`, and get the
 * data of its `--json` answer. A refused command rejects with a `LessonsFailure`.
 */
export function lessons(
  args: readonly string[],
  options: { binary: string; root: string; timeout?: number },
): Promise<unknown>;
export interface LessonsFailure extends Error { code?: string; data?: unknown }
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
export function sync(root: string, validate?: (input: unknown) => Graph): Counts;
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
