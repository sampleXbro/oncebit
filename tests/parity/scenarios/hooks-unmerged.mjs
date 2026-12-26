// The staging warning of the recall hook in a linked worktree, and for a graph that one of the branches removed.
import { CONFIG, GRAPH, bash, edit, gives, git, graph, lacks, says, silent } from '../steps.mjs';

const one = (id) => graph({ [id]: [`Rule of ${id}.`, 't', { files: ['**/*.ts'] }] });
const commit = (message) => [git('add', '-A'), git('commit', '-qm', message)];
const STOP = `oncebit lessons: do not stage or commit yet. git still has ${GRAPH} in a merge conflict`;
let calls = 0;
/** A session of its own, so that nothing is held back. */
const fresh = (more = {}) => ({ session_id: `u${(calls += 1)}`, ...more });
const work = '{side}/work';
const add = (options) => bash('git add -A', fresh(), options);

export default [
  {
    name: 'a linked worktree has its own graph and its own conflict',
    files: { [GRAPH]: one('top'), 'src/a.ts': '' },
    steps: [
      git('init', '-q', '-b', 'main'), ...commit('base'), git('checkout', '-qb', 'side'), { files: { [GRAPH]: one('side') } }, ...commit('side'),
      git('checkout', '-q', 'main'), { files: { [GRAPH]: one('main') } }, ...commit('main'), git('worktree', 'add', '-q', '-b', 'work', '../work'),
      gives(edit('src/a.ts', fresh({ cwd: work })), ['main'], 'lessons for src/a.ts — '),
      says({ ...git('merge', 'side'), cwd: '../work' }, 'CONFLICT'), { files: { [`../work/${GRAPH}`]: one('main') } },
      says(bash('git add -A', fresh({ cwd: work })), STOP), says(bash('git commit -am x', fresh({ cwd: `${work}/src` })), STOP), says(add({ cwd: '../work' }), STOP),
      silent(add()), lacks(gives(edit('src/a.ts', fresh({ cwd: work })), ['main']), STOP),
    ],
  },
  {
    name: 'a graph that one branch removed',
    files: { [GRAPH]: one('top'), [CONFIG]: {} },
    steps: [
      git('init', '-q', '-b', 'main'), ...commit('base'), git('checkout', '-qb', 'side'), { files: { [GRAPH]: one('side') } }, ...commit('side'),
      git('checkout', '-q', 'main'), git('rm', '-q', GRAPH), git('commit', '-qm', 'no lessons'), silent(add()),
      says(git('merge', 'side'), 'CONFLICT'), silent(add()), { files: { [GRAPH]: null } }, silent(add()),
      git('merge', '--abort'), git('checkout', '-q', 'side'), says(git('merge', 'main'), 'CONFLICT'), silent(add()),
      // The common ancestor again, without the change of this branch.
      { files: { [GRAPH]: one('top') } }, says(add(), STOP), { files: { [GRAPH]: null } }, silent(add()),
    ],
  },
];
