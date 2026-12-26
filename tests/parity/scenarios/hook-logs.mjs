// What the recall hook writes to its two logs, what switches them, and logs that are full or in the way.
import { CONFIG, GRAPH, bash, both, edit, failed, gives, graph, lacks, prompt, says, silent, tool } from '../steps.mjs';

const LESSONS = '.agentsmesh/lessons';
const OUTCOME = `${LESSONS}/outcome-log.jsonl`;
const RECALL = `${LESSONS}/recall-log.jsonl`;
const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    move: ['Back up before a migration.', 'data', { keywords: ['migration'] }],
    test: ['Build before the tests.', 'shell', { commands: ['npm test'] }],
    on: ['Speak simply.', 'style', {}, { scope: 'always' }],
  }),
};
const npm = { command: 'npm test' };
const NOTE = 'A tool call just failed.';
const PATCH = '*** Begin Patch\n*** Update File: src/a.ts\n+migration\n*** Update File: src/b.ts\n+x\n*** End Patch';
const src = (session_id, env = {}) => gives(edit('src/a.ts', { session_id }, { env }), ['tree']);
const words = (telemetry, outcome) => ({
  ...(telemetry === undefined ? {} : { AGENTSMESH_LESSONS_TELEMETRY: telemetry }),
  ...(outcome === undefined ? {} : { AGENTSMESH_LESSONS_OUTCOME_LOG: outcome }),
});
/** The sessions in a log, in their order. */
const sessions = (log, ...ids) =>
  says({ sh: `grep -o '"session":"[^"]*"' ${log} | cut -d '"' -f 4 | tr '\\n' ' '; echo end` }, `${ids.join(' ')} end`);

const PAST = '2026-01-01T00:00:00.000Z';
/** A log row of exactly this many bytes, its line end included. */
const padded = (bytes, i = 0) => {
  const row = (text) => `${JSON.stringify({ ts: PAST, kind: 'failure', contextKey: `cmd:${i}`, errorClass: text })}\n`;
  return row('x'.repeat(bytes - row('').length));
};
/** Rows of one width that fill exactly this many bytes. */
const filler = (bytes, width) => Array.from({ length: bytes / width }, (_, i) => padded(width, i)).join('');
/** The row an edit of `src/a.ts` in session `s1` adds. */
const added = `{"ts":"${PAST}","kind":"delivered","lessonId":"tree","contextKey":"file:src/a.ts","rank":0,"session":"s1"}\n`;
const LIMIT = 2_000_000;
const size = { sh: `wc -lc < ${OUTCOME} | tr -s ' '; tail -n 1 ${OUTCOME}` };
const off = { env: words(undefined, '0') };

/** Deliveries of `lessonId` and, `wait` seconds after each, a failure of the same edit. */
const missed = (lessonId, contextKey, times, wait) =>
  Array.from({ length: times }, (_, i) => {
    const at = (s) => new Date(Date.UTC(2026, 0, 1 + i, 0, 0, s)).toISOString();
    const [first, then] = [{ ts: at(0), kind: 'delivered', lessonId }, { ts: at(wait), kind: 'failure' }];
    return [first, then].map((row) => `${JSON.stringify({ ...row, contextKey, session: 's1' })}\n`).join('');
  }).join('');

