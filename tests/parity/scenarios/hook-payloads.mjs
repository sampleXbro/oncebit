// Empty, broken, huge and odd input for the recall hook, and hooks that run at the same time.
import { GRAPH, bash, edit, gives, graph, hook, says, silent, tool } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({
    tree: ['Keep modules small.', 'src', { files: ['src/**'] }],
    word: ['Back up before a migration.', 'data', { keywords: ['migration'] }],
    slow: ['Never repeat this.', 'shell', { commands: ['a{1,100}b'] }],
  }),
};
const src = { file_path: 'src/a.ts' };
const SRC = JSON.stringify({ tool_input: src });
const bytes = (...parts) => Buffer.concat(parts.map((part) => Buffer.from(part)));
/** A payload of exactly this many bytes, most of them in two-byte letters. */
const sized = (total) => {
  const text = (fill) => JSON.stringify({ tool_input: { ...src, content: `migration ${fill}` } });
  const rest = total - Buffer.byteLength(text(''));
  return text('é'.repeat(rest / 2) + 'x'.repeat(rest % 2));
};
/** A path below `src` with this many letters. */
const long = (length) => `src/${'d/'.repeat((length - 8) / 2)}${'a'.repeat(1 + (length % 2))}.ts`;
const deep = '['.repeat(100_000);
/** What the shell says about a hook with this input, and about the one who sent it. */
const piped = (send, redirect = '') => ({
  sh: `{ ${send}; echo "sender $?" >&2; } | $PROGRAM lessons hook ${redirect}; echo "hook $?"`,
});
/** One hook in the background for a file in the project. */
const one = (program, file) => `echo '{"session_id":"s1","tool_input":{"file_path":"${file}.ts"}}' | ${program} lessons hook &`;

export default [
  {
    name: 'input that is no payload',
    files: seed,
    steps: [
      ...[
        '', 'not json', '{"tool_input":', 'null', `[${SRC}]`, `${SRC} x`, `\uFEFF\uFEFF${SRC}`,
        `{"x":${deep}`, '{"tool_input":["src/a.ts"]}', '{"tool_input":"src/a.ts"}', `{"__proto__":${SRC}}`,
      ].map((text) => silent(hook(text))),
      says({ sh: 'ls -A ../tmp; echo end' }, 'end'),
    ],
  },
  {
    name: 'payloads that are odd but complete',
    files: seed,
    steps: [
      gives(hook(`\uFEFF\r\n ${SRC}\n`), ['tree']), gives(tool('PreToolUse', '\ud83d', src), ['tree']),
      gives(hook('{"tool_input":{"file_path":"x"},"tool_input":{"file_path":"\\u0073rc\\/a.ts"}}'), ['tree'], 'for src/a.ts —'),
      gives(hook(`{"x":${deep}${']'.repeat(deep.length)},"tool_input":{"file_path":"src/a.ts"}}`), ['tree']),
      gives(edit('src/\u0000\u001b[31m\u2028a.ts', { session_id: 's2' }), ['tree']),
      gives(edit('src/😀 \u202e.ts', { session_id: 's3' }), ['tree']),
      // Bytes that are no UTF-8, alone and as letters that are cut off.
      gives(hook(bytes('{"tool_input":{"file_path":"src/', [0xff, 0xc3, 0x28, 0xe2, 0x82, 0x78, 0xf0, 0x9f, 0x98], 'migration.ts"}}')),
        ['word', 'tree'], 'for src/\ufffd\ufffd(\ufffdx\ufffdmigration.ts —'),
    ],
  },
  {
    name: 'very long input, and input through pipes',
    files: seed,
    steps: [
      gives(hook(sized(1_000_000)), ['word', 'tree']), silent(hook(sized(1_000_001))),
      gives(edit(long(4096)), ['tree']), silent(edit(long(4097), { session_id: 's2' })),
      gives(bash('aaab'), ['slow']), silent(bash(`${'a'.repeat(30_000)}b`, { session_id: 's2' })),
      // Too much input is read to its end, so that the sender gets no error.
      says(piped('head -c 5000000 /dev/zero'), 'hook 0'),
      says(piped(`printf '{"tool_input":'; sleep 0.3; printf '{"file_path":"src/a.ts"}}'`), '[tree]', 'hook 0'),
      says(piped('true', '<&-'), 'hook 0'), says(piped(`echo '${SRC}'`, '>&-'), 'hook 0'),
    ],
  },
  {
    name: 'hooks that run at the same time add to one set',
    files: { [GRAPH]: graph(Object.fromEntries([...'abcdef'].map((f) => [f, [`Rule ${f}.`, 't', { files: [`${f}.ts`] }]]))) },
    // The order inside the set and the log is chance.
    ignoreFiles: ['agentsmesh-lessons-seen', 'outcome-log'],
    steps: [
      // The two programs name themselves, which must not decide the order.
      gives({ sh: `{ ${[...'abcdef'].map((f, i) => one(i % 2 ? 'oncebit' : 'agentsmesh', f)).join(' ')} wait; } | sed 's/agentsmesh lessons/oncebit lessons/' | sort` }, [...'abcdef']),
      says({ sh: `cat ../tmp/agentsmesh-lessons-seen/* | tr ',' '\\n' | tr -d '[]' | sort` }, '"__notice-version-checked__"\n"a"\n"b"\n"c"\n"d"\n"e"\n"f"\n'),
      says({ sh: 'cut -d, -f3 .agentsmesh/lessons/outcome-log.jsonl | sort | uniq -c | wc -l' }, '6'),
    ],
  },
];
