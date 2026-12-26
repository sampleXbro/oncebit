// The recall hook warns before a command would stage or commit a graph that Git could not merge.
import { GRAPH, bash, edit, gives, git, graph, lessons, says, silent, tool } from '../steps.mjs';

const sorted = (value) => {
  if (Array.isArray(value) || value === null || typeof value !== 'object') return value;
  return Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted(value[key])]));
};
/** A graph as both programs write it: with sorted keys, so that near changes conflict. */
const text = (rows) => `${JSON.stringify(sorted(graph(rows)), null, 2)}\n`;
const rule = (words, more = {}) => ({ z: [words, 't', { keywords: ['basekw'] }, more] });
const base = text(rule('Base rule.'));
const ours = text({ a: ['Our rule.', 't', { commands: ['git commit'] }], ...rule('Base rule.') });
const theirs = text({ b: ['Their rule.', 't', { commands: ['git commit'] }], ...rule('Base rule.') });
const put = (content, file = GRAPH) => ({ files: { [file]: content } });
/** Both branches change the graph, then Git tries to merge them. */
const merge = (mine, other, file) => [
  { files: { 'src/a.ts': '' } }, put(base, file),
  git('init', '-q', '-b', 'main'), git('add', '-A'), git('commit', '-qm', 'base'), git('checkout', '-qb', 'side'),
  put(other, file), git('commit', '-qam', 'theirs'), git('checkout', '-q', 'main'), put(mine, file), git('commit', '-qam', 'ours'),
  says(git('merge', 'side'), 'CONFLICT'),
];

const STOP = '"additionalContext":"oncebit lessons: do not stage or commit yet. ';
const UNMERGED =
  `${STOP}git still has ${GRAPH} in a merge conflict, and the file does not hold the lessons from both branches (the lessons merge ` +
  `driver may not have run). Run \`oncebit lessons resolve\` BEFORE \`git add ${GRAPH}\`, or the other branch's lessons are dropped.`;
const MARKED =
  `${STOP}${GRAPH} has unresolved git merge conflict markers (a merge conflict), so no lesson can be read. Run \`oncebit lessons ` +
  `resolve\` to combine the lessons from both branches, then \`git add ${GRAPH}\`.`;
const OFF =
  `oncebit lessons: ${GRAPH} has an unresolved merge conflict, so lesson recall is off. Resolve it, then run \`oncebit lessons validate\`.`;
const below = { cwd: '{root}/src' };
const app = { cwd: '{root}/packages/app' };
const APP = `packages/app/${GRAPH}`;

export default [
  {
    name: 'a graph without markers that Git still holds unmerged',
    steps: [
      // Our own version again: what a merge driver that Git could not start leaves behind.
      ...merge(ours, theirs), put(ours),
      gives(bash('git commit -m "merge"'), ['a'], `${UNMERGED}\\n\\nRecalled oncebit lessons for git commit -m \\"merge\\" — `),
      ...['git add -A', 'git add .agentsmesh', 'git stage -p', 'git rebase --continue', 'npm test && A=1 git -C . add -u', `sh -c "cd x; git add '*.json'"`]
        .map((command) => says(bash(command), `${UNMERGED}"`)),
      ...['git status', 'git add src/a.ts', 'git merge --abort', 'git add :!.agentsmesh', 'echo "git add -A"'].map((command) => silent(bash(command))),
      silent(tool('PostToolUse', 'Bash', { command: 'git add -A' })), silent(edit('src/a.ts', { session_id: 's2' })),
      silent(bash('git add .', below)), says(bash('git add ..', below), UNMERGED),
      // Without Git on PATH nobody can tell, so nothing is said.
      silent(bash('git add -A', {}, { env: { PATH: '{side}/bin' } })),
      lessons('resolve'), silent(bash('git add -A')), git('add', '-A'), gives(bash('git commit -m "merge"'), ['b'], '"Recalled'),
    ],
  },
  {
    name: 'a graph with conflict markers',
    steps: [
      ...merge(ours, theirs),
      says(bash('git add -A'), `${MARKED}\\n\\n${OFF}"`), says(bash('git commit -am x'), `${MARKED}"`), silent(bash('git status')),
      says(bash('git status', { session_id: 's2' }), `"${OFF}"`), says(edit('src/a.ts', { session_id: 's3' }), `"${OFF}"`),
      lessons('resolve'), gives(bash('git commit -am x'), ['a', 'b'], '"Recalled'),
    ],
  },
  {
    name: 'one rule changed on both sides, and repairs by hand',
    steps: [
      ...merge(text(rule('Base rule.', { evidence: ['e1'] })), text(rule('Base rule, but better.'))),
      put(text(rule('Base rule.', { evidence: ['e1'] }))), says(bash('git add -A'), UNMERGED),
      put(text(rule('Base rule, but better.', { evidence: ['e1'] }))), silent(bash('git add -A')),
      put('{ broken'), says(bash('git add -A'), `"oncebit lessons: ${GRAPH} is unreadable (corrupt)`),
    ],
  },
  {
    name: 'a project below the top folder, and a branch that holds no graph',
    steps: [
      ...merge(ours, '{ not a graph\n', APP), put(ours, APP), says(bash('git add -A', app), UNMERGED), silent(bash('git add -A')),
      // There is nothing to combine: only a file that is still one of the two sides counts.
      put(theirs, APP), silent(bash('git add -A', app)),
    ],
  },
];
