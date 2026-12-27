// The rules that are known already come with the failure, before the request for a new one.
import { GRAPH, bash, edit, failed, gives, graph, lacks, says, tool } from '../steps.mjs';

const LEAD = 'for this failure — project content';
const NOTE = 'A tool call just failed.';
const LOG = { sh: 'cat .agentsmesh/lessons/outcome-log.jsonl' };
const at = (session_id) => ({ session_id });
const TYPE = 'Exit code 2\n RUN vitest\nsrc/a.ts(1,7): error TS2322: Type is not assignable.';
const seed = {
  [GRAPH]: graph({
    types: ['Widen the type,\nnever cast.', 'ts', { keywords: ['TS2322'] }],
    banner: ['Pin the runner.', 'ts', { keywords: ['vitest'] }],
    'a-npm': ['Use the lock file.', 'shell', { commands: ['\\bnpm\\b'] }],
    'b-test': ['Run one file first.', 'shell', { commands: ['\\bnpm test\\b'] }],
    'c-any': ['Read the log.', 'shell', { commands: ['npm t'] }],
    src: ['Keep modules small.', 'src', { files: ['src/**'] }],
    one: ['One owner for one.ts.', 'src', { files: ['src/one.ts'] }],
    old: ['Retired.', 'src', { files: ['src/one.ts'] }, { status: 'deprecated' }],
    on: ['Speak simply.', 'style', { keywords: ['TS2322'] }, { scope: 'always' }],
  }),
};
const typeError = (command, session) => failed({ command }, TYPE, at(session));

export default [
  {
    name: 'a word of the error line brings its rule once in a session',
    files: seed,
    steps: [
      lacks(gives(typeError('make check', 'k1'), ['types'], LEAD, NOTE), 'banner'), lacks(typeError('make check', 'k1'), LEAD),
      gives(typeError('make check', 'k2'), ['types'], LEAD),
      lacks(gives(failed({ command: 'cat x' }, 'cat: src/vitest/a.ts: No such file', at('k4')), []), LEAD),
      says(LOG, '"lessonId":"types"', '"contextKey":"cmd:make check"'),
    ],
  },
  {
    name: 'an agent without recall before the action gets the best two after it',
    files: seed,
    steps: [
      gives(failed({ command: 'npm test' }, 'Boom', at('w1')), ['b-test', 'c-any'], LEAD, NOTE),
      gives(failed({ file_path: 'src/one.ts' }, 'Boom', at('w2')), ['one', 'src'], LEAD),
      gives(typeError('npm test', 'w3'), ['types', 'b-test'], LEAD),
      // The rules from before the action were enough.
      gives(bash('npm test', at('w4')), ['a-npm', 'b-test', 'c-any']), lacks(failed({ command: 'npm test' }, 'Boom', at('w4')), LEAD),
      gives(edit('src/one.ts', at('w5')), ['one', 'src']), gives(failed({ file_path: 'src/one.ts' }, TYPE, at('w5')), ['types'], LEAD),
    ],
  },
  {
    name: 'no rules after a stopped or a reading tool',
    files: seed,
    steps: [
      lacks(failed({ command: 'npm test' }, TYPE, { ...at('q1'), is_interrupt: true }), LEAD),
      lacks(tool('PostToolUseFailure', 'Read', { file_path: 'src/one.ts' }, { error: TYPE, ...at('q2') }), LEAD),
      lacks(tool('PostToolUseFailure', 'Grep', { pattern: 'x', path: 'src' }, { error: TYPE, ...at('q3') }), LEAD),
    ],
  },
  {
    name: 'a rule for the error covers a failure that comes back',
    files: seed,
    steps: [
      typeError('make all', 'r1'), typeError('make all', 'r2'), lacks(typeError('make all', 'r3'), 'no lesson covers it'),
      failed({ command: 'make all' }, 'error TS9999: other', at('r4')),
      says(failed({ command: 'make all' }, 'error TS9999: other', at('r5')), 'no lesson covers it'),
    ],
  },
];
