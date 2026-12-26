// The other files of `init --lessons`: rule block, manual, settings, ignore and attribute files, an old store, refusals.
import { CONFIG, GRAPH, PROJECT, graph, has, init, lessons } from '../steps.mjs';

const ROOT = '.agentsmesh/rules/_root.md';
const SKILL = '.agentsmesh/skills/lessons/SKILL.md';
const HOOKS = '.agentsmesh/hooks.yaml';
const LESSONS = '.agentsmesh/lessons';
const [START, END] = ['<!-- agentsmesh:lessons-contract:start -->', '<!-- agentsmesh:lessons-contract:end -->'];
const FRONT = '---\nroot: true\n---';
const MARKER = '.agentsmesh/lessons/lessons.json merge=agentsmesh-lessons';
const RUNTIME = ['recall-log.jsonl', 'capture-log.jsonl', 'outcome-log.jsonl', '.lessons.lock/', '*.tmp'].map((name) => `${LESSONS}/${name}`);

/** The rule text of an early AgentsMesh version, pasted without the marker lines. */
const EARLY = `## Lessons (BLOCKING REQUIREMENT — MUST run both, no exceptions; the user will check)

Graph \`.agentsmesh/lessons/lessons.json\` is canonical — never hand-edit. Manual: the \`lessons\` skill.

**Recall — MUST run before every file edit and every state-changing command** (build/test/install/migrate/git-write): \`agentsmesh lessons query --file <path> --cmd <command>\`, then apply every rule. Pure-read commands (cat/ls/grep/git-log) and the recall query itself are exempt.

**Capture — MUST run immediately after any failure** (a failing test/CI/lint/typecheck, a code review, a user correction, a regression, or a wrong assumption — yours or anyone's): \`agentsmesh lessons add "<rule>" --topic <id> --trigger-file <glob> --evidence <sha|lesson-id>\`.

No shell? Use the \`lessons_query\` / \`lessons_add\` MCP tools. Skip either and the system does not exist.`;

/**
 * Set up again after a change of the root rule. `change` builds the new text from the block the program wrote and
 * from the text in it as AgentsMesh words it, without the marker lines.
 */
const rule = (change, said = 'Injected the Lessons ritual block') => ({
  ...init(),
  edit: 'project/.agentsmesh/rules',
  change: (text) => {
    const [block, inner] = /<!-- agentsmesh:lessons-contract:start -->\n([^]*?)\n<!-- agentsmesh:lessons-contract:end -->/.exec(text);
    return change(block, inner.replaceAll('oncebit lessons', 'agentsmesh lessons'), text);
  },
  expect: has(said),
});
const KEPT = 'already carries the current Lessons block';

/** Set up with these files and look for these texts. */
const seeded = (files, ...texts) => ({ ...init(), files: { [HOOKS]: null, ...files }, expect: has(...texts) });
/** Setup must stop with exit code 1 and these texts. */
const refused = (files, ...texts) => ({
  ...seeded(files),
  expect: (stdout, status, stderr) => {
    has(...texts)(stdout, status, stderr);
    if (status !== 1) throw new Error(`exit ${status}`);
  },
});
/** Replace what is there: `files` first removes, then writes. */
const again = (path, content) => ({ [path]: null, [`./${path}`]: content });
/** Start again with only these files. */
const anew = (files) => ({ '.agentsmesh': null, '.gitignore': null, '.gitattributes': null, ...Object.fromEntries(Object.entries(files).map(([path, content]) => [`./${path}`, content])) });
/** The files of a lessons store from before lessons.json. */
const store = (glob, text) => ({
  [`${LESSONS}/index.yaml`]: `version: 1\nclusters:\n  - topic: names\n    file: .agentsmesh/lessons/topics/names.md\n    summary: Names\n    triggers:\n      file_globs: ['${glob}']\n      command_patterns: []\n      keywords: [naming]\n`,
  [`${LESSONS}/topics/names.md`]: `# Names\n\n## Rules\n\n- ${text}\n`,
  [`${LESSONS}/journal.md`]: '# Journal\n',
});
const [ADDED, BOUND] = ['Added the lessons runtime files', 'Bound .agentsmesh/lessons/lessons.json to the merge driver'];
const featureOff = (file) =>
  `The lessons recall hook will not reach any tool: \`hooks\` is not in \`features\` in ${file}. Add \`hooks\` to \`features\` in ${file}, then run`;
/** The text must be missing in what the host prints. */
const without = (...texts) => (stdout, status, stderr) => {
  const found = texts.find((text) => `${stdout}${stderr}`.includes(text));
  if (found || status !== 0) throw new Error(`exit ${status}, found ${found}`);
};

