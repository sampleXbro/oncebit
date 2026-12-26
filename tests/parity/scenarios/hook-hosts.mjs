// The recall hook speaks each agent host's own field names, output form and exit code.
import { GRAPH, gives, graph, hook, lacks, says, silent } from '../steps.mjs';

const seed = {
  'src/a.ts': '',
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    migrate: ['Back up before a migration.', 'data', { keywords: ['migration'] }],
    plain: ['Speak simply.', 'style', {}, { scope: 'always' }],
  }),
};
const log = { sh: 'cat .agentsmesh/lessons/outcome-log.jsonl' };
/** Started outside the project: the payload has to name it. */
const send = (payload, options) => hook(payload, { cwd: '..', ...options });
const exits = (code, step) => ({
  ...step,
  expect: (out, status) => {
    step.expect?.(out, status);
    if (status !== code) throw new Error(`exit code ${status}, not ${code}`);
  },
});

const TIME = '2026-09-22T10:00:00Z';
const gemini = (event, more) =>
  send({ session_id: 'g1', transcript_path: '/t.json', cwd: '{root}', hook_event_name: event, timestamp: TIME, ...more });
const cursor = (event, more) =>
  send({
    conversation_id: 'c1', generation_id: 'g', model: 'm', hook_event_name: event, workspace_roots: ['{root}', '/other'],
    user_email: null, transcript_path: null, ...more,
  });
const copilot = (more, options) => send({ sessionId: 'p1', timestamp: 1_704_614_400_000, cwd: '{root}', ...more }, options);
const vscode = (event, more) => send({ hook_event_name: event, session_id: 'v1', timestamp: TIME, cwd: '{root}', ...more });

const test = { command: 'npm test' };
/** A failed tool call as Cursor and as Copilot CLI report it, each in a session of its own. */
const lost = (conversation_id, tool_name, tool_input, more) =>
  cursor('postToolUseFailure', { conversation_id, tool_name, tool_input, ...more });
const broke = (sessionId, toolName, toolArgs, error, options) => copilot({ sessionId, toolName, toolArgs, error }, options);
const NOTE = 'A tool call just failed.';
const TASK = 'a migration';

