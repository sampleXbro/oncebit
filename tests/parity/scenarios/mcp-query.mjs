// lessons_query: arguments and their aliases, limits, what a session has seen already, settings.
import { CONFIG, GRAPH, answers, call, edit, graph, has, lessons, mcp, told } from '../steps.mjs';

const REPO = { '.git': { dir: true }, 'src/a.ts': '', 'src/build/x.ts': '' };
const SMALL = graph({
  build: ['Build with the release flag.', 'build', { files: ['src/build/**'], commands: ['\\bnpm run build\\b'], keywords: ['release build'] }],
  lint: ['Run the linter first.', 'style', { files: ['src/**/*.ts'], keywords: ['linter'] }, { evidence: ['commit:1', 'x'], rationale: 'It is fast.' }],
  commit: ['Write short commit messages.', 'git', { commands: ['\\bgit commit\\b'] }],
  words: ['Write plain words.', 'style', {}, { scope: 'always' }],
  tests: ['Test before you push.', 'git', { files: ['src/**'] }, { scope: 'always' }],
  old: ['Old rule.', 'build', { files: ['src/**'] }, { status: 'deprecated' }],
  next: ['Replaced rule.', 'build', { files: ['src/**'] }, { status: 'superseded', supersededBy: 'lint' }],
});
const rows = (length, row) => Array.from({ length }, (_, i) => row(i));
/** Ask without the memory of the session, so that each call stands for itself. */
const fresh = (args) => call('query', { no_dedup: true, ...args });
const MINE = { env: { AGENTSMESH_SESSION_ID: 'mine' } };
const again = call('query', { file: 'src/a.ts' });
/** Let what the sessions have seen look so many minutes older. */
const later = (minutes) => ({
  step: { edit: 'tmp/agentsmesh-lessons-seen', change: (text) => text.replace(/\b\d{13}\b/g, (ms) => String(ms - minutes * 60_000)) },
});

export default [
  {
    name: 'arguments, aliases and limits',
    files: { ...REPO, [GRAPH]: SMALL },
    steps: [
      mcp([
        fresh({ file: 'src/a.ts' }), fresh({ file: 'src/build/x.ts' }), fresh({ command: 'npm run build' }), fresh({ cmd: 'npm run build' }),
        fresh({ command: 'git commit -m x', cmd: 'npm run build' }),
        fresh({ keyword: 'fix the release build' }), fresh({ keyword: 'LINTER' }),
        fresh({ file: 'src/build/x.ts', command: 'git commit', keyword: 'linter' }), fresh({ file: 'readme.md' }),
        fresh({ file: '' }), fresh({ command: '' }), fresh({ keyword: '' }), fresh({ keyword: 'the of and' }), fresh({ file: '{root}/src/a.ts' }),
        fresh({ file: './src/a.ts' }), fresh({ file: 'src\\build\\x.ts' }), fresh({ file: '/etc/hosts' }),
        fresh({ file: 'src/build/x.ts', verbose: true }), fresh({ file: 'src/a.ts', verbose: false }), fresh({ always: true }),
        fresh({ always: true, verbose: true }), fresh({ always: true, file: 'src/build/x.ts', verbose: true, limit: 1 }),
        fresh({ file: 'src/build/x.ts', limit: 1 }), fresh({ file: 'src/build/x.ts', limit: 2 ** 53 - 1 }),
        fresh({ file: 'src/build/x.ts', max_tokens: 1 }), fresh({ file: 'src/build/x.ts', max_tokens: 8 }),
        fresh({ file: 'src/build/x.ts', 'max-tokens': 8 }),
        fresh({ file: 'src/build/x.ts', max_tokens: 1000, 'max-tokens': 1 }), fresh({ always: true, max_tokens: 1 }),
        fresh({ always: true, file: 'src/a.ts', max_tokens: 1, limit: 1 }),
      ], {
        expect: told(
          '{"lessons":[{"id":"build","rule":"Build with the release flag."},{"id":"lint","rule":"Run the linter first."}],"totalMatches":2}',
          '"score":', 'keyword-only recall misses',
        ),
      }),
      mcp([fresh({ file: 'a.ts' }), fresh({ file: 'src/a.ts' }), fresh({ file: '../src/a.ts' })], { cwd: 'src' }),
    ],
  },
  {
    name: 'a session sees each lesson once',
    files: { ...REPO, [GRAPH]: SMALL },
    steps: [
      mcp([
        again, again, again, call('query', { file: 'src/a.ts', session: 'auto' }), call('query', { file: 'src/a.ts', no_dedup: true }),
        call('query', { file: 'src/a.ts', 'no-dedup': true }),
        call('query', { file: 'src/a.ts', no_dedup: false, 'no-dedup': true }), call('query', { file: 'src/build/x.ts' }),
        call('query', { always: true }), call('query', { always: true }), call('query', { always: true, file: 'src/a.ts' }),
        call('query', { always: true, no_dedup: true }),
        ...['s1', 's1', '', '', '../s2', 'ü 1', 'x'.repeat(300)].map((session) => call('query', { file: 'src/a.ts', session })),
        call('query', { file: 'src/a.ts', session: '../s2' }),
        { step: lessons('query', '--file', 'src/a.ts', '--session', 's1') },
        { step: lessons('query', '--file', 'src/build/x.ts', '--session', 's1') }, call('query', { file: 'src/build/x.ts', session: 's1' }),
      ], { expect: told('{"lessons":[],"totalMatches":1,"suppressed":1}') }),
      // A lesson comes back an hour after it was given, all of them after half an hour without a call.
      mcp([
        again, again, later(25), again, later(25), again, later(15), again, again, call('query', { file: 'src/build/x.ts' }), later(35), again, again,
      ], { expect: (out) => has('gave 4')(`gave ${answers(out).filter((answer) => answer.lessons?.length).length}`) }),
      mcp([again, call('query', { file: 'src/a.ts', session: 'auto' }), { step: edit('{root}/src/a.ts', { session_id: 'mine' }) }], MINE),
      mcp([again, call('query', { always: true })], { ...MINE, expect: told('"suppressed":1', 'Write plain words.') }),
    ],
  },
  {
    name: 'settings, very long rules, the recall log',
    files: {
      ...REPO, [CONFIG]: { recallLimit: 2, recallMaxTokens: 12, telemetry: true },
      [GRAPH]: graph(Object.fromEntries([
        ...rows(6, (i) => [`r${i}`, [`Short rule number ${i}.`, 't', { files: ['src/*.ts'] }]]),
        ...rows(24, (i) => [`long-${i}`, [`${i} ${'word '.repeat(i ? 360 : 500)}`, 'big', { files: ['big/*'] }]]),
        ...rows(3, (i) => [`all${i}`, [`${i} ${'every '.repeat(300)}`, 'big', {}, { scope: 'always' }]]),
      ])),
    },
    steps: [
      mcp([
        fresh({ file: 'src/a.ts' }), fresh({ file: 'src/a.ts', limit: 5 }), fresh({ file: 'src/a.ts', max_tokens: 1000 }),
        fresh({ file: 'src/a.ts', limit: 6, max_tokens: 1000 }),
        fresh({ file: 'big/1', limit: 100, max_tokens: 1000000 }), fresh({ file: 'big/1', always: true, limit: 100, max_tokens: 1000000 }),
        fresh({ file: 'big/1' }), call('query', { file: 'src/a.ts' }), call('query', { command: 'ls' }),
      ], { expect: told('…[truncated]') }),
      lessons('stats'),
    ],
  },
];
