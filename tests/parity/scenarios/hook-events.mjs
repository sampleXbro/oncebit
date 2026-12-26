// The recall hook: what each event does, and what starts a session afresh.
import { CONFIG, GRAPH, bash, edit, gives, graph, hook, lacks, lessons, prompt, says, silent, start, tool } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    commit: ['Run the tests first.', 'git', { commands: ['\\bgit commit\\b'] }],
    migrate: ['Back up before a migration.', 'data', { keywords: ['migration'] }],
    lexical: ['Prefer deterministic snapshots over timestamps in golden output.', 'tests', { files: ['nowhere/x'] }],
    plain: ['Speak simply.', 'style', {}, { scope: 'always' }],
    ask: ['Ask before a push.', 'style', { keywords: ['push'], files: ['src/**'] }, { scope: 'always', createdAt: '2026-02-02' }],
    old: ['Retired.', 'src', { files: ['src/**'], keywords: ['migration'] }, { status: 'deprecated' }],
  }),
};
const src = { file_path: 'src/a.ts' };
const seen = { sh: 'ls ../tmp/agentsmesh-lessons-seen' };
const TASK = 'Write a migration for the orders table';
const query = (options) => lessons('query', '--file', 'src/a.ts', '--session', 'auto', options);
const env = { env: { AGENTSMESH_SESSION_ID: 'env id' } };
const helper = { agent_id: 'helper' };

export default [
  {
    name: 'tool calls, other events and the flags of the command',
    files: seed,
    steps: [
      gives(edit('src/a.ts'), ['tree'], '"hookEventName":"PreToolUse"', 'lessons for src/a.ts — project content', 'Keep modules small.\\n</recalled-lessons>'),
      gives(tool('PostToolUse', 'Edit', src, { session_id: 's2' }), ['tree'], '"hookEventName":"PostToolUse"'),
      gives(tool(undefined, 'Edit', src, { session_id: 's3' }), ['tree'], '"hookEventName":"PostToolUse"'),
      gives(bash('git commit -m x'), ['commit'], 'lessons for git commit -m x — project content'),
      silent(bash('git status')), silent(edit('docs/a.md')),
      ...[null, '', 'Stop', 'preToolUse'].map((event) => silent(tool(event, 'Edit', src, { session_id: 's4' }))),
      silent(hook({ hook_event_name: 'PreToolUse', session_id: 's4' })),
      gives(edit('src/a.ts', { session_id: 's5' }, { args: ['--json'] }), ['tree'], '{"success":true,"command":"lessons","data":{"output":"{'),
      says(edit('src/a.ts', { session_id: 's5' }, { args: ['--json'] }), '{"success":true,"command":"lessons","data":{"output":""}}'),
      gives(edit('src/a.ts', { session_id: 's6' }, { args: ['extra', '--nope', '--session', 'x'] }), ['tree']),
    ],
  },
  {
    name: 'a prompt gets the always-on rules and the rules that fit its words',
    files: seed,
    steps: [
      gives(prompt(TASK), ['ask', 'plain', 'migrate'], '"hookEventName":"UserPromptSubmit"', 'lessons for this task — project content'),
      silent(prompt(TASK)), silent(prompt('Then push it')), gives(edit('src/a.ts'), ['tree']),
      // The words of a rule count too, for a prompt only, and a prompt is neither a command nor a file.
      silent(tool('PreToolUse', 'Write', { file_path: 'x.md', content: 'golden snapshots with timestamps' })),
      gives(prompt('Why do golden snapshots with timestamps change?'), ['lexical']), silent(prompt('git commit the file src/a.ts')),
      gives(prompt('', { user_message: 'a migration', session_id: 's2' }), ['ask', 'plain', 'migrate']),
      gives(prompt('a push', { user_message: 'a migration', session_id: 's3' }), ['ask', 'plain']),
      gives(prompt(['a migration'], { session_id: 's4' }), ['ask', 'plain']), silent(prompt('   ', { session_id: 's4' })),
      gives(prompt('MIGRATION\n\tnow', { session_id: 's4' }), ['migrate']),
      gives(prompt(`${'word '.repeat(9000)}migration`, { session_id: 's5' }), ['ask', 'plain', 'migrate']),
      gives(prompt('a migration', { tool_error: 'failed', session_id: 's6' }), ['ask', 'plain', 'migrate']),
      { files: { [GRAPH]: graph({ tree: ['Keep modules small.', 'src', { files: ['src/**'] }] }) } },
      silent(prompt('a migration', { session_id: 's7' })),
    ],
  },
  {
    name: 'a session start forgets what was shown, a resume does not',
    files: seed,
    steps: [
      gives(edit('src/a.ts'), ['tree']), silent(edit('src/a.ts')),
      ...['startup', 'clear', 'compact', 'odd', undefined].flatMap((source) => [silent(start(source)), gives(edit('src/a.ts'), ['tree'])]),
      silent(start('resume')), silent(edit('src/a.ts')), silent(start('startup', { session_id: 'other' })), silent(edit('src/a.ts')),
      silent(start('startup', { session_id: undefined })), silent(edit('src/a.ts')),
    ],
  },
  {
    name: 'a session start also clears the sets of the command line, not the sub-agents',
    files: { ...seed, [CONFIG]: { telemetry: false } },
    steps: [
      gives(edit('src/a.ts'), ['tree']), gives(edit('src/a.ts', helper), ['tree']), gives(edit('src/a.ts', { session_id: undefined }), ['tree']),
      says(query({}), 'Keep modules small.'), says(query(env), 'Keep modules small.'),
      says(seen, 's1__', 's1_agent-helper__', 'auto-<today>__', 'env_id__', 'hook-notices-auto-<today>__'),
      silent(start('resume', {}, env)), says(seen, 's1__', 'env_id__'), silent(start('compact', {}, env)),
      lacks(says(seen, 's1_agent-helper__', 'hook-notices-auto-<today>__'), 's1__', 'env_id__', '\nauto-<today>__'),
      says(query({}), 'Keep modules small.'), silent(edit('src/a.ts', helper)),
      silent(start('clear', helper)), gives(edit('src/a.ts', helper), ['tree']),
    ],
  },
];