export default [
  {
    name: 'Gemini CLI',
    files: seed,
    steps: [
      silent(gemini('SessionStart', { source: 'startup' })),
      gives(gemini('BeforeAgent', { prompt: TASK }), ['plain', 'migrate'], '{"hookSpecificOutput":{"hookEventName":"BeforeAgent","additionalContext":"Recalled'),
      silent(gemini('BeforeAgent', { prompt: TASK })), silent(gemini('SessionStart', { source: 'clear' })),
      gives(gemini('BeforeAgent', { prompt: 'hello' }), ['plain']),
      silent(gemini('BeforeTool', { tool_name: 'write_file', tool_input: { file_path: 'src/a.ts' } })),
      silent(gemini('AfterTool', { tool_name: 'write_file', tool_input: { file_path: 'src/a.ts' }, tool_response: { llmContent: 'ok' } })),
      says(gemini('AfterTool', { tool_name: 'replace', tool_input: { file_path: '{root}/src/a.ts' }, tool_response: { error: 'No match' } }),
        '"hookEventName":"AfterTool"', "--trigger-file 'src/a.ts'"),
    ],
  },
  {
    name: 'Cursor',
    files: seed,
    steps: [
      gives(cursor('sessionStart', { session_id: 'c0' }), ['plain'], '{"additional_context":"Recalled'),
      gives(cursor('sessionStart', { session_id: 'c0', source: 'resume' }), ['plain']),
      says(lost('c1', 'Shell', test, { error_message: 'Timed out after 30s', failure_type: 'timeout' }),
        `{"additional_context":"${NOTE}`, "--trigger-cmd '\\\\bnpm test\\\\b'"),
      says(lost('c1', 'Shell', test, { error_message: 'Timed out after 40s', failure_type: 'timeout' }), 'failed 2×', '«timed out after …s»'),
      says(lost('c2', 'Shell', { command: 'npm run lint' }, { error_message: 'Denied', failure_type: 'permission_denied' }), NOTE),
      says(lost('c3', 'Write', '{"path":"{root}/src/a.ts"}', { error: 'Own text', error_message: 'Not this' }), "--trigger-file 'src/a.ts'"),
      says(lost('c4', 'Read', { path: 'src/a.ts' }, { error_message: 'No such file' }), "--trigger-file '<glob>'"),
      says(lost('c5', 'Write', { path: 'src/b.ts' }, { error: null, error_message: 'Lost' }), "--trigger-file 'src/b.ts'"),
      lacks(says(log, 'cmd:npm test', '"errorClass":"own text"', '"session":"c5"'), 'cmd:npm run lint', 'not this', 'no such file', 'lost'),
      silent(cursor('sessionStart', { workspace_roots: [] })), silent(cursor('sessionStart', { cwd: '/' })),
      gives(cursor('sessionStart', { workspace_roots: null, cwd: '{root}/src' }), ['plain']),
      says(cursor('postToolUse', { tool_input: { file_path: 'src/a.ts' }, cwd: '{root}', session_id: 'c6', tool_error: 'x' }),
        '{"hookSpecificOutput":{"hookEventName":"postToolUse"'),
    ],
  },
  {
    name: 'Copilot CLI',
    files: seed,
    steps: [
      gives(copilot({ source: 'new', initialPrompt: TASK }), ['plain', 'migrate'], '{"additionalContext":"Recalled'),
      silent(copilot({ source: 'resume', initialPrompt: TASK })),
      silent(send({ hook_event_name: 'UserPromptSubmit', session_id: 'p1', cwd: '{root}', prompt: TASK })),
      gives(copilot({ source: 'startup' }), ['plain']), silent(copilot({ source: 5 })), silent(copilot({ source: 'new', sessionId: 5 })),
      silent(copilot({ toolName: 'edit', toolArgs: '{"path":"src/a.ts"}' })),
      exits(2, says(broke('p1', 'bash', test, 'Exit code 1\nBroken'), `{"additionalContext":"${NOTE}`, '--trigger-cmd')),
      exits(2, says(broke('p1', 'bash', test, 'Exit code 1\nBroken'), 'failed 2×', '«broken»')),
      silent(broke('p1', 'bash', test, 'Exit code 1\nBroken')),
      exits(2, says(broke('p2', 'edit', '{"path":"{root}/src/a.ts"}', 'old_str not found'), "--trigger-file 'src/a.ts'")),
      exits(2, says(broke('p3', 'edit', { path: 'src/no.ts', file_path: 'src/yes.ts' }, 'x', { args: ['--json'] }), '"success":false', 'src/yes.ts')),
      ...['{broken', ['src/a.ts']].map((args, i) => exits(2, says(broke(`q${i}`, 'edit', args, 'x'), "--trigger-file '<glob>'"))),
      exits(2, says(broke('p4', 'view', { path: 'src/a.ts' }, ''), "--trigger-file '<glob>'")),
      silent(broke('p5', 'bash', test, { message: 'Broken' })),
      lacks(says(log, '"errorClass":"broken"', 'file:src/yes.ts'), '"q0"', '"p4"', '"p5"'),
    ],
  },
  {
    name: 'Copilot in VS Code, and a Claude payload with a stray field',
    files: seed,
    steps: [
      gives(vscode('SessionStart', { source: 'new', initial_prompt: TASK }), ['plain', 'migrate'], '{"hookSpecificOutput":{"hookEventName":"SessionStart"'),
      silent(vscode('SessionStart', { source: 'resume', initial_prompt: TASK })), gives(vscode('SessionStart', { source: 'new' }), ['plain']),
      // An initial prompt or a time and no transcript mean VS Code, else it is Claude Code, which wants nothing at a start.
      gives(vscode('SessionStart', { timestamp: undefined, transcript_path: '/t', initial_prompt: null }), ['plain']),
      silent(vscode('SessionStart', { transcript_path: '/t' })), silent(vscode('SessionStart', { transcript_path: null })),
      silent(vscode('SessionStart', { timestamp: 1_704_614_400_000 })),
      gives(vscode('PreToolUse', { tool_name: 'replace_string_in_file', tool_input: { file_path: 'src/a.ts' } }), ['tree']),
      silent(vscode('PreToolUse', { session_id: 'v2', tool_name: 'create_file', tool_input: { filePath: 'src/a.ts' } })),
      says(vscode('PostToolUseFailure', { tool_name: 'run_in_terminal', tool_input: test, error: 'Broken' }), '"hookEventName":"PostToolUseFailure"'),
      silent(send({ hook_event_name: 'SessionStart', sessionId: 'x', source: 'startup', session_id: 'v3', cwd: '{root}' })),
      gives(send({ hook_event_name: 'UserPromptSubmit', sessionId: 'x', source: 'new', session_id: 'v3', cwd: '{root}', prompt: 'hi' }), ['plain'],
        '{"hookSpecificOutput":{"hookEventName":"UserPromptSubmit"'),
    ],
  },
];
