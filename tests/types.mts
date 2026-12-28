// Compiled only, never run: the declared types must accept what the adapter tests pass and answer.
import {
  OncebitError, augment, checkProgram, commandLine, lessons, project, recall, run, status, sync,
} from '../adapters/node/index.mjs';
import type { Advice, Counts, Done, Graph, Hit, Link, Options, QueryAnswer, StatusAnswer } from '../adapters/node/index.mjs';

declare const graph: Graph;
const links: Link[] = [
  { id: 'a', file: 'src/a.ts' }, { id: 'a', file: 'src/a.ts', symbol: 'run' }, { id: 'a', check: 'tests.a' },
];
// @ts-expect-error A symbol needs its file.
const wrong: Link = { id: 'a', symbol: 'run' };
const options: Options = { binary: 'oncebit', root: '.', files: [{ file: 'src/a.ts' }], failedChecks: ['tests.a'], limit: 3 };

const counts: Counts = sync('.', () => graph, { folder: '.host/rules' });
const { text, stats }: { text: string; stats: Counts } = project(graph, links);
const partial: number = counts.partial + stats.partial;
const hits: Hit[] = await recall(options);
const answer: { lessons: Advice[]; warning?: string } = await augment(hits, graph, { ...options, command: 'host rules', seen: new Set(['a']) });

const host = { binary: 'oncebit', root: '.', folder: '.host/rules', command: 'host rules', marker: 'host.yaml' };
const found: QueryAnswer = await lessons(['query', '--file', 'src/a.ts'], { ...host, timeout: 1000, onNotice: (said: string) => said });
const words: readonly string[] = ['query'];
// @ts-expect-error The name of the command is not known here, so its answer is not either.
const guess: QueryAnswer = await lessons(words, host);
const done: Done = await run(['hook'], { binary: async () => 'oncebit', input: '{}' });
const place: StatusAnswer = await status(host);
const line: { file: string; args: string[] } = commandLine(['mcp'], host);
const version: string = await checkProgram({ binary: 'oncebit', version: '0.5.0' });
const failure = new OncebitError('no', { code: 'TIMEOUT' });
const isLate: boolean = failure instanceof Error && failure.code === 'TIMEOUT';
export { answer, done, found, guess, isLate, line, partial, place, text, version, wrong };
