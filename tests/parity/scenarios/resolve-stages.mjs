// `lessons resolve` while Git still holds the three versions: no merge driver was set up.
import { holds, repository, exits, three, version } from '../merges.mjs';
import { GRAPH, both, lessons } from '../steps.mjs';

const sh = (command, expect = exits(0), extra = {}) => ({ sh: command, expect, ...extra });
const conflict = (command, extra) => sh(command, exits(1, 'CONFLICT'), extra);
const resolve = (...texts) => ({ ...lessons('resolve'), expect: exits(0, ...texts) });
const show = (command, lessonIds) => sh(`${command} && git status --short && cat ${GRAPH}`, holds({ lessons: lessonIds }));
/** Put the conflict back as Git first wrote it. */
const again = (style = 'merge') => sh(`git checkout -q --conflict=${style} -- ${GRAPH} && git status --short`, exits(0, 'UU'));
const change = (command, graph) => sh(command, exits(0), { files: { [GRAPH]: graph } });
const done = (command) => sh(`git add ${GRAPH} && GIT_EDITOR=true ${command} && git status --short`);
const fresh = { files: { '.git': null, '.agentsmesh': null } };

const sides = three({
  both: ['x f-a', 'x f-a', ['x f-a', { evidence: ['t1'] }]], left: [null, 'x f-a k-left', null], right: [null, null, 'x f-a k-right'], 'right-2': [null, null, 'x f-b'],
}, { topics: { dropped: ['Unused.', null, 'Unused.'] } });
const [base, ours, theirs] = sides;
const twins = three({ 'say-a': [null, ['x f-a', { rule: 'Say it.' }], null], 'say-b': [null, null, ['x f-b', { rule: 'say it.' }]] });
const text = (graph) => `${JSON.stringify(graph, null, 2)}\n`;
const CUT = text(theirs).slice(0, 300);
const REST = text(theirs).slice(text(theirs).indexOf('    "right": {'));

