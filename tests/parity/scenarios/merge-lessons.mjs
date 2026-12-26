// `lessons merge` folds one lesson into another: what the keeper takes over, and what happens to older merges.
import { each, holds, version } from '../merges.mjs';
import { GRAPH } from '../steps.mjs';

const graph = version({
  'always-loser': ['x f-a', { scope: 'always', rationale: 'From the loser.', evidence: ['e1', 'e2'] }], 'plain-keeper': ['y f-b', { evidence: ['e2'] }],
  'plain-loser': ['x k-one', { rationale: 'Dropped.' }], 'always-keeper': ['x f-a', { scope: 'always', rationale: 'Kept.' }],
  a: 'x f-a k-a', b: 'x f-b k-b', c: 'y f-c', d: 'z f-d', other: ['x f-a', { status: 'superseded', supersededBy: 'plain-keeper' }],
}, { version: 1 });

export default [
  {
    name: 'what the keeper takes from the loser',
    files: { [GRAPH]: graph },
    steps: [
      each(['merge always-loser plain-keeper', 'merge plain-loser always-keeper', 'merge a b', 'merge b c', 'merge c d', 'merge a d', 'merge d a'], {
        codes: '0000011', texts: ['already superseded', 'is not active (status: superseded)'],
      }),
      { sh: `cat ${GRAPH}`, expect: holds({
        version: 2, 'plain-keeper.scope': 'always', 'plain-keeper.rationale': 'From the loser.', 'plain-keeper.evidence': 'e2 e1', 'plain-keeper.topics': 'y x',
        'plain-keeper.triggers': 'f-b f-a', 'always-keeper.rationale': 'Kept.',
        'a.supersededBy': 'd', 'b.supersededBy': 'd', 'c.supersededBy': 'd', 'd.triggers': 'f-d f-c f-b k-b f-a k-a', 'd.scope': undefined,
        'other.supersededBy': 'plain-keeper',
      }) },
    ],
  },
];
