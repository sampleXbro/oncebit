// The plain read commands on normal, retired, odd and missing data.
import { CONFIG, GRAPH, both, graph, lessons } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    'b-two': ['Second “quoted” rule.\nWith a second line.', 'zeta', { files: ['src/a.ts'], commands: ['\\bnpm test\\b'] }, { evidence: ['e2', 'e1'], rationale: 'Why two.' }],
    'a-one': ['First rule.', 'alpha', { keywords: ['first'] }, { createdAt: '2026-01-01T10:00:00Z', triggers: ['t-k-2', 'gone'] }],
    10: ['Number id.', 'alpha', {}, { createdAt: '2025-12-31', evidence: ['x'] }], 9: ['Lower number id.', 'alpha', {}, { scope: 'always' }],
    old: ['Old rule.', 'alpha', { keywords: ['old'] }, { status: 'deprecated' }],
    replaced: ['Replaced rule.', 'zeta', { keywords: ['old'] }, { status: 'superseded', supersededBy: 'b-two', topics: ['zeta', 'alpha'] }],
    bare: ['No links.', 'mid', {}, { topics: [] }],
  }),
};

export default [
  {
    name: 'topics, show and journal',
    files: { ...seed, [GRAPH]: { ...seed[GRAPH], lessons: { ...seed[GRAPH].lessons, bare: undefined } } },
    steps: [
      ...both('topics'), ...both('journal'), ...['zeta', 'alpha', 'mid', 'b-two', 'a-one', '10', '9', 'old', 'replaced', 'nope', ''].flatMap((id) => both('show', id)), lessons('show'),
      { files: { [CONFIG]: {} } }, ...both('topics'), ...both('journal'),
    ],
  },
  { name: 'nothing there', steps: [...both('topics'), ...both('journal'), ...both('show', 'x'), { files: { [GRAPH]: { version: 2, lessons: {}, topics: {}, triggers: {} } } }, ...both('topics'), ...both('journal')] },
];
