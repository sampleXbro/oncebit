// Setting a project up: an empty folder, a Git repository, an existing project, sub-folders, second runs, flags.
import { CONFIG, GRAPH, PROJECT, edit, git, graph, has, init, learn, lessons } from '../steps.mjs';

const HOOKS = '.agentsmesh/hooks.yaml';
const ROOT = '.agentsmesh/rules/_root.md';
const SKILL = '.agentsmesh/skills/lessons/SKILL.md';

const HOOK_LINE = /✓ {3}(?:Created .agentsmesh\/hooks.yaml and wired the lessons recall hook into it|Wired the lessons recall hook into .agentsmesh\/hooks.yaml) /;

/**
 * Without agentsmesh.yaml the host creates a full project first, ours sets up lessons only (a decision). This view
 * keeps the lessons part: no lines about other files, one text for a new hooks.yaml, no last hint (the host has
 * none here), no team hint (the host has none without a package.json) and no hint that agentsmesh.yaml is missing.
 */
const lessonsPart = (text, key) => {
  if (text.startsWith('{')) {
    const { success, command, data } = JSON.parse(text);
    return JSON.stringify({ success, command, lessons: { ...data.lessons, recallHook: 0, recallHookTeamHint: 0 } }, null, 1);
  }
  if (key === 'stderr') return text.replace(/^.*(?:Lessons recall hooks call|No agentsmesh.yaml here,) .*\n/gm, '');
  return text
    .replace(/^[^]*?(?=✓ {3}Created)/, '')
    .replace(HOOK_LINE, '✓   <new hooks.yaml> ')
    .replace(/Run 'agentsmesh generate' to project .*\n$/, '');
};

/** The rule block, the ignore lines and the notes in hooks.yaml, which `ignoreFiles` or the comparison by meaning leave out. */
const parts = (folder = '.') => ({
  sh: `cd ${folder} && sed -n '/lessons-contract:start/,/lessons-contract:end/p' ${ROOT}; grep lessons .gitignore; grep '^#' ${HOOKS}`,
  expect: has('## Lessons (BLOCKING)', '.agentsmesh/lessons/*.tmp', 'yaml-language-server'),
});

/** Wrong program names in the files a run wrote. The comparison cannot see them, it treats both names as equal. */
const ownNames = {
  sh: `case $($PROGRAM --version) in agentsmesh*) me=agentsmesh; other=oncebit;; *) me=oncebit; other=agentsmesh;; esac
    grep -nE "$other (lessons|init)" ${ROOT} ${SKILL} | sed "s/$other/[&]/g"; grep -cE "$me lessons" ${ROOT} ${SKILL}`,
  expect: has(`${ROOT}:2`, `${SKILL}:5`),
};

/** What Git knows about the merge driver, and whether it starts the program that set it. */
const driver = {
  sh: `git config --local --get-regexp '^merge[.]'; git check-attr merge .agentsmesh/lessons/lessons.json
    case $($PROGRAM --version) in agentsmesh*) me=agentsmesh;; *) me=oncebit;; esac; git config merge.agentsmesh-lessons.driver | sed "s/^$me lessons/own/"`,
  expect: has('.driver oncebit lessons merge-driver %O %A %B', '.name oncebit lessons union', 'merge: agentsmesh-lessons', 'own merge-driver'),
};

/** Managed parts as an older version left them. */
const aged = (text) =>
  text.replace('BLOCKING', 'optional').replace('Iron Law', 'Soft Law').replace(/command: (?:oncebit )?agentsmesh lessons/, 'command: npx agentsmesh lessons');
/** The same words in another order, with a missing hooks.yaml so that the programs can take turns. */
const order = (...args) => ({ ...init(), run: args, files: { [HOOKS]: null }, expect: has('Lessons recall hooks call') });
/** Both sides run AgentsMesh. It does not know the hook entry of ours and gives its team hint only for its own. */
const byAgentsMesh = (command, ...texts) => ({
  run: [command], with: 'agentsmesh', view: (text) => text.replace(/^.*Lessons recall hooks call .*\n/gm, ''), expect: has(...texts),
});
const commit = (message) => ({ sh: `git add -A && git commit -qm '${message}' && git status --porcelain` });

