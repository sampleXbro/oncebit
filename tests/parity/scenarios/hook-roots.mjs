// Which project the recall hook works for: the one of the touched file, else the one of the folder it starts from.
import { CONFIG, GRAPH, bash, edit, failed, gives, git, graph, lacks, prompt, says, silent, start, tool } from '../steps.mjs';

const root = graph({
  root: ['Rule of the project.', 'a', { files: ['src/**', 'packages/**', 'wt/**'], commands: ['npm'] }],
  on: ['Speak simply.', 'style', {}, { scope: 'always' }],
});
const inner = (id) => graph({ [id]: [`Rule of ${id}.`, 'a', { files: ['src/**', 'deep/**'], commands: ['npm'] }] });
const seed = {
  [GRAPH]: root, [`packages/a/${GRAPH}`]: inner('pkg'), 'packages/a/src/x.ts': '',
  // A package with other settings and no lessons, and one with nothing but an empty lessons config.
  'packages/b/.agentsmesh/rules/_root.md': '', [`packages/c/${CONFIG}`]: {},
};
/** The end of a step: its session, the `cwd` in the payload and the options. */
const at = (session_id, cwd, options) => [{ session_id, cwd }, options];
const env = (values) => ({ env: values });
const claude = (dir) => env({ CLAUDE_PROJECT_DIR: dir });
const npm = { command: 'npm test' };
const NOTE = 'A tool call just failed.';
const nothing = (cwd) => [silent(edit('src/a.ts', ...at('n1', cwd))), silent(failed(npm, 'boom', ...at('n1', cwd)))];
const patch = (...files) => `*** Begin Patch\n${files.map((f) => `*** Update File: ${f}\n+x\n`).join('')}*** End Patch`;

