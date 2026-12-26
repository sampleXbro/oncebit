// The notices of the recall hook: a graph nobody can read, and a program that is older than the project.
import { GRAPH, bash, edit, failed, gives, graph, hook, lacks, prompt, says, silent, start } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    on: ['Speak simply.', 'style', {}, { scope: 'always' }],
  }),
};
const OFF = 'so lesson recall is off.';
const CORRUPT = `oncebit lessons: ${GRAPH} is unreadable (corrupt), ${OFF} Run \`oncebit lessons validate\`.`;
const CONFLICT = `${GRAPH} has an unresolved merge conflict, ${OFF} Resolve it, then run \`oncebit lessons validate\`.`;
const newer = (version) =>
  `${GRAPH} is schema version ${version}, newer than this oncebit can read, ${OFF} Upgrade oncebit.`;
const older = (version) =>
  `oncebit lessons: the installed oncebit (0.44.0) is older than the one this project was generated with (${version}), ` +
  'so lesson recall may be incomplete. Upgrade oncebit.';

const LOCK = '.agentsmesh/.lock';
/** A lock as AgentsMesh writes it; `version` is YAML text. */
const lock = (version) =>
  '# Auto-generated. DO NOT EDIT MANUALLY.\n# Tracks the state of all config files for team conflict resolution.\n\n' +
  `generated_at: 2026-01-02T03:04:05.000Z\ngenerated_by: some one\nlib_version: ${version}\n` +
  'checksums:\n  rules/_root.md: sha256:00ff\n  "skills/a b/SKILL.md": sha256:01\nextends: {}\npacks: {}\n' +
  'outputs:\n  .claude/CLAUDE.md: sha256:02\n  "@odd: name": sha256:03\nstale_targets: []\n';

const src = (session_id, extra) => edit('src/a.ts', { session_id, ...extra });
/** An edit in a session of its own, after this file got this content. */
const after = (name, content, session) => ({ ...src(session), files: { [name]: content } });
const named = (notice) => (step) => says(step, notice);
const unnamed = (step) => lacks(gives(step, ['tree']), 'older');
/** One such step per text, in the sessions `id` + number. */
const each = (id, name, texts, check) => texts.map((text, i) => check(after(name, text, `${id}${i}`)));
const env = { AGENTSMESH_SESSION_ID: 'e1' };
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
      says({ ...src('dir'), files: { '.agentsmesh/lessons': null, [GRAPH]: { dir: true } } }, CORRUPT),
    ],
  },
  {
    name: 'a program that is older than the project says so once per session',
    files: { ...seed, [LOCK]: lock('0.45.0') },
    steps: [
      gives(src('s1'), ['tree'], `"additionalContext":"${older('0.45.0')}\\n\\nRecalled oncebit lessons for src/a.ts`),
      lacks(gives(prompt('hi'), ['on']), 'older'), gives(prompt('hi', { session_id: 's2' }), ['on'], older('0.45.0')),
      says(bash('git status', { session_id: 's3' }), `"additionalContext":"${older('0.45.0')}"}}`),
      says(after(GRAPH, '{', 's4'), `"additionalContext":"${CORRUPT}\\n\\n${older('0.45.0')}"}}`), silent(src('s4')),
      // The version is looked at once: what changes later in a session is not seen.
      lacks({ ...src('s5'), files: { ...seed, [LOCK]: lock('0.44.0') } }, 'older'),
      silent({ ...bash('ls', { session_id: 's5' }), files: { [LOCK]: lock('9.0.0') } }),
    ],
  },
  {
    name: 'which versions and locks count',
    files: seed,
    steps: [
      ...Object.entries({
        '0.44.1': '0.44.1', 'v1.0.0': 'v1.0.0', '" 1.0.0 "': ' 1.0.0 ', '0.45.0-beta.1': '0.45.0-beta.1', '[1.0.0]': '1.0.0',
        '99999999999999999999.0.0 # huge': '99999999999999999999.0.0',
      }).flatMap(([yaml, shown], i) => each(`older${i}-`, LOCK, [lock(yaml)], named(older(shown)))),
      ...each('fine', LOCK, ['0.44.0+meta', '0.44.0-rc.1', '0.9.0', '1.0', '1.2.3.4', ''].map(lock), unnamed),
      ...each('form', LOCK, [`\uFEFF${lock('1.0.0')}`.replaceAll('\n', '\r\n'), '{"lib_version": "1.0.0"}'], named(older('1.0.0'))),
      ...each('unread', LOCK, [
        '- lib_version: 1.0.0\n', 'lib_version: 1.0.0\nlib_version: 1.0.0\n', 'lib_version: 1.0.0\nbad: [\n',
        `<<<<<<< HEAD\n${lock('1.0.0')}=======\n${lock('2.0.0')}>>>>>>> theirs\n`,
      ], unnamed),
      unnamed({ ...src('folder'), files: { [LOCK]: null, [`${LOCK}/a`]: 'x' } }),
    ],
  },
  {
    name: 'a project that depends on the agentsmesh package',
    files: { ...seed, [GRAPH]: '{' },
    steps: ['devDependencies', 'peerDependencies'].map((field) => ({
      ...says(after('package.json', { [field]: { agentsmesh: '^0.44.0' } }, field), OFF),
      // Our program is always started from PATH, the other one through npx.
      view: (text) => text.replace('`npx --no --offline oncebit lessons', '`oncebit lessons'),
    })),
  },
];
