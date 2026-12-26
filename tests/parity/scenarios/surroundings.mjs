// Commands in odd surroundings: variables that are missing, folders that do not exist, closed channels, broken text.
import { GRAPH, graph } from '../steps.mjs';

const seed = {
  [GRAPH]: graph({ one: ['First rule.', 't', { files: ['src/a.ts'], keywords: ['first'] }], all: ['For all.', 't', {}, { scope: 'always' }] }),
  'src/a.ts': '',
  file: '',
};
const EVERY = [
  'topics', 'query --file src/a.ts --always --session s1', 'query --file src/a.ts --always --session s1', 'query --keyword first --session auto --json',
  "add 'New rule.' --topic t --trigger-file src/a.ts", 'validate', 'prune --json', 'stats',
];
const hook = `printf '%s' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/a.ts"},"session_id":"s2"}' |`;
/** Run every command, and the hook twice, with `before` in front of the program and `after` behind it. */
const all = (before, after = '') => [
  ...EVERY.map((args) => ({ sh: `${before} $PROGRAM lessons ${args} ${after}` })),
  ...[1, 2].map(() => ({ sh: `${hook} ${before} $PROGRAM lessons hook ${after}` })),
];
const scenario = (name, steps) => ({ name, files: seed, steps: [{ git: ['init', '-q'] }, ...steps] });

export default [
  scenario('no home folder', [...all('env -u HOME'), ...all('env HOME=')]),
  scenario('a home folder that does not exist, or is a file', [...all('env HOME=/no/such/home'), ...all('env HOME="$PWD/file"')]),
  scenario('a temp folder that does not exist', all('env TMPDIR=/no/such/folder')),
  scenario('a temp folder that is a file', all('env TMPDIR="$PWD/file"')),
  scenario('no git', all('env PATH={side}/bin:/bin')),
  scenario('another language and terminal', all('env LANG=de_DE.UTF-8 LC_ALL=tr_TR.UTF-8 TERM=dumb COLUMNS=20')),
  scenario('closed input', all('', '<&-')),
  scenario('closed output', all('', '>&-')),
  scenario('closed error output', all('', '2>&-')),
  scenario('input that is a folder', EVERY.map((args) => ({ sh: `$PROGRAM lessons ${args} < src` })).concat({ sh: '$PROGRAM lessons hook < src' })),
  scenario('bytes that are not text', [
    'topics "$B"', 'show "$B"', 'query --file "$B"', 'query --keyword "first $B" --json', 'add "Rule $B." --topic t --trigger-kw "x$B"', 'add "Rule." --topic "t$B" --trigger-kw y',
    '"--$B"', '"$B"', 'show t --json', 'validate',
  ].map((args) => ({ sh: `B=$(printf 'a\\377b\\303'); $PROGRAM lessons ${args}` }))),
];
