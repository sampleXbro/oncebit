// Commands no trigger can fit are answered from a small cache; the recall log shows which way was taken.
import { CONFIG, GRAPH, bash, edit, gives, graph, lacks, lessons, says, silent, tool } from '../steps.mjs';

const CACHE = 'tmp/agentsmesh-lessons-cmdidx';
const seed = {
  [CONFIG]: { telemetry: true },
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    commit: ['Run the tests first.', 'git', { commands: ['\\bgit commit\\b', '(x', '(a)\\1'] }],
    notes: ['Name the version.', 'docs', { keywords: ['release notes'] }],
    plain: ['Speak simply.', 'style', { commands: ['\\bls\\b'] }, { scope: 'always' }],
    old: ['Retired.', 'git', { commands: ['\\bls\\b'], keywords: ['old'] }, { status: 'deprecated' }],
  }),
};
const LOG = { sh: 'tail -n 1 .agentsmesh/lessons/recall-log.jsonl' };
/** The last recall read the whole graph, or was answered from the cache. */
const whole = (key) => says(LOG, `"truncated":false,"contextKey":"${key}","matchedByKind":{"file":0,"command":0,"keyword":0,"text":0}`);
const quick = (...texts) =>
  lacks(says(LOG, '"hasFile":false,"hasCommand":true,"hasKeyword":false,"totalMatches":0',
    '"truncated":false,"matchedByKind":{"file":0,"command":0,"keyword":0},"lessonIds":[]', ...texts), 'contextKey');
const index = { sh: `cat ../${CACHE}/*` };
const cache = (change) => ({ edit: CACHE, change });
const none = (text) => text.replace(/"commandPatterns":\[.*\]/, '"commandPatterns":[],"keywordPatterns":[]');
/** A graph with one rule for a command. */
const only = (id, rule) => ({ files: { [GRAPH]: graph({ [id]: [rule, 't', { commands: [id] }] }) } });

export default [
  {
    name: 'a command without a fitting trigger',
    files: seed,
    steps: [
      silent(bash('ls -la')), whole('cmd:ls'), silent(bash('ls -la')), quick('"session":"s1"'),
      says(index, '{"stamp":{"mtimeMs":<now+0m>,"size":', '"commandPatterns":["\\\\bgit commit\\\\b","(x","(a)\\\\1"],"keywordPatterns":["release notes"]}'),
      gives(bash('git commit -m "x"'), ['commit']), gives(bash('vi docs/releaseNotes.md'), ['notes']), gives(edit('src/a.ts'), ['tree']),
      silent(tool('PreToolUse', 'Bash', { command: 'ls', content: 'some words' })), whole('cmd:ls'),
      silent(tool('PostToolUse', 'Bash', { command: 'ls' }, { session_id: undefined }, { env: { AGENTSMESH_SESSION_ID: 'e1' } })), quick('"session":"e1"'),
      silent(bash('ls', { session_id: undefined })), lacks(quick(), 'session'),
      silent(bash('git status', {}, { env: { AGENTSMESH_LESSONS_TELEMETRY: '0' } })), lacks(LOG, '"session":"s1"'),
    ],
  },
  {
    name: 'the cache is trusted only while the graph stays the same',
    files: seed,
    steps: [
      silent(bash('make all')), cache(none), silent(bash('git commit')), quick(),
      // Another time of the graph file, or another size, and the cache is made again.
      { age: { [GRAPH]: 10 } }, gives(bash('git commit'), ['commit']), cache(none),
      says(lessons('add', 'Build in a clean folder.', '--topic', 'git', '--trigger-cmd', '\\bmake\\b'), 'git-build-in-a-clean-folder'),
      gives(bash('make all'), ['git-build-in-a-clean-folder']), says(index, '"\\\\bmake\\\\b"'),
      // The settings do not count.
      cache(none), { files: { [CONFIG]: { telemetry: true, recallMaxTokens: 5 } } }, silent(bash('make all', { session_id: 's2' })),
      only('make', 'Make once.'), gives(bash('make all', { session_id: 's2' }), ['make']),
    ],
  },
  {
    name: 'a cache that cannot be used',
    files: seed,
    steps: [
      silent(bash('make')),
      ...[
        () => 'not json', () => '[]', (text) => text.replace('"stamp"', '"stump"'),
        (text) => none(text).replace('"commandPatterns":[]', '"commandPatterns":[5]'),
        (text) => none(text).replace('"keywordPatterns":[]', '"keywordPatterns":"make"'),
      ].flatMap((change, i) => [cache(change), gives(bash('git commit', { session_id: `t${i}` }), ['commit'])]),
      silent(bash('make')), quick(), { files: { [`../${CACHE}`]: null } }, { files: { [`../${CACHE}`]: 'a file' } },
      gives(bash('git commit'), ['commit']), silent(bash('make')), whole('cmd:make'),
    ],
  },
];