export default [
  {
    name: 'an empty folder, twice, and a sub-folder of it',
    // The second run of the other program would add its own hook entry (a decision).
    turns: false,
    // Files of the full project. `parts` checks what `init --lessons` puts into the last two.
    ignoreFiles: ['agentsmesh.yaml', 'agentsmesh.local.yaml', '_example', 'mcp.json', 'permissions.yaml', '.agentsmesh/ignore', ROOT, '.gitignore'],
    files: { 'packages/app/src/a.ts': '' },
    steps: [
      { ...init(), view: lessonsPart, expect: has('Created .agentsmesh/lessons/lessons.json', 'The graph starts empty', 'Lessons subsystem ready') },
      parts(), ownNames,
      { ...init(), view: lessonsPart, expect: has('Kept .agentsmesh/lessons/lessons.json (already current)', 'Recall + capture loop:') },
      { ...init('--json', { cwd: 'packages/app' }), view: lessonsPart, expect: has('project/packages/app/.agentsmesh/lessons/lessons.json') },
      parts('packages/app'),
      learn('Format before you commit.', 'style', '--trigger-file', 'src/*.ts'),
      lessons('topics', { cwd: 'packages/app' }), { ...edit('{root}/src/x.ts'), expect: has('Format before you commit.') }, lessons('validate'),
    ],
  },
  {
    name: 'a Git repository: captures on two branches and in a clone merge without a conflict',
    // The other program would add its own hook entry and take the driver for a foreign one (decisions).
    turns: false,
    files: { ...PROJECT, '.gitignore': 'node_modules' },
    steps: [
      git('init', '-qb', 'main'),
      { ...init(), expect: has('Enabled the lessons.json merge driver for this clone (git config merge.agentsmesh-lessons.driver "oncebit lessons') },
      driver, parts(), ownNames,
      { ...init(), expect: has('Lessons recall hook in .agentsmesh/hooks.yaml is already current') },
      { ...init('--json'), expect: has('"status":"unchanged"', '"recallHook":{"status":"current"}', '"lessonsOnly":true') },
      learn('Base rule.', 'base', '--trigger-kw', 'base'), commit('base'),
      git('switch', '-qc', 'one'), learn('Rule of branch one.', 'one', '--trigger-file', 'src/one.ts'), commit('one'),
      git('switch', '-q', 'main'), learn('Rule of the main branch.', 'two', '--trigger-file', 'src/two.ts'), commit('two'),
      { sh: 'git merge -q --no-edit one && git status --porcelain && echo clean', expect: has('clean') },
      { ...lessons('journal'), expect: has('Base rule.', 'Rule of branch one.', 'Rule of the main branch.') },
      git('clone', '-q', '.', '../clone'),
      { ...init({ cwd: '../clone' }), expect: has('Kept .agentsmesh/lessons/lessons.json', 'Enabled the lessons.json merge driver for this clone') },
      { sh: 'git -C ../clone status --porcelain; git status --porcelain' },
    ],
  },
  {
    name: 'an existing project keeps its own files, managed parts come back after edits',
    // The second run of the other program would add its own hook entry (a decision).
    turns: false,
    files: {
      ...PROJECT,
      [GRAPH]: graph({ a: ['Rule A.', 'one', { files: ['src/**'] }] }), [CONFIG]: '{ "recallLimit": 3 }',
      '.agentsmesh/lessons/lessons.json.4242.tmp': 'old', '.agentsmesh/lessons/notes.tmp': 'mine',
      '.agentsmesh/skills/mine/SKILL.md': '---\nname: mine\n---\n', [SKILL]: 'An old manual.\n',
      [ROOT]: '---\nroot: true\ntargets: [claude-code]\n---\n\n# Our rules\n\nBe kind.\n', '.agentsmesh/rules/other.md': '# Other\n',
      [HOOKS]: '# ours\nPreToolUse:\n  - matcher: Bash # shell only\n    command: ./check.sh\nStop:\n  - command: ./done.sh\n',
      '.gitignore': '# ours\n/dist\n.agentsmesh/lessons/*.tmp\n', '.gitattributes': '*.ts text\n',
    },
    steps: [
      {
        ...init(), age: { '.agentsmesh/lessons/lessons.json.4242.tmp': 5 },
        expect: has('Kept .agentsmesh/lessons/lessons.json', 'Refreshed .agentsmesh/skills/lessons/SKILL.md (managed'),
      },
      { sh: `grep -o '# .*' ${HOOKS}`, expect: has('# ours', '# shell only') },
      { ...init('--json'), expect: has('"created":[]', '"updated":[]', '"rootRuleUpdated":false', '"gitignoreUpdated":false', '"gitattributesUpdated":false') },
      { ...init(), edit: 'project/.agentsmesh', change: aged, expect: has('Refreshed .agentsmesh/skills', 'Injected the Lessons ritual block', 'Wired the lessons recall hook') },
      {
        ...init('--json'), files: { [SKILL]: null, [ROOT]: null, [HOOKS]: null, [CONFIG]: null, [GRAPH]: null, '.gitignore': null, '.gitattributes': null },
        // A new graph is written, which clears what a stopped writer left behind; other names stay.
        age: { '.agentsmesh/lessons/notes.tmp': 5, '.agentsmesh/lessons/lessons.json.4242.tmp': 5 },
      },
      { sh: 'ls .agentsmesh/lessons', expect: (out) => has('config.json\nlessons.json\nnotes.tmp\n')(out) },
      { ...init(), files: { [GRAPH]: null } }, lessons('query', '--always'),
    ],
  },
  {
    name: 'a project inside a project, the home folder',
    files: {
      ...PROJECT, [GRAPH]: graph({ a: ['Rule of the root.', 'one', { files: ['src/**'] }] }),
      'packages/app/agentsmesh.yaml': 'version: 1\n', 'packages/app/package.json': '{}', 'packages/app/src/a.ts': '',
    },
    steps: [
      { ...init({ cwd: 'packages/app' }), expect: has('Created .agentsmesh/lessons/lessons.json') },
      lessons('add', 'Rule of the app.', '--topic', 'app', '--new-topic', '--topic-summary', 'S.', '--trigger-file', 'src/a.ts', { cwd: 'packages/app/src' }),
      { ...lessons('query', '--file', 'src/a.ts', { cwd: 'packages/app' }), expect: has('Rule of the app.') },
      { ...lessons('query', '--file', 'src/a.ts'), expect: has('Rule of the root.') },
      { ...init({ env: { HOME: '{root}' } }), expect: has('Kept .agentsmesh/lessons/lessons.json') },
      lessons('query', '--file', 'src/a.ts', { env: { HOME: '{root}' } }),
    ],
  },
  {
    name: 'AgentsMesh brings the rule, the manual and the hook to the tools',
    // It has checksums of files that name the program.
    ignoreFiles: ['.agentsmesh/.lock'],
    files: { ...PROJECT, 'agentsmesh.yaml': 'version: 1\ntargets: [claude-code, cursor]\nfeatures: [rules, skills, hooks]\n', 'src/a.ts': '' },
    steps: [
      learn('Format before you commit.', 'style', '--trigger-file', 'src/*.ts'), init(),
      byAgentsMesh('generate', '✓ created .claude/settings.json', '✓ created .cursor/skills/lessons/SKILL.md'),
      byAgentsMesh('check', 'Lock file is in sync'), byAgentsMesh('lint', 'All checks passed'), byAgentsMesh('generate', '(8 unchanged)'),
      // Start the hook as the tool would do it.
      { sh: `sh -c "$(sed -n 's/^ *"command": "\\(.*\\)"$/\\1/p' .claude/settings.json | head -1)" <<'END'\n${edit('{root}/src/a.ts').stdin}\nEND`, expect: has('Format before you commit.') },
    ],
  },
  {
    name: 'flags, colours, the order of words',
    files: PROJECT,
    steps: [
      init('--jsn'), init('--jsn', '--json'), init('--lessonss'), init('--nope=1'),
      { ...init({ env: { FORCE_COLOR: '1' } }), files: { [HOOKS]: 'PreToolUse: [' } },
      order('init', '--lessons', '-x', 'more', 'words'), order('--json', 'init', '--lessons'),
      order('init', '--lessons=true', '--json', 'false'), order('init', '--lessons', '--json=false'),
      order('init', '--lessons', '--yes', '--targets', 'cursor'), order('init', '--all-targets', '--lessons'),
      init('--global'), init('--global', '--json'), init('--global', '--nope'), init('--target', 'cursor'),
    ],
  },
];
