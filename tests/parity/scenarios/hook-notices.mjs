// The notice of the recall hook about a graph that nobody can read.
import { GRAPH, bash, edit, failed, gives, graph, hook, lacks, prompt, says, silent, start } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    on: ['Speak simply.', 'style', {}, { scope: 'always' }],
  }),
};
const OFF = 'so lesson recall is off.';
const CORRUPT = `oncebit: ${GRAPH} is unreadable (corrupt), ${OFF} Run \`oncebit validate\`.`;
const CONFLICT = `${GRAPH} has an unresolved merge conflict, ${OFF} Resolve it, then run \`oncebit validate\`.`;
const newer = (version) =>
  `${GRAPH} is schema version ${version}, newer than this oncebit can read, ${OFF} Upgrade oncebit.`;
const src = (session_id, extra) => edit('src/a.ts', { session_id, ...extra });
/** An edit in a session of its own, after this file got this content. */
const after = (name, content, session) => ({ ...src(session), files: { [name]: content } });
const named = (notice) => (step) => says(step, notice);
/** One such step per text, in the sessions `id` + number. */
const each = (id, name, texts, check) => texts.map((text, i) => check(after(name, text, `${id}${i}`)));
const env = { ONCEBIT_SESSION_ID: 'e1' };
const MARKED = '<<<<<<< HEAD\n{"version":2}\n=======\n{"version":2}\n>>>>>>> theirs\n';

export default [
  {
    name: 'a graph that cannot be read is named once per session',
    files: { ...seed, [GRAPH]: '{ not json' },
    steps: [
      says(src('s1'), `"hookEventName":"PreToolUse","additionalContext":"${CORRUPT}"}}`),
      silent(src('s1')), silent(prompt('hi')), says(src('s1', { agent_id: 'a1' }), CORRUPT),
      says(prompt('hi', { session_id: 's2' }), '"hookEventName":"UserPromptSubmit"', CORRUPT),
      says(bash('git status', { session_id: 's4' }), CORRUPT),
      // A failure has its own note and leaves the notice to the next call.
      lacks(says(failed({ command: 'npm test' }, 'boom', { session_id: 's6' }), 'A tool call just failed.'), OFF),
      says(src('s6'), CORRUPT), silent(start('compact')), says(src('s1'), CORRUPT),
      // Without a session id it comes once a day, or once per id in the environment.
      says(src(undefined), CORRUPT), silent(src(undefined)), says({ ...src(undefined), env }, CORRUPT),
      gives({ ...src('s1'), files: seed }, ['tree']), silent({ ...src('s1'), files: { [GRAPH]: '{' } }),
    ],
  },
  {
    name: 'broken, conflicted and newer graphs, and hosts that start without a prompt',
    files: seed,
    steps: [
      ...each('corrupt', GRAPH, [
        '', 'null', '{"version":"3","lessons":{},"topics":{},"triggers":{}}', MARKED.replaceAll(/^/gm, ' '),
        '{"version":2,"lessons":{"a":{}},"topics":{},"triggers":{}}',
      ], named(CORRUPT)),
      ...each('conflict', GRAPH, [MARKED, MARKED.replaceAll('\n', '\r\n'), '{\n>>>>>>> theirs\n'], named(CONFLICT)),
      says(after(GRAPH, '{"version":2.5}', 'n1'), newer('2.5')), says(after(GRAPH, '{"version":1e21}', 'n2'), newer('1e+21')),
      says(hook({ conversation_id: 'c1', session_id: 'c1', hook_event_name: 'sessionStart', workspace_roots: ['{root}'] }), newer('1e+21')),
      says(hook({ sessionId: 'c2', cwd: '{root}', source: 'new' }), newer('1e+21')),
      silent(hook({ sessionId: 'c2', cwd: '{root}', source: 'resume' })),
      says({ sh: `chmod 0 ${GRAPH}; echo '{"session_id":"u","tool_input":{"command":"ls"}}' | $PROGRAM lessons hook; chmod 644 ${GRAPH}` }, CORRUPT),
      says({ ...src('dir'), files: { '.oncebit': null, [GRAPH]: { dir: true } } }, CORRUPT),
    ],
  },
];
