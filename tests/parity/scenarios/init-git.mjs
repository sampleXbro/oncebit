// The merge driver in `init --lessons`: what is set in a clone, what stays, and what stops Git from using it.
import { PROJECT, git, has, init } from '../steps.mjs';

const KEY = 'merge.agentsmesh-lessons.driver';
const PATHS = '/usr/bin:/bin:/usr/sbin:/sbin';

/** The driver settings of a repository; shell steps end with exit code 0 when there are none. */
const settings = (...texts) => ({ sh: "git config --get-regexp '^merge[.]' || true", expect: has(...texts) });
const set = (value) => ({ sh: `git config ${KEY} '${value}'` });
const none = { sh: "git config --get-regexp '^merge[.]' || echo none", expect: has('none') };
const unset = { sh: 'git config --remove-section merge.agentsmesh-lessons || true' };
const REPO = { ...PROJECT, '.gitattributes': '.agentsmesh/lessons/lessons.json merge=agentsmesh-lessons\n' };

/** How to install the missing program differs by a decision, and so does its name in quotes. */
const noAdvice = (step) => ({
  ...step,
  view: (text, key) => step.view(text, key).replace(/`(?:agentsmesh|oncebit)` is not installed/, '`<program>` is not installed').replace(/(could not start the driver); [^".]*/, '$1'),
});
const FAILED = 'Could not enable the lessons.json merge driver: ';

export default [
  {
    name: 'the driver: missing, ours, of an older version, a foreign one',
    // The programs keep each other's hook entry or driver in different ways (decisions).
    turns: false,
    files: REPO,
    steps: [
      git('init', '-qb', 'main'),
      { ...init(), expect: has(`✓   Enabled the lessons.json merge driver for this clone (git config ${KEY} "oncebit lessons merge-driver %O %A %B").`, "Each teammate's clone gets") },
      settings('oncebit lessons merge-driver %O %A %B'), init(), { ...init('--json'), expect: has('"mergeDriver":{"status":"unchanged","command":"oncebit lessons merge-driver %O %A %B"}') },
      git('config', '--unset', 'merge.agentsmesh-lessons.name'), { ...init('--json'), expect: has('"status":"unchanged"') }, settings('.name agentsmesh lessons union'),
      // The PATH of a scenario has no npx, so this driver cannot start and both programs replace it.
      git('config', 'merge.agentsmesh-lessons.name', 'my name'), set('npx --no --offline agentsmesh lessons merge-driver %O %A %B'),
      { ...init(), expect: has(`✓   Updated the lessons.json merge driver for this clone (git config ${KEY} "oncebit lessons`) }, settings('.name my name', 'driver oncebit lessons merge-driver'),
      // A driver of AgentsMesh stays while its program is on PATH (for ours a decision), else each program sets its own.
      set('agentsmesh lessons merge-driver %O %A %B'), { ...init('--json'), ignore: ['name'], expect: has('"status":"unchanged"') },
      { sh: `git config ${KEY} | sed 's/agentsmesh/[&]/'`, expect: has('[agentsmesh] lessons merge-driver') },
      { sh: `case $($PROGRAM --version) in agentsmesh*) own=agentsmesh; git config ${KEY} 'npx --no --offline agentsmesh lessons merge-driver %O %A %B';; *) own=oncebit;; esac
          mkdir ../own; ln -s ../bin/$own ../own/$own` },
      { ...init({ env: { PATH: `{side}/own:${PATHS}` } }), expect: has('✓   Updated the lessons.json merge driver for this clone') }, settings('driver oncebit lessons merge-driver'),
      set('./merge.sh %O %A %B'), { ...init(), expect: has(`⚠   Kept your own lessons.json merge driver (${KEY} = "./merge.sh %O %A %B"). To use the oncebit one, run: git config ${KEY} "oncebit lessons merge-driver %O %A %B"`) },
      { ...init('--json'), expect: has('"status":"custom"', '"existing":"./merge.sh %O %A %B"') }, settings('driver ./merge.sh'),
      set(''), { ...init('--json'), expect: has('"status":"custom"', '"existing":""') },
      // The value of the user is quoted, so the name of AgentsMesh is right here.
      set('agentsmesh lessons merge-driver %O %A'), { ...init('--json'), ignore: ['name'], expect: has('"status":"custom"') },
      unset, git('config', '--global', KEY, 'true'), { ...init('--json'), expect: has('"status":"custom"', '"existing":"true"') }, settings('driver true'),
    ],
  },
  {
    name: 'no Git, no program on PATH, a locked or broken configuration, other attributes',
    // The programs keep each other's hook entry or driver in different ways (decisions).
    turns: false,
    files: { ...REPO, '../node_modules/.bin/agentsmesh': '', '../node_modules/.bin/oncebit': '', '../_npx/1/bin/agentsmesh': '', '../_npx/1/bin/oncebit': '' },
    steps: [
      { ...init('--json'), expect: has('"mergeDriver":{"status":"skipped"') },
      git('init', '-qb', 'main'), { ...init('--json', { env: { PATH: '{side}/bin' } }), expect: has('"mergeDriver":{"status":"skipped"') },
      { ...noAdvice(init({ env: { PATH: PATHS } })), expect: has(`⚠   ${FAILED}\`agentsmesh\` is not installed on PATH (npx and package-script bin folders do not count), so git could not start the driver; `) },
      { ...noAdvice(init('--json', { env: { PATH: `{side}/node_modules/.bin:{side}/_npx/1/bin::${PATHS}` } })), expect: has('"status":"failed","command":"oncebit lessons merge-driver %O %A %B","reason":"') },
      none,
      { ...init(), files: { '.git/config.lock': '' }, expect: has(`⚠   ${FAILED}git config failed (error: could not lock config file .git/config: File exists); run: git config ${KEY} "oncebit`) },
      { ...init('--json'), files: { '.git/config.lock': null, '.git/info/attributes': '.agentsmesh/lessons/lessons.json merge=other\n' }, expect: has('"mergeDriver":{"status":"skipped"') },
      { ...init('--json'), files: { '.git/info/attributes': '.agentsmesh/** -merge\n' }, expect: has('"mergeDriver":{"status":"skipped"') }, none,
      { ...init('--json'), files: { '.git/info/attributes': null }, expect: has('"mergeDriver":{"status":"configured"') },
      { ...init('--json', { env: { PATH: PATHS } }), expect: has('"mergeDriver":{"status":"unchanged"') },
      set('./merge.sh'), { ...noAdvice(init({ env: { PATH: PATHS } })), expect: has(`(${KEY} = "./merge.sh"). The oncebit one cannot replace it yet: \`agentsmesh\` is not installed on PATH`) },
      { ...noAdvice(init('--json', { env: { PATH: PATHS } })), expect: has('"status":"custom","command":"oncebit lessons merge-driver %O %A %B","existing":"./merge.sh","reason":"') },
      { ...init('--json'), files: { '.git/config': '[merge\n' }, expect: has('"mergeDriver":{"status":"skipped"') },
    ],
  },
  {
    name: 'a sub-folder of a repository, a linked worktree, a repository inside a repository',
    // The last run of the other program would add its own hook entry (a decision).
    turns: false,
    files: { 'packages/app/agentsmesh.yaml': 'version: 1\n', 'packages/app/package.json': '{}', ...PROJECT },
    steps: [
      git('init', '-qb', 'main'), { ...init({ cwd: 'packages/app' }), expect: has('Enabled the lessons.json merge driver for this clone') }, settings('driver oncebit'),
      { sh: 'git add -A; git status --porcelain; git check-attr merge packages/app/.agentsmesh/lessons/lessons.json .agentsmesh/lessons/lessons.json; git commit -qm one' }, unset,
      git('worktree', 'add', '-q', 'tree', '-b', 'two'), { ...init({ cwd: 'tree' }), expect: has('Enabled the lessons.json merge driver for this clone') }, settings('driver oncebit'),
      unset, git('init', '-q', 'packages/app'), { ...init('--json', { cwd: 'packages/app' }), expect: has('"status":"configured"') }, none,
    ],
  },
];
