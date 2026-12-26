// The recall hook shows a rule once per session and agent, and survives every state file.
import { GRAPH, edit, gives, graph, lessons, prompt, says, silent, start } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }], on: ['Speak simply.', 'style', {}, { scope: 'always' }],
    9: ['Nine.', 'src', { files: ['lib/**'] }], 10: ['Ten.', 'src', { files: ['lib/**'] }],
  }),
};
const SEEN = '../tmp/agentsmesh-lessons-seen';
const LOG = { sh: 'tail -n 1 .agentsmesh/lessons/outcome-log.jsonl' };
const sets = { sh: `cat ${SEEN}/*` };
const src = (session_id, extra, options) => edit('src/a.ts', { session_id, ...extra }, options);
const lib = (session_id, extra, options) => edit('lib/a.ts', { session_id, ...extra }, options);
const env = (id) => ({ env: { AGENTSMESH_SESSION_ID: id } });
const CLAUDE = (id) => ({ env: { CLAUDE_CODE_SESSION_ID: id } });
const CODEX = (id) => ({ env: { CODEX_THREAD_ID: id } });
const both = (claude, codex) => ({ env: { CLAUDE_CODE_SESSION_ID: claude, CODEX_THREAD_ID: codex } });
const tmp = (path) => ({ env: { TMPDIR: `{side}/tmp/${path}` } });
const query = (file, session, options) => lessons('query', '--ids', '--file', file, '--session', session, options ?? {});
const helper = (agent_id) => ({ agent_id });
/** Claude Code reads the file before each shell command. Its sandbox gives them a temp folder of their own. */
const begin = (source, file = '{side}/env.sh') => start(source, { session_id: 'c1' }, { env: { CLAUDE_CODE_SESSION_ID: 'c1', CLAUDE_ENV_FILE: file } });
const inShell = { sh: '. ../env.sh; CLAUDE_CODE_SESSION_ID=c1 TMPDIR={side}/box $PROGRAM lessons query --ids --file src/a.ts --session auto 2>&1' };
const marks = { sh: "sed -E 's/=[0-9a-z]{8}$/=<mark>/' ../env.sh" };
/** Replace the content of every set. */
const store = (content) => ({ edit: SEEN.slice(3), change: () => content });
/** Leave a lock behind for session `s1`, dated `when`. */
const lock = (when) => ({ sh: `mkdir $(echo ${SEEN}/s1__*).lock && touch -t ${when} ${SEEN}/*.lock` });

