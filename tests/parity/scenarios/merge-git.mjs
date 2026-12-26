// Real branches of a real repository, merged by Git with the program as merge driver.
import { ATTRIBUTE, SET_DRIVER as driver, holds, repository, exits, three, version } from '../merges.mjs';
import { GRAPH, both, learn, lessons } from '../steps.mjs';

const files = { '.gitattributes': ATTRIBUTE };
const sh = (command, expect = exits(0), extra = {}) => ({ sh: command, expect, ...extra });
const commit = (name) => sh(`git add ${GRAPH} .gitattributes && git commit -qm ${name}`);
const show = (command, lessonIds, extra) => sh(`${command} && git status --short && cat ${GRAPH}`, holds({ lessons: lessonIds }), extra);
const change = (command, graph) => sh(command, exits(0), { files: { [GRAPH]: graph } });

const sides = three({ both: ['x f-a', 'x f-a', 'x f-a'], left: [null, 'x f-a k-left', null], right: [null, null, 'x f-a k-right'] });
const [base, ours, theirs] = sides;
const twins = three({ 'say-a': [null, ['x f-a', { rule: 'Say it.' }], null], 'say-b': [null, null, ['x f-b', { rule: 'say it.' }]] });
const CUT = JSON.stringify(theirs, null, 2).slice(0, 300);
const all = 'x f-a k-left k-right';

export default [
  {
    name: 'captures and curation on two branches',
    files,
    steps: [
      sh(`git init -q -b main && ${driver}`),
      learn('Run the linter.', 'style', '--trigger-file', 'src/**'), learn('Bump the version first.', 'release', '--trigger-cmd', '^npm publish'), commit('start'),
      sh('git checkout -q -b other'),
      lessons('add', 'Sort the imports.', '--topic', 'style', '--trigger-file', 'lib/**', '--trigger-kw', 'imports'),
      lessons('add', 'run the LINTER.', '--topic', 'style', '--trigger-file', 'lib/**', '--evidence', 'pr-2'),
      learn('Write the changelog.', 'docs', '--trigger-file', 'CHANGELOG.md'), lessons('deprecate', 'release-bump-the-version-first'), commit('other'),
      sh('git checkout -q main'),
      lessons('add', 'Name tests well.', '--topic', 'style', '--trigger-kw', 'tests'),
      lessons('add', 'Run the linter.', '--topic', 'style', '--trigger-cmd', '^npm test', '--evidence', 'pr-1'),
      lessons('add', 'Use the release script.', '--topic', 'release', '--trigger-cmd', '^npm publish'),
      lessons('merge', 'release-bump-the-version-first', 'release-use-the-release-script'), commit('main'),
      sh('git merge --no-edit other && git status --short', exits(0, 'Auto-merging', "Merge made by the 'ort' strategy")),
      ...both('show', 'style-run-the-linter').map((step) => ({ ...step, expect: exits(0, 'pr-1', 'pr-2') })), lessons('journal'), lessons('validate'),
      sh('git merge other && git checkout -q other && git merge main && git status --short', exits(0, 'Already up to date', 'Fast-forward')),
      { ...lessons('query', '--file', 'lib/a.ts', '--cmd', 'npm publish'), expect: exits(0, 'Sort the', 'Use the release') },
    ],
  },
  {
    name: 'criss-cross, new files on both sides and a project in a subfolder',
    steps: [
      repository(sides, { driver, files }),
      sh('git checkout -q other && git merge -q --no-edit main && git checkout -q main && git merge -q --no-edit other~1 && git log --oneline --graph'),
      change('git commit -qam ours2 && git checkout -q other', version({ both: 'x f-a', left: all, right: all, ours2: 'x f-a' })),
      change('git commit -qam theirs2 && git checkout -q main', version({ both: 'x f-a', left: all, right: 'x f-a k-right', theirs2: 'x f-b' })),
      show('git merge -q --no-edit other', 'both left ours2 right theirs2'),
      { files: { '.git': null, '.agentsmesh': null, 'app/.gitattributes': ATTRIBUTE } }, repository([null, ours, theirs], { driver, top: '..', cwd: 'app' }),
      show('git merge -q --no-edit other', 'both left right', { cwd: 'app' }),
    ],
  },
  {
    name: 'rebase, cherry-pick, revert and stash',
    steps: [
      repository(sides, { driver, files }), show('git cherry-pick other', 'both left right'), show('git revert --no-edit HEAD~1; git revert --quit', 'both left right'),
      show('git reset -q --hard HEAD~1 && git rebase -q other', 'both left right'),
      change('git stash -q && git reset -q --hard HEAD~1', version({ both: 'x f-a', left: all, stashed: 'x f-a' })),
      show('git stash pop -q', 'both left right stashed'),
    ],
  },
  {
    name: 'a merge that needs a hand',
    steps: [
      repository(twins, { driver, files }), sh('git merge --no-edit other', exits(1, 'DUPLICATE_RULE', 'CONFLICT')), ...both('validate'), ...both('resolve'),
      lessons('merge', 'say-b', 'say-a'), lessons('validate'), lessons('resolve'),
      sh(`git add ${GRAPH} && git commit -qm merged && git status --short && cat ${GRAPH}`, holds({ lessons: 'say-a say-b', 'say-a.triggers': 'f-a f-b' })),
      lessons('resolve'),
      { files: { '.git': null, '.agentsmesh': null } }, repository([base, ours, CUT], { driver, files }),
      sh('git merge --no-edit other', exits(1, 'on the incoming branch is not a valid', 'CONFLICT')),
      ...both('resolve'), ...both('validate'), lessons('query', '--file', 'a/x'),
    ],
  },
  {
    name: 'a driver that cannot start',
    steps: [
      repository(sides, { driver: "git config merge.agentsmesh-lessons.driver 'no-such-program %O %A %B'", files }),
      sh('git merge --no-edit other', exits(1, 'no-such-program', 'CONFLICT')), show('true', 'both left'),
      ...both('validate').map((step) => ({ ...step, expect: exits(1, 'git still has', 'BEFORE') })),
      lessons('add', 'Kept while merging.', '--topic', 'x', '--trigger-file', 'a/**'), lessons('validate'),
      { ...lessons('resolve'), expect: exits(0, 'from the git merge stages') }, show(`git add ${GRAPH} && git commit -qm merged`, 'both left right'),
    ],
  },
];
