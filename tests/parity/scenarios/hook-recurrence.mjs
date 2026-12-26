// Failures that come back: a stronger note when no rule covers them, a warning before the next try when one does.
import { CONFIG, GRAPH, bash, edit, failed, gives, graph, lacks, says, silent, start, tool } from '../steps.mjs';

const LOG = '.agentsmesh/lessons/outcome-log.jsonl';
const NOTE = 'A tool call just failed.';
const off = { env: { AGENTSMESH_LESSONS_OUTCOME_LOG: '0' } };
const at = (hours) => new Date(Date.now() - hours * 3_600_000).toISOString();
const row = (contextKey, fields) => JSON.stringify({ kind: 'failure', contextKey, ...fields });
/** Failures of one action in the outcome log, by their age in hours. */
const rows = (contextKey, errorClass, ...hours) => hours.map((h) => row(contextKey, { ts: at(h), errorClass })).join('\n');
const again = (count, error) => [
  `"This action has failed ${count}× in the last 24 hours and no lesson covers it — capture the rule now so recall can prevent the next repeat:`,
  `: The recurring error: «${error}».\\n  oncebit lessons add`,
];
const warning = (count) =>
  `RECURRENT FAILURE: this action has failed ${count}× in the last 24 hours with the same error and a captured lesson covers it — ` +
  'apply the rule before retrying:';
const warnings = (files, count) =>
  `RECURRENT FAILURE: ${files} of the files in this change have failed up to ${count}× in the last 24 hours with the same error and ` +
  'captured lessons cover them — apply the rules before retrying:';
const patchOf = (...files) => ({ patch: files.map((f) => `*** Update File: ${f}.ts`).join('\n') });
const patch = (...files) => tool('PreToolUse', 'apply_patch', patchOf(...files));

/** A rule that was shown three times before the action failed again: it scores 0. */
const missed = (lessonId, contextKey) => [
  ...[5, 4, 3].map((m) => JSON.stringify({ kind: 'delivered', contextKey, lessonId, ts: at(1 + m / 60), session: 's9' })),
  row(contextKey, { errorClass: 'boom', ts: at(1), session: 's9' }),
];

const s2 = { session_id: 's2' };
const s3 = { session_id: 's3' };
const none = { session_id: undefined };
const test = (error, extra, options) => failed({ command: 'npm test' }, error, extra, options);
const build = { command: 'make build' };
const seed = {
  [GRAPH]: graph({
    'c-all': ['Keep modules small.', 'src', { files: ['src/**'] }],
    'a-one': ['Rule for one.', 'src', { files: ['src/one.ts'] }],
    'b-one': ['Second rule\nfor one.', 'src', { files: ['src/one.ts', 'src/two.ts'] }],
    build: ['Clean before a build.', 'shell', { commands: ['make build'] }],
    on: ['Speak simply.', 'style', { files: ['docs/**'] }, { scope: 'always' }],
  }),
};