export default [
  {
    name: 'a package with lessons of its own',
    files: seed,
    steps: [
      gives(edit('packages/a/src/x.ts'), ['pkg'], 'lessons for src/x.ts —'),
      gives(edit('packages/b/src/x.ts'), ['root'], 'lessons for packages/b/src/x.ts —'),
      // The empty config makes package c a lessons project, which hides the rules above it.
      silent(edit('packages/c/src/x.ts')),
      says(failed({ file_path: 'packages/c/src/x.ts' }, 'boom'), "--file 'src/x.ts'"),
      says({ sh: 'cat packages/c/.agentsmesh/lessons/outcome-log.jsonl' }, '"contextKey":"file:src/x.ts"'),
      gives(edit('packages\\a\\src\\x.ts', ...at('s2')), ['pkg'], 'lessons for src/x.ts —'),
      gives(bash('npm test', ...at('s3')), ['root']), gives(bash('npm test', ...at('s3', '{root}/packages/a')), ['pkg']),
      gives(edit('../../src/x.ts', ...at('s4', 'packages/a')), ['root'], 'lessons for src/x.ts —'),
      gives(tool('PreToolUse', 'NotebookEdit', { notebook_path: '{root}/packages/a/src/x.ts' }, ...at('s5', '{side}/home')), ['pkg'],
        'lessons for src/x.ts —'),
      // The first file by path decides, wherever it stands in the patch.
      ...[['s6', 'packages/a/src/x.ts', 'src/y.ts'], ['s7', 'src/y.ts', 'packages/a/src/x.ts']].map(([session, ...files]) =>
        gives(tool('PreToolUse', 'apply_patch', { command: patch(...files) }, ...at(session)), ['pkg'], 'lessons for src/x.ts, ../../src/y.ts —')),
      // Its own files come first, so eight others do not push them out, and a failure is logged for one of them.
      gives(tool('PreToolUse', 'apply_patch', { command: patch(...Array.from({ length: 9 }, (_, i) => `src/y${i}.ts`), 'packages/a/src/x.ts') }, ...at('s8')), ['pkg'], 'lessons for src/x.ts, ../../src/y0.ts,'),
      says(tool('PostToolUseFailure', 'apply_patch', { command: patch('src/y.ts', 'packages/a/src/z.ts') }, { ...at('s9')[0], error: 'bad patch' }), "--file 'src/z.ts'"),
      // Files of a project inside this one do not push out its own. In an error the path decides, not the name.
      gives(tool('PreToolUse', 'apply_patch', { command: patch('a.md', ...Array.from({ length: 8 }, (_, i) => `packages/a/${i}.ts`), 'src/y.ts') }, ...at('s10')), ['root'], 'lessons for a.md, src/y.ts, packages/a/0.ts,'),
      ...[['x.ts: bad', '../../x.ts'], ['bad {root}/x.ts', '../../x.ts'], ['bad {root}/packages/a/x.ts', 'x.ts']].map(([error, file], i) =>
        says(tool('PostToolUseFailure', 'apply_patch', { command: patch('packages/a/x.ts', 'x.ts') }, { ...at(`f${i}`)[0], error }), file.startsWith('..') ? "--file '<glob>'" : `--file '${file}'`)),
      says({ sh: 'grep -c "file:../../x.ts" packages/a/.agentsmesh/lessons/outcome-log.jsonl' }, '2'),
      silent(prompt('hi', ...at('s1', 'packages/a'))), gives(prompt('hi'), ['on']),
      silent(start('compact', ...at('s1', '{root}/packages/a/src'))), gives(edit('packages/a/src/x.ts'), ['pkg']),
      silent(edit('packages/b/src/x.ts')),
    ],
  },
  {
    name: 'a patch with files outside every project',
    files: { [`packages/a/${GRAPH}`]: inner('pkg') },
    steps: [
      ...['README.md', '.changeset/fix.md', 'zz.md', '/etc/hosts'].map((other, i) =>
        gives(tool('PreToolUse', 'apply_patch', { command: patch(other, 'packages/a/src/x.ts') }, ...at(`s${i}`)), ['pkg'], 'lessons for src/x.ts, ../../')),
      silent(tool('PreToolUse', 'apply_patch', { command: patch('README.md', 'packages/b/x.ts') }, ...at('s9'))),
      says(tool('PostToolUseFailure', 'apply_patch', { command: patch('README.md', 'packages/a/src/x.ts') }, { ...at('s9')[0], error: 'bad' }), "--file 'src/x.ts'"),
    ],
  },
  {
    name: 'where the start folder comes from',
    files: { ...seed, '../tmp/link': { link: '{root}' } },
    steps: [
      gives(edit('x.ts', ...at('s1', undefined, { cwd: 'packages/a/src' })), ['pkg'], 'lessons for src/x.ts —'),
      gives(edit('src/x.ts', ...at('s2', undefined, claude('{root}/packages/a'))), ['pkg']),
      gives(edit('src/x.ts', ...at('s3', '{root}', claude('{root}/packages/a'))), ['root']),
      gives(edit('src/x.ts', ...at('s4', '', claude('packages/a'))), ['pkg']),
      gives(edit('src/x.ts', ...at('s5', 5, claude(''))), ['root']),
      gives(edit('x.ts', ...at('s6', '{root}/packages/a/deep/gone')), ['pkg'], 'lessons for deep/gone/x.ts —'),
      // A linked folder is a project of its own name, with its own set.
      gives(edit('src/x.ts', ...at('s7')), ['root']),
      gives(edit('src/x.ts', ...at('s7', '{side}/tmp/link')), ['root'], 'lessons for src/x.ts —'),
      silent(edit('{side}/tmp/link/src/x.ts', ...at('s7'))),
      // Both names in one patch are one project, and an error can name a file by either, or from the start folder.
      gives(tool('PreToolUse', 'apply_patch', { command: patch('src/b.ts', '{side}/tmp/link/src/a.ts', '{root}/src/c.ts', '../o.ts') }, ...at('s8')), ['root'],
        'lessons for src/a.ts, src/b.ts, src/c.ts, ../'),
      ...[
        ['{side}/tmp/link/packages/b', ['x.ts', '../../x.ts'], 'bad {root}/x.ts', 'x.ts'],
        ['{root}/packages/b', ['x.ts', '../../x.ts'], 'bad {side}/tmp/link/packages/b/x.ts', 'packages/b/x.ts'],
        ['{root}/packages/b', ['{root}/packages/b/x.ts', '{root}/x.ts'], 'bad x.ts', 'packages/b/x.ts'],
        ['{root}/packages/b', ['{root}/packages/b/x.ts', '{root}/x.ts'], 'bad ../../x.ts', 'x.ts'],
      ].map(([cwd, files, error, file], i) =>
        says(tool('PostToolUseFailure', 'apply_patch', { command: patch(...files) }, { ...at(`f${i}`, cwd)[0], error }), `--file '${file}'`)),
    ],
  },
  {
    name: 'checkouts, the home folder and places without lessons',
    files: {
      [GRAPH]: root, 'wt/.git': 'gitdir: elsewhere\n', 'wt/src/a.ts': '', 'app/agentsmesh.yaml': '',
      'sub/.git/HEAD': 'x', [`sub/${GRAPH}`]: inner('sub'),
      [`../home/${GRAPH}`]: inner('home'), [`../home/work/${GRAPH}`]: inner('work'), '../homelink': { link: '{side}/home' },
      // We look further when a named folder does not exist, so this one does.
      '../home/other/keep': '',
    },
    steps: [
      ...nothing('wt/src'), gives(edit('wt/src/a.ts'), ['root'], 'lessons for wt/src/a.ts —'),
      gives(edit('a.ts', ...at('s2', 'sub/src/deep')), ['sub']), gives(bash('npm test', ...at('s3', 'app')), ['root']),
      // Lessons in the home folder itself count for nothing, unless nobody knows where home is.
      ...nothing('{side}/home'), silent(prompt('hi', ...at('n1', '{side}/home'))),
      silent(edit('src/a.ts', ...at('s4', '{side}/home/other'))), gives(edit('src/a.ts', ...at('s4', '{side}/home/work')), ['work']),
      silent(edit('src/a.ts', ...at('s5', '{side}/home', env({ HOME: '{side}/homelink' })))),
      gives(edit('src/a.ts', ...at('s5', '{side}/home', env({ HOME: '' }))), ['home']),
      silent(edit('src/a.ts', ...at('s6', '{root}', env({ HOME: '{root}' })))),
      { files: { '.agentsmesh': null } }, ...nothing('{root}'), silent(edit('src/a.ts', ...at('n1', 'app'))), silent(prompt('hi')),
      lacks(says({ sh: 'find . -type f' }, 'wt/src/a.ts'), './.agentsmesh', 'wt/.agentsmesh', 'app/.agentsmesh'),
    ],
  },
  {
    name: 'a config without a graph, the old store and a store outside the project',
    files: { [CONFIG]: {}, 'src/a.ts': '' },
    steps: [
      silent(edit('src/a.ts')), says(failed(npm, 'boom'), NOTE),
      // The old store stays as it is: only the commands for people take it over.
      { files: Object.fromEntries(['index.yaml', 'journal.md', 'topics/a.md'].map((f) => [`.agentsmesh/lessons/${f}`, '# Old\n'])) },
      silent(edit('src/a.ts')), silent(prompt('hi')),
      lacks(says({ sh: 'ls -R .agentsmesh' }, 'index.yaml', 'journal.md', 'a.md', 'outcome-log.jsonl'), 'lessons.json'),
      { files: { [CONFIG]: null } }, ...nothing('{root}'),
      // Through this link the rules can be read, and nothing is written.
      { files: { '.agentsmesh': null, [`../home/store/${GRAPH.slice(12)}`]: root } },
      { files: { '.agentsmesh': { link: '{side}/home/store' } } },
      gives(edit('src/a.ts', ...at('s2')), ['root']), says(failed(npm, 'boom', ...at('s2')), NOTE),
      lacks(says({ sh: 'ls -R ../home/store' }, 'lessons.json'), 'outcome-log'),
    ],
  },
  {
    name: 'only the logs change in the project',
    files: { [GRAPH]: root, [CONFIG]: { telemetry: true }, 'src/a.ts': '', '.agentsmesh/.lock': 'lib_version: 0.44.0\n' },
    steps: [
      git('init', '-q'), git('add', '-A'), git('commit', '-qm', 'start'),
      silent(start('startup')), gives(prompt('npm'), ['on']), gives(edit('src/a.ts'), ['root']), says(failed(npm, 'boom'), NOTE),
      silent(bash('git add -A')), silent(tool('PostToolUse', 'Edit', { file_path: 'src/a.ts' })),
      says(git('status', '--porcelain', '-uall'), '?? .agentsmesh/lessons/outcome-log.jsonl\n?? .agentsmesh/lessons/recall-log.jsonl\n'),
    ],
  },
];