export default [
  {
    name: 'during a merge, again after it, and once it is staged',
    steps: [
      repository(sides), { ...lessons('resolve'), expect: exits(1, 'Nothing to resolve') }, conflict('git merge other'),
      resolve('from the git merge stages: 4 lessons (1 only on this branch, 2 only on the incoming branch)', 'then finish the merge (git commit)'),
      sh(`cat ${GRAPH}`, holds({ lessons: 'both left right right-2', topics: 'x', 'both.evidence': 't1' })),
      ...both('resolve').map((step) => ({ ...step, expect: exits(0) })),
      again(), { ...lessons('resolve', '--json'), expect: exits(0, '"source":"index"', '"nextStep":"merge"') },
      lessons('add', 'Written while merging.', '--topic', 'x', '--trigger-file', 'a/**'), resolve('it holds all 5 lessons'),
      { edit: 'project/.agentsmesh/lessons', change: (graph) => graph.replace('Written while', 'Written \\ud83d while'), ...resolve('it holds all 5 lessons') },
      { files: { [GRAPH]: ours } }, resolve('from the git merge stages'), { files: { [GRAPH]: null } }, resolve('from the git merge stages'),
      show(`git add ${GRAPH} && git commit -qm merged`, 'both left right right-2'),
      ...both('resolve').map((step) => ({ ...step, expect: exits(1, 'Nothing to resolve') })),
    ],
  },
  {
    name: 'during a rebase, a cherry-pick, a revert and a stash pop',
    steps: [
      repository(sides), conflict('git rebase other'), resolve('git rebase --continue'), done('git rebase --continue'),
      show('git log --oneline', 'both left right right-2'),
      sh('git reset -q --hard ORIG_HEAD'), conflict('git rebase --apply other', { expect: exits(1) }), resolve('git rebase --continue'), sh('git rebase --abort'),
      conflict('git cherry-pick other'), resolve('git cherry-pick --continue'), done('git cherry-pick --continue'), show('git log --oneline', 'both left right right-2'),
      change('git commit -qam later', version({ both: 'x f-z', left: 'y f-y' })), conflict('git revert --no-edit HEAD~1'), resolve('git revert --continue'),
      sh('git revert --abort'),
      change('git stash -q && git reset -q --hard HEAD~1', version({ both: 'x f-s', stashed: 'x f-s' })), conflict('git stash pop'), resolve('and commit the fix.'),
      { ...lessons('resolve', '--json'), expect: exits(0, '"nextStep":"none"') },
    ],
  },
  {
    name: 'a version that is missing, byte-order marks, and a project in a subfolder',
    steps: [
      repository([null, ours, theirs], { top: '..', cwd: 'app' }), conflict('git merge other', { cwd: 'app' }),
      { ...lessons('validate', { cwd: 'app' }), files: { [`app/${GRAPH}`]: ours }, expect: exits(1, 'git still has') },
      { ...resolve('from the git merge stages'), cwd: 'app' }, sh(`cat app/${GRAPH}`, holds({ lessons: 'both left right right-2', topics: 'dropped x' })),
      { files: { '.git': null, app: null } }, repository([base, null, theirs]), conflict('git merge other'), resolve('already resolved'), { files: { [GRAPH]: null } },
      resolve('0 only on this branch, 3 only on the incoming branch'), sh(`cat ${GRAPH}`, holds({ lessons: 'both right right-2', topics: 'x' })),
      fresh, repository([base, ours, null]), conflict('git merge other'), resolve('already resolved'), { files: { [GRAPH]: theirs } },
      resolve('2 only on this branch, 0 only on the incoming branch'), sh(`cat ${GRAPH}`, holds({ lessons: 'both left' })),
      fresh, repository(sides.map((graph) => `\ufeff${text(graph)}`)), conflict('git merge other'), resolve('from the git merge stages: 4 lessons'),
      { edit: `project/${GRAPH}`, change: (seen) => `\ufeff${seen}` }, resolve('already resolved'), lessons('validate'),
    ],
  },
  {
    name: 'a version that cannot be read',
    steps: [
      repository([base, ours, CUT]), conflict('git merge other'),
      ...both('resolve').map((step) => ({ ...step, expect: exits(1, 'on the incoming branch is not a valid', 'its conflict markers hold both sides') })),
      { files: { [GRAPH]: ours } }, { ...lessons('resolve'), expect: exits(1, 'Fix that side by hand') }, { ...lessons('validate'), expect: exits(1, 'git still has') },
      { ...lessons('validate'), files: { [GRAPH]: base }, expect: exits(0) }, again(),
      { edit: `project/${GRAPH}`, change: (seen) => seen.replace(/=======\n[^]*>>>>>>>/, () => `=======\n${REST}>>>>>>>`) },
      resolve('from the conflict markers in the file: 4 lessons'), sh(`cat ${GRAPH}`, holds({ lessons: 'both left right right-2' })),
      fresh, repository([base, { ...ours, version: 3 }, theirs]), conflict('git merge other'),
      ...both('resolve').map((step) => ({ ...step, expect: exits(1, 'schema version 3, newer') })),
      fresh, repository([CUT, ours, theirs]), conflict('git merge other'), { ...lessons('resolve'), expect: exits(0, 'The merge base in git could not be read') },
      again(), { ...lessons('resolve', '--json'), expect: exits(0, '"baseKnown":false') },
      fresh, repository(sides), conflict('git merge other'), sh(`rm -f .git/objects/$(git rev-parse ':3:${GRAPH}' | sed 's,^..,&/,')`),
      ...both('resolve').map((step) => ({ ...step, expect: exits(1, 'git could not read merge stage 3') })),
      { ...lessons('validate'), files: { [GRAPH]: ours }, expect: exits(1, 'git still has') },
    ],
  },
  {
    name: 'the combination has new errors',
    steps: [
      repository(twins), conflict('git merge other'), { ...lessons('resolve'), expect: exits(0, 'new validation errors') }, lessons('validate'),
      again('diff3'), { ...lessons('resolve', '--json'), expect: exits(0, 'DUPLICATE_RULE') }, ...both('resolve'),
    ],
  },
];
