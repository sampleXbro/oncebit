// Compiled only, never run: the declared types must accept what the adapter tests pass and answer.
import { augment, lessons, project, recall, sync } from '../adapters/agentsmesh/index.mjs';
import type { Advice, Counts, Graph, Hit, LessonsFailure, Link, Options } from '../adapters/agentsmesh/index.mjs';

declare const graph: Graph;
const links: Link[] = [
  { id: 'a', file: 'src/a.ts' }, { id: 'a', file: 'src/a.ts', symbol: 'run' }, { id: 'a', check: 'tests.a' },
];
// @ts-expect-error A symbol needs its file.
const wrong: Link = { id: 'a', symbol: 'run' };
const options: Options = { binary: 'oncebit', root: '.', files: [{ file: 'src/a.ts' }], failedChecks: ['tests.a'], limit: 3 };

const counts: Counts = sync('.', () => graph);
const { text, stats }: { text: string; stats: Counts } = project(graph, links);
const partial: number = counts.partial + stats.partial;
const hits: Hit[] = await recall(options);
const answer: { lessons: Advice[]; warning?: string } = await augment(hits, graph, { ...options, seen: new Set(['a']) });
const data: unknown = await lessons(['topics'], { binary: 'oncebit', root: '.', timeout: 1000 });
const failure: LessonsFailure = Object.assign(new Error('no'), { code: 'X', data });
export { answer, failure, partial, text, wrong };