/** Root rules without a block. */
const RULES = [
  '', '\n\n', 'Text.', FRONT, `${FRONT}\n`, '---\r\nroot: true\r\n---\r\n\r\n# Rules\r\n\r\nText.\r\n', `\ufeff${FRONT}\n\nText.\n`,
  '---\nroot: true\n\nNever closed.\n', '--- \nroot: true\n---\t\n\nText.\n', '---\n---\nText.\n', '---\ndescription: a --- b\n---\nText\n\n---\n\nMore\n',
  `\n${FRONT}\n\nText.\n`, `${START}\nNo end.\n`, `No start.\n${END}\n`, `${END}\n${START}\n`, 'Costs $& and $1 and $$.\n', '日本語\n',
];
/** Contents of .gitignore and .gitattributes, and whether something is missing in them. */
const IGNORES = [
  ['', '', true], ['node_modules', '*.md text', true], [null, null, true],
  ...['.agentsmesh', '.agentsmesh/', '.agentsmesh/**', '  .agentsmesh/lessons/  ', `# all\n${RUNTIME.join('\n')}`].map((text) => [`${text}\n`, `  ${MARKER}  \n`, false]),
  [`/.agentsmesh/\n# ${RUNTIME[0]}\n!${RUNTIME[1]}\n*.jsonl\n${LESSONS}/.lessons.lock\n  ${RUNTIME[4]} \n`, `# ${MARKER}\n${MARKER} -text\n`, true],
  ['\ufeff# ours\r\ndist\r\n', '\ufeff*.ts text\r\n*.md text\r\n', true], [`dist\r\n${RUNTIME.join('\r\n')}\r\n`, `*.ts text\r\n${MARKER}\r\n`, false],
];
/** agentsmesh.yaml, agentsmesh.local.yaml, and the file whose features leave the hooks out. */
const FEATURES = [
  ['features: [rules, skills]\n', null, 'agentsmesh.yaml'], ['features: []\n', null, 'agentsmesh.yaml'], ['features: [rules, hooks]\n', 'features:\n  - rules\n', 'agentsmesh.local.yaml'],
  ['features: [1, null, "hooks "]\n', 'features: []\n', 'agentsmesh.yaml'], ['features: [rules]\n', 'features: [\n', 'agentsmesh.yaml'], ['features: [rules]\n', '- hooks\n', 'agentsmesh.yaml'],
  ['features: [rules, hooks]\n', null], ['features: [rules]\n', 'features: [hooks]\n'], ['version: 1\n', 'features: [rules]\n', 'agentsmesh.local.yaml'], ['features: rules\n', null],
  ['features: [rules\n', 'features: [rules]\n'], ['- features\n', null], ['', null],
];

