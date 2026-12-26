// The recall hook reads what a tool call touches: files, commands, written text and patches.
import { GRAPH, gives, graph, lacks, silent, tool } from '../steps.mjs';

const seed = {
  'src/a.ts': '', 'my docs/café.md': '', '../elsewhere/a.ts': '', link: { link: 'src' },
  [GRAPH]: graph({
    a: ['Rule for a.', 'src', { files: ['src/a.ts'] }],
    b: ['Rule for b.', 'src', { files: ['src/b.ts'] }],
    all: ['Rule for the pack.', 'src', { files: ['pack/*'] }],
    redos: ['Guard every regex.', 'text', { keywords: ['redos'] }],
    secret: ['Never log a secret.', 'text', { keywords: ['secret'] }],
    test: ['Run one test file.', 'shell', { commands: ['\\bnpm test\\b'] }],
    patch: ['Not for patch text.', 'shell', { commands: ['Patch|Update'] }],
    book: ['Clear the output.', 'nb', { files: ['**/*.ipynb'] }],
    docs: ['Sort the menu.', 'docs', { files: ['my docs/café.md'] }],
  }),
};
let calls = 0;
/** Each call in a session of its own, so that nothing is held back. */
const use = (name, input) => tool('PreToolUse', name, input, { session_id: `t${(calls += 1)}` });
const edit = (file_path, more) => use('Edit', { file_path, ...more });
const write = (content, more) => use('Write', { file_path: 'x.ts', content, ...more });
const patch = (input) => use('apply_patch', input);
const update = (file) => `*** Update File: ${file}`;
const body = (...lines) => ['*** Begin Patch', ...lines, '*** End Patch'].join('\n');
const words = (count) => Array.from({ length: count }, (_, i) => `word${i}`).join(' ');

export default [
  {
    name: 'edit, write, multi-edit, notebook, read, shell and unknown tools',
    files: seed,
    steps: [
      gives(edit('src/a.ts', { old_string: 'secret', new_string: 'avoid redos' }), ['a', 'redos'], 'lessons for src/a.ts — '),
      gives(write('a Secret,\nand REDOS'), ['secret', 'redos'], 'lessons for x.ts — '),
      gives(write('redos', { new_string: 'secret' }), ['secret', 'redos']),
      gives(use('MultiEdit', {
        file_path: 'x.ts', edits: [{ old_string: 'secret', new_string: 'redos' }, null, 'secret', { new_string: 5 }, { content: 'secret' }],
      }), ['redos']),
      silent(use('MultiEdit', { file_path: 'x.ts', edits: { new_string: 'redos' } })),
      gives(use('NotebookEdit', { notebook_path: 'n/a.ipynb', new_source: 'redos' }), ['book'], 'lessons for n/a.ipynb — '),
      gives(use('Read', { file_path: 'src/a.ts' }), ['a']), silent(use('Grep', { pattern: 'redos', path: 'src/a.ts' })),
      gives(use('mcp__shell__run', { command: 'npm test -- a' }), ['test'], 'lessons for npm test -- a — '),
      gives(use(undefined, { file_path: 'src/a.ts', command: 'npm test' }), ['a', 'test'], 'lessons for src/a.ts — '),
      gives(use('Bash', { command: 'cat secret.txt', description: 'redos' }), ['secret']),
      gives(use('Bash', { command: 'npm test', content: 'redos' }), ['test', 'redos'], 'lessons for npm test — '),
      gives(edit('secretKey/RedosGuard.ts'), ['redos', 'secret']),
      // The first 120 different words count, without the common and the one-letter ones.
      gives(write(`the and x ${words(119)} word0 word1 redos`), ['redos']), silent(write(`${words(120)} redos`)),
    ],
  },
  {
    name: 'odd tool inputs and every spelling of a path',
    files: seed,
    steps: [
      ...[null, { path: 'src/a.ts' }, { file_path: ['src/a.ts'] }, { command: '' }, { command: ['npm test'] }].map((input) => silent(use('Edit', input))),
      gives(edit(7, { notebook_path: 'src/a.ts', command: null, content: 5, new_string: ['redos'] }), ['a']),
      gives(edit('', { notebook_path: 'src/a.ts', command: 5 }), ['a']),
      ...['{root}/src/a.ts', './docs/../src//a.ts', 'src\\a.ts', '{root}\\src\\a.ts', '../project/src/a.ts'].map((path) =>
        gives(edit(path), ['a'], 'lessons for src/a.ts — ')),
      ...['link/a.ts', '{side}/elsewhere/a.ts', 'SRC/A.TS', '{root}', 'C:\\x\\src\\a.ts'].map((path) => silent(edit(path))),
      gives(edit('my docs/cafe\u0301.md'), ['docs']), gives(edit(' src/a.ts ', { notebook_path: 'src/a.ts', content: 'redos' }), ['redos']),
    ],
  },
  {
    name: 'patches name their files and are not commands',
    files: seed,
    steps: [
      gives(patch({ command: body(update('src/a.ts'), '@@', '-secret', '+avoid redos', ' secret', '+++ secret', '*** Add File: src/b.ts', '+x') }),
        ['a', 'b', 'redos'], 'lessons for src/a.ts, src/b.ts — '),
      gives(patch({ patch: '*** Delete File: src/b.ts', command: body(update('src/a.ts')), input: body(update('src/a.ts')) }), ['b']),
      gives(patch({ input: body(update('docs/a.md'), '*** Move to: src/a.ts') }), ['a'], 'lessons for docs/a.md, src/a.ts — '),
      gives(edit('src/b.ts', { command: body(update('src/a.ts')) }), ['a']),
      gives(use('Bash', { command: `apply_patch <<'E'\n${body(update('src/a.ts'))}\nE` }), ['a']),
      gives(use('Bash', { command: update('src/a.ts') }), ['patch']),
      gives(use('shell', { command: ` *** Begin Patch\n${update('src/a.ts')}` }), ['patch']),
      // A text that names no file is no patch: the next field counts, then the command.
      gives(patch({ patch: 'nothing', command: 'npm test' }), ['test']),
      gives(patch({ patch: 5, command: body('+redos'), input: body(update('src/a.ts')) }), ['a']), silent(patch({ patch: body('+redos') })),
      gives(use('Edit', { patch: `*** Begin Patch  \r\n${update('src/a.ts')} \r\n+redos\r\n${update('src/a.ts')}\r\n` }), ['a', 'redos'],
        'lessons for src/a.ts — '),
      gives(patch({ patch: body(` ${update('src/a.ts')}`, '***Update File: src/a.ts', '*** Rename File: src/a.ts', update('my docs/café.md')) }), ['docs']),
      gives(patch({ patch: body(update('{root}/src/a.ts'), update('../elsewhere/a.ts')) }), ['a'], 'lessons for src/a.ts, ../elsewhere/a.ts — '),
      // Eight files at most, and without a session a rule for all of them is still given once.
      lacks(gives(tool('PreToolUse', 'apply_patch', { patch: body(...Array.from({ length: 8 }, (_, i) => update(`pack/${i}`)), update('src/a.ts')) },
        { session_id: undefined }), ['all'], 'pack/7 — '), 'src/a.ts'),
    ],
  },
];
