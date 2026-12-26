// What the recall hook says and records when a tool call failed.
import { GRAPH, failed, gives, graph, lacks, says, silent, start, tool } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({ tree: ['Keep modules small.', 'src', { files: ['src/**'] }], on: ['Speak simply.', 'style', {}, { scope: 'always' }] }),
};
const LOG = { sh: 'cat .agentsmesh/lessons/outcome-log.jsonl' };
const NOTE =
  'A tool call just failed. If this surfaced a reusable rule (a wrong assumption, a non-obvious fix, a regression, or repeated friction), ' +
  'capture it now — otherwise continue:\\n  oncebit lessons add';
const SURFACE =
  "Trigger where it will RECUR: for general/library behavior use the file-CLASS (a '**/.../*Name*.ts'-style glob), not just this one file";
const file = { file_path: 'src/a.ts' };
let calls = 0;
const fresh = () => ({ session_id: `t${(calls += 1)}` });
/** A failed command in a session of its own. */
const ran = (command) => failed({ command }, 'Boom', fresh());
const broke = (name, input, error = 'Boom') => tool('PostToolUseFailure', name, input, { error, ...fresh() });
/** A command that `event` reports with these fields. */
const answer = (fields, event = 'PostToolUse') => tool(event, 'Bash', { command: 'npm test' }, fields);
const response = (tool_response, event) => answer({ tool_response }, event);

export default [
  {
    name: 'one note per session with a ready trigger',
    files: seed,
    steps: [
      says(failed(file, 'Boom'), '"hookEventName":"PostToolUseFailure"', NOTE, `"<imperative rule>\\" --topic <id> --trigger-file 'src/a.ts'\\n  New topic: --topic <new-id> --new-topic --topic-summary \\"<text>\\"\\n`,
        SURFACE, 'Rule shape: cite the symptom, and say why the obvious fix is wrong.'),
      silent(failed({ file_path: 'src/b.ts' }, 'Boom')), silent(start('compact')),
      says(failed({ file_path: '{root}/src/b.ts' }, 'Boom'), "--trigger-file 'src/b.ts'"), says(failed(file, 'Boom', { agent_id: 'a1' }), NOTE),
      ...[
        ['npm test -- x', '\\\\bnpm test\\\\b'], ['git -C app commit -m x', '\\\\bgit\\\\b.*\\\\bcommit\\\\b'],
        ['cd app && A=1 sudo -u me ./run.sh', '\\\\brun\\\\.sh\\\\b'], ['cd app', '<regex matching the command>'], ["it's", '<regex matching the command>'],
      ].map(([command, pattern]) => lacks(says(ran(command), NOTE, `--trigger-cmd '${pattern}'`), SURFACE, '--trigger-file')),
      // No ready trigger for a file outside the project or a name the shell or the terminal could read in another way.
      ...['/etc/hosts', "src/it's.ts", 'src/x\n$(touch y).ts', 'src/a\u200Bb.ts'].map((file_path) =>
        says(broke('Edit', { file_path }), "--trigger-file '<glob>'")),
      says(broke('Task', { description: 'x' }), "--trigger-file '<glob>'"), says(broke(undefined, undefined), NOTE),
      says(broke('apply_patch', { patch: '*** Update File: src/p.ts\n*** Update File: src/q.ts' }), "--trigger-file 'src/p.ts'"),
      lacks(says(LOG, '"contextKey":"file:src/p.ts","errorClass":"boom"', '"contextKey":"cmd:"', '"contextKey":"cmd:git commit"', '"cmd:it\'s"', '/etc/hosts"'),
        'src/q.ts', '"none"'),
    ],
  },
  {
    name: 'no session id, a stopped tool and tools that only read',
    files: seed,
    steps: [
      says(failed(file, 'Boom', { session_id: undefined }), NOTE), says(failed(file, 'Boom', { session_id: undefined }), NOTE),
      says(failed({ file_path: 'src/stop.ts' }, 'Stopped', { is_interrupt: true, ...fresh() }), "--trigger-file 'src/stop.ts'"),
      says(failed({ file_path: 'src/go.ts' }, 'Stopped', { is_interrupt: 'true', ...fresh() }), NOTE),
      ...['Read', 'GREP', 'google_web_search'].map((name) =>
        says(broke(name, { file_path: 'src/read.ts', command: 'cat x' }), "--trigger-file '<glob>'", SURFACE)),
      says(broke('ReadAll', { file_path: 'src/all.ts' }), "--trigger-file 'src/all.ts'"),
      lacks(says(LOG, 'src/go.ts', 'src/all.ts'), 'src/stop.ts', 'src/read.ts', 'cmd:cat'),
    ],
  },
  {
    name: 'where the error text comes from and what is kept of it',
    files: seed,
    steps: [
      // Not one of these is a failure: an answer that only looks like one, or a failed answer without a text.
      ...[{ stdout: 'Error: x', stderr: 'warn', exit_code: 0, is_error: false }, 'Error: x', { is_error: true, stderr: ' ' }]
        .map((text) => silent(response(text))),
      silent(answer({ tool_response: null, tool_error: '  ', error: { message: 'x' } })),
      gives(tool('PostToolUse', 'Edit', file, { tool_response: { is_error: true } }), ['tree']),
      says(response({ is_error: true, error: 'no', stderr: 'Exit code 1\n\n> pkg@1.0.0 test\n----\nError: Cannot find module "./a/b.js" at 12:7' }),
        '"hookEventName":"PostToolUse"', NOTE),
      ...[
        { isError: true, message: '\u001b[31mFAIL\u001b[39m  src/x.test.ts\t(3 tests)', stdout: 'no' },
        { resultType: 'failure', stdout: 'fatal: bad object 758947d, 75894e, decade 0xDEADBEEF' }, { exit_code: 2, stderr: '', error: 'Exit code 127' },
        { exitCode: -1, errorMessage: 'exit code 3\r\n12\r\n> x\r\nDatei „Ä“ FEHLT\u2028hier\r\n' }, { error: 'Long '.repeat(40) },
      ].map((text) => silent(response(text))),
      silent(answer({ tool_error: 'First', error: 'Second', tool_response: { stderr: 'Third' } })), silent(answer({ tool_error: '', error: 'Second' })),
      silent(response('Plain text', 'PostToolUseFailure')), silent(response(['no text'], 'PostToolUseFailure')),
      says(answer({ error: 'Early', ...fresh() }, 'PreToolUse'), '"hookEventName":"PreToolUse"', NOTE),
      says(answer({ error: 'Odd event', ...fresh() }, 42), '"hookEventName":"PostToolUseFailure"', NOTE),
      says(LOG, '"errorClass":"error: cannot find module … at …:…"', '"fail … (… tests)"', '"fatal: bad object …, …e, decade …"', '"exit code …"',
        '"datei „ä“ fehlt hier"', `"${'long '.repeat(24)}"`, '"first"', '"second"', '"plain text"', '"contextKey":"cmd:npm test","session":"s1"',
        '"early"', '"odd event"'),
    ],
  },
];