export default [
  {
    name: 'the rule block in every state of the root rule',
    // Each step starts from the block the same program wrote.
    turns: false,
    files: { ...PROJECT, [HOOKS]: 'x: [' },
    steps: [
      init(),
      rule((block) => `# Title\n\nText.\n\n${block}\n`), rule((block, raw, text) => text, KEPT), rule((block, raw, text) => `${text}\n\n`),
      rule((block, raw, text) => text.trimEnd()), rule((block) => `${block}\n\n# Rules\n\n${block}\n${block}`), rule((block) => `${FRONT}\n\n# Rules\n\n${block}\nAfter.\n`),
      rule(() => `${FRONT}\n\n\n\n\n${START}\nold text\n${END}\n\n\n\nBody.\n\n\n`), rule((block) => `  ${block}  # Same line\n`),
      rule((block, raw) => `# Rules\n\n${raw}\n\nMore.\n`), rule((block, raw) => `${raw}\n\n${raw}\n\n${raw}\n`),
      rule((block, raw) => `${FRONT}\n\n${raw.replaceAll(' --session auto', '')}\n\n# Rules\n`), rule(() => `# Rules\n\n${EARLY}\n\n${EARLY}\nEnd.\n`),
      rule((block, raw) => `${block}\n\n${raw.replace('MUST run', 'should run')}\n`, KEPT), rule((block) => `# Rules\n${block.slice(START.length, -END.length)}End.\n`),
    ],
  },
  {
    name: 'root rule, ignore file, attribute file and features in many forms',
    files: PROJECT,
    // Each step has one form of every file; they do not influence each other, so one run checks them all.
    steps: RULES.map((text, i) => {
      const [ignores, attributes, changes] = IGNORES[i % IGNORES.length];
      const [project, local, off] = FEATURES[i % FEATURES.length];
      return {
        ...init(),
        files: { [HOOKS]: null, [ROOT]: text, '.gitignore': ignores, '.gitattributes': attributes, 'agentsmesh.yaml': project, 'agentsmesh.local.yaml': local },
        expect: (stdout, status, stderr) => {
          has('Injected the Lessons ritual block', ...(changes ? [ADDED, BOUND] : []), ...(off ? [featureOff(off)] : []))(stdout, status, stderr);
          without(...(changes ? [] : [ADDED, BOUND]), ...(off ? [] : ['will not reach any tool']))(stdout, status, stderr);
        },
      };
    }),
  },
  {
    name: 'replaced links and modes, settings and manual, the features hint as JSON',
    files: PROJECT,
    steps: [
      { ...seeded({ '.gitignore': 'dist\n', '.gitattributes': '*.md text\n', [SKILL]: 'mine\n' }, ADDED, BOUND, `Refreshed ${SKILL}`), mode: { '.gitignore': 0o600, '.gitattributes': 0o444 } },
      { sh: 'rm .gitignore .gitattributes; echo linked > mine.txt; ln -s mine.txt .gitignore; ln -s mine.txt .gitattributes' },
      seeded({ [CONFIG]: '{ broken', [GRAPH]: '{ broken' }, ADDED, BOUND, `Kept ${CONFIG}`, `Kept ${GRAPH}`),
      { sh: 'ls -l .gitignore .gitattributes mine.txt | cut -c1-10', expect: (out) => has('-rw-r--r--\n-rw-r--r--')(out) },
      seeded({ [CONFIG]: null, [`${CONFIG}/x`]: '', [GRAPH]: null, [`${GRAPH}/x`]: '', [SKILL]: '' }, `Kept ${CONFIG}`, `Kept ${GRAPH}`, `Refreshed ${SKILL}`),
      { ...init('--json'), files: { [HOOKS]: null, [CONFIG]: null, [GRAPH]: null, 'agentsmesh.yaml': 'features: [rules]\n' }, expect: has(`"hooksFeatureWarning":"${featureOff('agentsmesh.yaml')}`) },
    ],
  },
  {
    name: 'an old store is taken over first, a broken one stops everything',
    files: { ...PROJECT, ...store('src/**/*.ts', 'Name things well.') },
    steps: [
      { ...init(), expect: has(`Kept ${GRAPH}`, 'Recall + capture loop:') }, lessons('query', '--file', 'src/a.ts'), lessons('journal'),
      refused({ [GRAPH]: null, ...store('src/**', 'A.'), [`${LESSONS}/index.yaml`]: 'version: 1\nclusters: [\n' }, 'clusters'),
      refused({ [`${LESSONS}/index.yaml`]: 'version: 1\nclusters:\n  - topic: x\n    file: a.md\n    summary: S\n    triggers: {}\n' }, 'expected array, received undefined'),
      refused({ [`${LESSONS}/index.yaml`]: 'version: 1\nclusters:\n  - topic: x\n    file: ../x.md\n    summary: S\n    triggers: { file_globs: [], command_patterns: [], keywords: [k] }\n' }, 'outside .agentsmesh/lessons/: ../x.md'),
      { ...init(), files: { ...store('src/**', 'Second store.'), [HOOKS]: null } }, lessons('query', '--file', 'src/a.ts'),
    ],
  },
  {
    name: 'refused: links to other places, read-only files, a file where a folder belongs',
    files: { ...PROJECT, '../outside/lessons.json': graph({ a: ['Rule A.', 'one', { files: ['src/**'] }] }), 'inside/readme.txt': '' },
    steps: [
      refused({ [LESSONS]: { link: '../../outside' } }, 'outside the project', 'oncebit only writes lessons inside the project'),
      { ...refused({ ...again(LESSONS, { link: 'nowhere' }) }, '"success":false', 'a path that does not exist'), run: ['init', '--lessons', '--json'] },
      refused(again('.agentsmesh', { link: '../outside' }), 'resolves to a path that does not exist, outside the project'),
      { ...init(), files: anew({ [LESSONS]: { link: '../inside' } }), expect: has(`Created ${GRAPH}`) },
      ...[HOOKS, ROOT, SKILL].map((file) => ({ ...refused(anew({ [file]: 'Stop: []\n' }), `EACCES: permission denied, open '<side>/project/${file}'`), mode: { [file]: 0o444 } })),
      ...[HOOKS, ROOT, SKILL].map((file) => refused(anew({ [`${file}/x`]: '' }), 'EISDIR: illegal operation on a directory, read')),
      ...['.agentsmesh', LESSONS, '.agentsmesh/skills', '.agentsmesh/rules'].map((file) => refused(anew({ [file]: 'a file' }), 'project/.agentsmesh')),
      ...['.gitignore', '.gitattributes'].map((file) => refused(anew({ [`${file}/x`]: '' }), `Failed to read <side>/project/${file}: EISDIR`, 'Ensure the file exists and is readable.')),
      ...[LESSONS, '.agentsmesh', '.'].flatMap((folder) => [
        { ...refused(anew({ [LESSONS]: { dir: true } }), 'EACCES: permission denied'), mode: { [folder]: 0o555 } },
        { mode: { [folder]: 0o755 } },
      ]),
    ],
  },
];