export default [
  {
    name: 'once per session and per sub-agent',
    files: seed,
    steps: [
      gives(src('s1'), ['tree']), silent(src('s1')), gives(src('s2'), ['tree']),
      gives(src('s1', helper('a1')), ['tree']), silent(src('s1', helper('a1'))), gives(src('s1', helper('a2')), ['tree']), silent(src('s1', helper(''))),
      gives(prompt('hi', helper('a1')), ['on']), gives(prompt('hi'), ['on']), silent(prompt('hi')),
      // The file name of a set keeps only plain letters and 200 characters, so these ids share one.
      gives(src('s 1/ü😀'), ['tree']), silent(src('s_1____')), gives(src(`${'x'.repeat(200)}one`), ['tree']), silent(src(`${'x'.repeat(200)}two`)),
      gives(src(' s9 '), ['tree']), says(LOG, '"session":" s9 "'), silent(src('s9')),
    ],
  },
  {
    name: 'no session id, and the one from the environment',
    files: seed,
    steps: [
      gives(src(undefined), ['tree']), gives(src(5), ['tree']), gives(src('', {}, env('  ')), ['tree']),
      gives(src(undefined, {}, env('e1')), ['tree']), silent(src(undefined, {}, env('e1'))), silent(src('  ', {}, env('e1'))),
      gives(src('s1', {}, env('e1')), ['tree']), gives(src(undefined, helper('a1'), env('e2')), ['tree']),
      // A blank id uses the set of the environment, and the log keeps the blanks.
      gives(lib('  ', {}, env('e1')), ['10', '9']), says(LOG, '"session":"  "'),
      says({ sh: `ls ${SEEN}` }, 'hook-notices-auto-<today>__', 'hook-notices-e2__', 'e1__', 'e2__', 's1__'),
    ],
  },
  {
    name: 'one set for the hook and the command line',
    files: seed,
    steps: [
      gives(src('s1'), ['tree']), says(query('src/a.ts', 's1'), 'no new matches'), says(query('lib/a.ts', 's1'), '[10]', '[9]'), silent(lib('s1')),
      says(lessons('query', '--ids', '--always', '--session', 's1'), '[on]'), silent(prompt('hi')),
      // A timed set stays timed, whoever writes to it.
      says(query('src/a.ts', 'auto', env('e1')), '[tree]'), silent(src(undefined, {}, env('e1'))), gives(lib(undefined, {}, env('e1')), ['10', '9']),
      says({ sh: `cat ${SEEN}/e1__*` }, '{"v":2,"lastAt":<now+0m>,"seen":{"9":<now+0m>,"10":<now+0m>,"tree":<now+0m>}}'),
      says(query('lib/a.ts', 'auto', env('e1')), 'no new matches'),
    ],
  },
  {
    name: 'each agent session has its own set for the command line',
    files: seed,
    steps: [
      ...[CLAUDE('c1'), CLAUDE('c2'), CODEX('x1'), both('c1', 'x1'), CLAUDE(' ')].flatMap((options) => [
        says(query('src/a.ts', 'auto', options), '[tree]'), says(query('src/a.ts', 'auto', options), 'no new matches'),
      ]),
      says({ sh: `ls ${SEEN}` }, 'auto-<today>__', 'auto-c1__', 'auto-c1_x1__', 'auto-c2__', 'auto-x1__'),
      // The hook keeps a set of its own: a sub-agent's shell has the id of its parent.
      gives(src('c1', {}, CLAUDE('c1')), ['tree']),
      silent(start('compact', { session_id: 'c1' })), says(query('src/a.ts', 'auto', CLAUDE('c1')), '[tree]'),
      says(query('src/a.ts', 'auto', CLAUDE('c2')), 'no new matches'), says(query('src/a.ts', 'auto', both('c1', 'x1')), 'no new matches'),
      silent(start('startup', { session_id: 'x1' }, both('c1', 'x1'))), says(query('src/a.ts', 'auto', both('c1', 'x1')), '[tree]'),
      silent(start('resume', { session_id: 'c2' }, CLAUDE('c2'))), says(query('src/a.ts', 'auto', CLAUDE('c2')), 'no new matches'),
      says(query('src/a.ts', 'auto', { env: { AGENTSMESH_SESSION_ID: 'mine', CLAUDE_CODE_SESSION_ID: 'c2' } }), '[tree]'),
    ],
  },
  {
    name: 'each context of a session has its own set for the shell',
    files: { ...seed, '../env.sh': 'export OTHER=1\n', '../box/keep': '' },
    steps: [
      silent(begin('startup')), says(marks, 'export OTHER=1\n\nexport AGENTSMESH_LESSONS_CONTEXT=<mark>\n'), says(inShell, '[tree]'), says(inShell, 'no new matches'),
      silent(begin('resume')), says(inShell, 'no new matches'), silent(begin('compact')), says(inShell, '[tree]'), says(inShell, 'no new matches'),
      silent(begin('clear')), says(marks, `OTHER=1\n${'\nexport AGENTSMESH_LESSONS_CONTEXT=<mark>\n'.repeat(3)}`), says(inShell, '[tree]'),
      // No mark without the file, for another event, or outside a lessons project.
      silent(begin('startup', '{side}/missing/env.sh')), silent(begin('startup', '')), silent(edit('none.md', { session_id: 'c1' }, { env: { CLAUDE_ENV_FILE: '{side}/env.sh' } })),
      { ...begin('startup'), cwd: '../home' }, says({ sh: 'grep -c CONTEXT ../env.sh' }, '3'),
      // Another tool, and an agent that was started from a Claude Code shell, leave the file alone.
      ...[{}, { CLAUDE_CODE_SESSION_ID: 'outer' }, { CLAUDE_CODE_SESSION_ID: '' }].map((env) => silent(start('compact', { session_id: 'c1' }, { env: { ...env, CLAUDE_ENV_FILE: '{side}/env.sh' } }))),
      silent(start('compact', {}, { env: { CLAUDE_CODE_SESSION_ID: 'c1', CLAUDE_ENV_FILE: '{side}/env.sh' } })), says({ sh: 'grep -c CONTEXT ../env.sh' }, '3'),
      // A resumed context whose mark is gone, a last line without its end, and no file yet.
      { sh: "printf 'export OTHER=1' > ../env.sh" }, silent(begin('resume')), says(marks, 'OTHER=1\nexport AGENTSMESH_LESSONS_CONTEXT=<mark>\n'), says(inShell, '[tree]'),
      { sh: 'rm ../env.sh' }, silent(begin('resume')), says(marks, '\nexport AGENTSMESH_LESSONS_CONTEXT=<mark>\n'), silent(begin('compact', '{side}/box')),
    ],
  },
  {
    name: 'sets that are old, odd or broken',
    files: seed,
    // AgentsMesh leaves its temporary file behind when a folder is in the way.
    ignoreFiles: ['.tmp'],
    steps: [
      gives(src('s1'), ['tree']), store('{"v":2,"lastAt":1,"seen":{"tree":1,"9":"x"}}'), silent(src('s1')), gives(lib('s1'), ['10', '9']),
      says(sets, '{"v":2,"lastAt":<now+0m>,"seen":{"9":<now+0m>,"10":<now+0m>,"tree":1,'),
      ...['not json', '\uFEFF["tree"]', '{"seen":null}', '[["tree"],{"tree":1},null]'].flatMap((content) => [store(content), gives(src('s1'), ['tree'])]),
      says(sets, '["tree","__notice-version-checked__"]'),
      store('{"seen":["tree"]}'), gives(src('s1'), ['tree']), says(sets, '{"v":2,'),
      store('[5,"tree",null,"tree"]'), silent(src('s1')), says(sets, '["tree","__notice-version-checked__"]'),
      { mode: { [SEEN]: 0o555 } }, gives(lib('s1'), ['10', '9']), { mode: { [SEEN]: 0o755 } }, gives(lib('s1'), ['10', '9']),
      { sh: `f=$(echo ${SEEN}/s1__*); rm "$f"; mkdir "$f"` }, gives(src('s1'), ['tree']), gives(src('s1'), ['tree']),
      gives(lib('s1', {}, tmp('new/deep/')), ['10', '9']), silent(lib('s1', {}, tmp('new/deep'))),
    ],
  },
  {
    name: 'locks another recall left behind',
    files: seed,
    steps: [
      gives(src('s1'), ['tree']), lock('202601010000'), gives(prompt('hi'), ['on']),
      says({ sh: `ls ${SEEN}/*; cat ${SEEN}/*` }, 's1__<root>.json\n["tree","__notice-version-checked__","on"]'),
      // Dated in the future it never counts as left behind: the hook waits two seconds and writes anyway.
      lock('209901010000'), gives(lib('s1'), ['10', '9']), says({ sh: `ls ${SEEN}/*; cat ${SEEN}/*.json` }, '.lock', '"on","10","9"]'),
    ],
  },
];