export default [
  {
    name: 'one row per action in the recall log, one per rule in the outcome log',
    files: { ...seed, [CONFIG]: { telemetry: true } },
    steps: [
      gives(prompt('Plan a migration'), ['on', 'move']), src('s1'), silent(edit('src/a.ts')),
      gives(tool('PreToolUse', 'apply_patch', { patch: PATCH }, { session_id: 's2', agent_id: 'a1' }), ['move', 'tree']),
      says(failed(npm, 'boom'), NOTE), silent(prompt(undefined)),
      says({ sh: `cat ${RECALL}` },
        '"hasKeyword":true,"totalMatches":1,"returnedCount":1,"returnedTokens":7,"truncated":false,"contextKey":"none"',
        '"totalMatches":2,"returnedCount":0,"returnedTokens":0,"truncated":true,"contextKey":"file:src/b.ts"', '"session":"s2:agent-a1"'),
      says({ sh: `cat ${OUTCOME}` },
        '"lessonId":"tree","contextKey":"file:src/a.ts","rank":0,"session":"s1"}',
        '"lessonId":"tree","contextKey":"file:src/a.ts","rank":1,"session":"s2:agent-a1"}'),
      ...both('stats'),
    ],
  },
  {
    name: 'the switches of both logs',
    files: seed,
    steps: [
      src('a'), src('b', words('1', '0')), src('c', words(' YES ', 'No ')), src('d', words('0', 'on')),
      { files: { [CONFIG]: { telemetry: true, outcomeLog: false } } },
      src('e'), src('f', words('off', 'TRUE')), src('g', words('maybe', '')), says(failed(npm, 'boom', { session_id: 'h' }), NOTE),
      { files: { [CONFIG]: { telemetry: 'true', outcomeLog: 0 } } }, src('i'),
      { files: { [CONFIG]: '{"telemetry": true, "outcomeLog": false' } }, src('j'),
      sessions(RECALL, 'b', 'c', 'e', 'g'), sessions(OUTCOME, 'a', 'd', 'f', 'i', 'j'),
    ],
  },
  {
    name: 'a log that is cut off or full',
    files: { ...seed, [OUTCOME]: '{"ts":"2026' },
    steps: [
      src('s0'), says({ sh: `cat ${OUTCOME}` }, '{"ts":"2026\n{"ts":"<now+0m>"'),
      // Two million bytes are kept, one row more cuts the log to 5000 rows.
      { files: { [OUTCOME]: filler(LIMIT - 1000, 100) + padded(1000 - added.length) } },
      src('s1'), says(size, ` 19992 ${LIMIT}\n`), src('s2'), says(size, ' 5000 ', '"session":"s2"'),
      // With long rows the last million bytes stay; one row that is larger than that is left out.
      { files: { [OUTCOME]: filler(500_000, 1000) + padded(1_100_000) + filler(500_000, 1000) } },
      src('s3'), says(size, ` 1000 ${999_000 + added.length}\n`, '"session":"s3"'),
    ],
  },
  {
    name: 'only the last two million bytes are read, and three deliveries say something about a rule',
    files: {
      [GRAPH]: graph(Object.fromEntries(['three', 'two', 'late'].flatMap((name) =>
        ['x', 'y'].map((id) => [`${name}-${id}`, [`Rule ${id}.`, 't', { files: [`${name}/**`], commands: [name] }]])))),
      [OUTCOME]: [['three', 3, 1800], ['two', 2, 1800], ['late', 3, 1801]]
        .map(([name, times, wait]) => missed(`${name}-x`, `file:${name}/a.ts`, times, wait)).join(''),
    },
    steps: [
      // A failure counts against a rule for thirty minutes.
      gives(edit('three/a.ts'), ['three-y', 'three-x']), gives(edit('two/a.ts'), ['two-x', 'two-y']),
      gives(edit('late/a.ts'), ['late-x', 'late-y']),
      says(failed({ command: 'two' }, 'boom'), NOTE), silent(failed({ command: 'two' }, 'boom')),
      { edit: `project/${OUTCOME}`, change: (text) => filler(LIMIT, 1000) + text },
      gives(bash('two', { session_id: 's2' }, off), ['two-x', 'two-y'], 'RECURRENT FAILURE'),
      { edit: `project/${OUTCOME}`, change: (text) => text + filler(LIMIT, 1000) },
      lacks(gives(bash('two', { session_id: 's3' }, off), ['two-x', 'two-y']), 'RECURRENT'),
    ],
  },
  {
    name: 'logs that cannot be written',
    files: { ...seed, [`${OUTCOME}/x`]: '', [CONFIG]: { telemetry: true } },
    steps: [
      src('s1'), says(failed(npm, 'boom'), NOTE), { files: { [OUTCOME]: null } },
      { files: { [OUTCOME]: added }, mode: { [OUTCOME]: 0o444 } }, src('s2'), sessions(OUTCOME, 's1'),
      { files: { [OUTCOME]: null }, mode: { [LESSONS]: 0o555 } }, src('s3'), { mode: { [LESSONS]: 0o755 } },
      lacks({ sh: `ls ${LESSONS}` }, 'outcome'),
      // AgentsMesh follows a log that is a link, ours does not write it (tests/links.rs).
      sessions(RECALL, 's1', 's2', 's3'),
    ],
  },
];