export default [
  {
    name: 'the second failure with the same error',
    files: seed,
    steps: [
      says(test('Exit code 1\nBroken 1'), NOTE), says(test('Exit code 1\nBroken 22'), ...again(2, 'broken …')), silent(test('Broken 3')),
      says(test('Broken 4', s2), ...again(4, 'broken …')), says(test('Other', s2), NOTE),
      silent(start('clear')), says(test('Broken 5'), ...again(5, 'broken …')),
      says(test('Broken 6', none), ...again(6, 'broken …')), says(test('Broken 7', none), ...again(7, 'broken …')),
      // A rule that covers the action needs no second one; an always-on rule covers nothing.
      says(failed(build, 'Boom', s3), NOTE), silent(failed(build, 'Boom', s3)), silent(failed({ file_path: 'docs/a.md' }, 'Boom', s3)),
      says(failed({ file_path: 'docs/a.md' }, 'Boom', s3), ...again(2, 'boom'), "--trigger-file 'docs/a.md'"),
    ],
  },
  {
    name: 'only failures of the last day count, and only good rows',
    files: {
      ...seed,
      [LOG]: [
        rows('cmd:npm test', 'old', 30, 25), rows('cmd:npm test', 'boom', 24.2, 23.8, 1), rows('cmd:npm run', 'boom', 1, 1),
        rows('file:src/a.ts', 'boom', 25, 26), 'not json', '{"ts":1}', '[]', row('cmd:npm test', { ts: 'soon', errorClass: 'boom' }),
        row('cmd:npm test', { ts: at(1) }), row('cmd:npm test', { ts: at(1), kind: 'delivered', lessonId: 'build' }),
      ].join('\n'),
    },
    steps: [
      says(test('boom'), ...again(3, 'boom')), silent(bash('npm test')), says(test('OLD', s2), NOTE), silent(test('old', s2, off)),
      gives(edit('src/a.ts'), ['c-all'], '"Recalled'),
      { files: { [CONFIG]: { outcomeLog: false } } }, says(test('boom', s3), NOTE), says({ sh: `grep -c '"s3"' ${LOG}; true` }, '0'),
    ],
  },
  {
    name: 'the warning before a covered action that keeps failing',
    files: {
      ...seed,
      [LOG]: [
        rows('file:src/one.ts', 'boom', 3, 2, 1), rows('cmd:make build', 'boom', 2, 1), rows('file:src/mixed.ts', 'boom', 3, 2),
        rows('file:src/mixed.ts', 'other', 1), rows('file:docs/a.md', 'boom', 2, 1), rows('file:lib/a.ts', 'boom', 2, 1),
      ].join('\n'),
    },
    steps: [
      gives(edit('src/one.ts'), ['a-one', 'b-one', 'c-all'], `"${warning(3)}\\n<recalled-lessons>\\n- [a-one]`,
        '- [b-one] Second rule for one.\\n</recalled-lessons>\\n\\nRecalled oncebit lessons for src/one.ts — '),
      silent(edit('src/one.ts')), gives(edit('src/two.ts', s2), ['b-one', 'c-all'], '"Recalled'),
      // A rule the session has seen already is shown again, but only by the warning.
      lacks(gives(edit('src/one.ts', s2), ['a-one', 'b-one'], warning(3)), 'Recalled'),
      gives(tool('PostToolUse', 'Edit', { file_path: 'src/one.ts' }, s3), ['a-one', 'b-one', 'c-all'], '"Recalled'),
      gives(edit('src/one.ts', s3), ['a-one', 'b-one'], warning(3)),
      gives(bash('CI=1 make build -j2'), ['build'], warning(2)), silent(bash('make build')),
      gives(bash('make build', { agent_id: 'a1' }), ['build'], warning(2)),
      gives(bash('make build', none), ['build'], warning(2)), gives(bash('make build', none), ['build'], warning(2)),
      gives(edit('src/mixed.ts', { session_id: 's4' }), ['c-all'], '"Recalled'), silent(edit('docs/a.md')), silent(edit('lib/a.ts')),
      silent(start('compact')), gives(bash('make build', {}, off), ['build'], warning(2)), says({ sh: `grep -c delivered ${LOG}` }, '17'),
    ],
  },
  {
    name: 'the warning names the best rules, not the first ones',
    files: {
      [GRAPH]: graph({
        // The ranker likes the topic that most rules share. Here that puts the exact rule last.
        ...Object.fromEntries([...'abcdef'].map((id) => [`${id}-all`, [`For all files ${id}.`, 't', { files: ['**/*.ts'] }]])),
        'm-folder': ['For the folder.', 't', { files: ['pay/**'] }], 'z-exact': ['For this file.', 'pay', { files: ['pay/a.ts'] }],
      }),
      [LOG]: rows('file:pay/a.ts', 'boom', 2, 1),
    },
    steps: [
      gives(edit('pay/a.ts'), ['z-exact', 'm-folder', 'a-all', 'b-all', 'c-all', 'd-all', 'e-all'], `"${warning(2)}\\n<recalled-lessons>\\n- [z-exact] For this file.\\n- [m-folder]`),
      // Without a session the rules below the warning are others too.
      gives(edit('pay/a.ts', none), ['z-exact', 'm-folder', 'a-all', 'b-all', 'c-all', 'd-all', 'e-all'], warning(2)),
    ],
  },
  {
    name: 'the warning repeats a rule that was shown and not applied',
    files: {
      [GRAPH]: graph(Object.fromEntries([...'abc'].map((id) => [id, [`Rule ${id}.`, 't', { files: ['pay/**'] }]]))),
      [LOG]: [rows('file:pay/a.ts', 'boom', 2), ...missed('a', 'file:pay/a.ts')].join('\n'),
    },
    steps: [
      gives(edit('pay/a.ts'), ['a', 'b', 'c'], `"${warning(2)}\\n<recalled-lessons>\\n- [a] Rule a.\\n- [b]`),
      // The recall itself still puts it last.
      gives(edit('pay/b.ts', s2), ['b', 'c', 'a'], '"Recalled'),
    ],
  },
  {
    name: 'an exact path of many rules beats a broad glob of one rule, but a shared glob does not',
    files: {
      [GRAPH]: graph({
        ...Object.fromEntries([...'def'].map((id) => [id, [`Shared ${id}.`, 't', { files: ['lib/api/*.ts'] }]])), own: ['Own glob.', 't', { files: ['lib/**/get*'] }],
        a: ['For the folder.', 't', { files: ['pay/**'] }], b: ['For all files.', 't', { files: ['**/*.ts'] }],
        ...Object.fromEntries([...'xyz'].map((id) => [id, [`Exact ${id}.`, 't', { files: ['pay/a.ts'] }]])),
      }),
      [LOG]: [rows('file:pay/a.ts', 'boom', 2, 1), rows('file:lib/api/get.ts', 'boom', 2, 1)].join('\n'),
    },
    steps: [
      says(edit('pay/a.ts'), `"${warning(2)}\\n<recalled-lessons>\\n- [x] Exact x.\\n- [y] Exact y.\\n</recalled-lessons>`),
      says(edit('lib/api/get.ts'), `"${warning(2)}\\n<recalled-lessons>\\n- [own] Own glob.\\n- [d] Shared d.\\n</recalled-lessons>`),
    ],
  },
  {
    name: 'rules for a file with brackets, and a keyword that matches a command',
    files: {
      [GRAPH]: graph({
        app: ['For the app.', 't', { files: ['app/**'] }], page: ['For all pages.', 't', { files: ['**/page.tsx'] }], one: ['Own keyword.', 't', { keywords: ['git commit'] }],
        ...Object.fromEntries([...'xyz'].map((id) => [id, [`Exact ${id}.`, 't', { files: ['app/[id]/page.tsx'], commands: ['git'] }]])),
      }),
      [LOG]: [rows('file:app/[id]/page.tsx', 'boom', 2, 1), rows('cmd:git commit', 'boom', 2, 1)].join('\n'),
    },
    steps: [edit('app/[id]/page.tsx'), edit('./app/[id]/page.tsx', s2), bash('git commit -m x', s3)].map((step) =>
      says(step, `"${warning(2)}\\n<recalled-lessons>\\n- [x] Exact x.\\n- [y] Exact y.\\n</recalled-lessons>`)),
  },
  {
    name: 'the pattern that fixes most of a command, although its id is the last',
    files: {
      [GRAPH]: graph(Object.fromEntries([['a', '^git'], ['b', 'git|npm'], ['c', '.*'], ['z', '^git commit -m']].map(([id, pattern]) => [id, ['Check it first.', 't', { commands: [pattern] }]]))),
      [LOG]: rows('cmd:git commit', 'boom', 2, 1),
    },
    steps: [says(bash('git commit -m x'), `"${warning(2)}\\n<recalled-lessons>\\n- [z] Check it first.\\n- [a] Check`)],
  },
  {
    name: 'every file of a large patch is checked for failures',
    files: {
      [GRAPH]: graph({ last: ['For the last one.', 't', { files: ['z/last.ts'] }] }),
      [LOG]: rows('file:z/last.ts', 'boom', 2, 1),
    },
    steps: [
      lacks(gives(patch(...[...'abcdefgh'].map((d) => `${d}/x`), 'z/last'), ['last'], `"${warning(2)}`), 'Recalled'),
      silent(tool('PostToolUse', 'apply_patch', patchOf(...[...'abcdefgh'].map((d) => `${d}/x`), 'z/last'), s2)),
    ],
  },
  {
    name: 'a failed patch counts for the file that its error names',
    files: seed,
    steps: [
      ...['no match in {root}/src/two.ts:\nsee src/one.ts', 'src/two.ts: no match', 'bad patch in ./src/two.tsx'].map((error) => tool('PostToolUseFailure', 'apply_patch', patchOf('src/two', 'src/one'), { error })),
      says({ sh: `grep -o 'file:[^"]*' ${LOG}` }, 'file:src/two.ts\nfile:src/two.ts\nfile:src/one.ts'),
    ],
  },
  {
    name: 'a token of a command or an error is not kept',
    files: seed,
    steps: [
      says(failed({ command: `echo ghp_${'x'.repeat(36)} | gh auth login` }, `Exit code 1\nbad token sk-ant-${'x'.repeat(24)} DB_PASSWORD=hunter`), "--trigger-cmd '\\\\becho\\\\b'"),
      lacks(says({ sh: `cat ${LOG}` }, '"cmd:echo"', '"bad token … db_password=…"'), 'xxxx', 'hunter'),
      lacks(says(failed({ command: `GH_TOKEN= hf_${'x'.repeat(34)} gh pr list` }, 'Exit code 127\nnot found', s2), "--trigger-cmd '<regex matching the command>'"), 'xxxx'),
    ],
  },
  {
    name: 'one warning for a patch, with room for the other rules',
    files: {
      [GRAPH]: graph(Object.fromEntries([...'abcdefgh'].flatMap((f) =>
        [0, 1, 2].map((i) => [`${f}${i}`, [`Rule ${f}${i} ${'word '.repeat(f < 'c' ? 1 : 390)}end.`, 't', { files: [`${f}.ts`] }]])))),
      [LOG]: [...[...'bcdefgh'].map((f) => rows(`file:${f}.ts`, 'boom', 2, 1)), rows('file:a.ts', 'boom', 4, 3, 2, 1)].join('\n'),
      '.agentsmesh/.lock': 'lib_version: 9.0.0\n',
    },
    steps: [
      // The warning comes first, then the notices, then the other rules. The files are taken by path.
      gives(patch('b', 'none', 'a'), ['a0', 'a1', 'b0', 'b1', 'a2', 'b2'], `"${warnings(2, 4)}\\n<rec`,
        '</recalled-lessons>\\n\\noncebit lessons: the installed oncebit', 'Upgrade oncebit.\\n\\nRecalled oncebit lessons for a.ts, b.ts, none.ts — '),
      gives(patch('a', 'c'), ['c0', 'c1', 'c2'], warning(2)), silent(patch('a', 'c')),
      // The warning keeps to half of the largest answer: the rules of the last file wait for the next call.
      gives(patch('d', 'e', 'f', 'g', 'h'), ['d0', 'd1', 'e0', 'e1', 'f0', 'f1', 'g0', 'g1', 'd2', 'e2', 'f2', 'g2', 'h0'], warnings(4, 2)),
      gives(patch('d', 'e', 'f', 'g', 'h'), ['h0', 'h1', 'h2'], warning(2)),
    ],
  },
];
