// Run from the AgentsMesh checkout with AgentsMesh 0.44 installed locally.
// The first argument is an absolute path to the trusted Oncebit executable.
// The optional second argument is a path to the installed dist/lessons.js.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { sync, augment } from '../adapters/agentsmesh/index.mjs';

const root = process.cwd();
const [binary, entry] = process.argv.slice(2);
if (!binary) throw new Error('Provide the path to the Oncebit executable');
const requireFromRoot = createRequire(resolve(root, 'package.json'));
const api = entry ? resolve(entry) : requireFromRoot.resolve('agentsmesh/lessons');
const { parseGraph, queryLessons, rankLessons } = await import(pathToFileURL(api).href);

// Sync on source changes. The example runs both stages so it can be tried in one command.
const counts = sync(root, parseGraph);
const graph = parseGraph(JSON.parse(readFileSync('.agentsmesh/lessons/lessons.json', 'utf8')));
const file = 'src/core/reference/link-token-context.ts';
const symbol = 'shouldRewritePathToken';
const query = { file };
const base = rankLessons(graph, query, queryLessons(graph, query), { limit: 5 })
  .map(({ id, lesson }) => ({ id, rule: lesson.rule }));
const result = await augment(base, graph, {
  binary: resolve(binary), root, files: [{ file, symbol }], limit: 5,
});
console.log(JSON.stringify({ counts, before: base.map(r => r.id),
  after: result.lessons.map(r => r.id), warning: result.warning }, null, 2));
