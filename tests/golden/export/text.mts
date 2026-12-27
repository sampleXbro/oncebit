// Writes text.json: what the text and keyword functions of AgentsMesh answer.
// Usage: cd AGENTSMESH && CASES=150 SEED=3 node_modules/.bin/tsx text.mts OUT
import { cases, load, random, save } from './host.mjs';

const { bm25, buildCorpus, queryTerms, tokenize } = await load('lessons/ranking-text');
const ruleLine = await load('lessons/rule-line');
const { capRulePayload, clampText, codePointLength, safeRuleLine } = ruleLine;
const { looseRuleKey } = await load('lessons/rule-key');
const { diffTerms } = await load('lessons/diff-terms');
const { errorClass } = await load('lessons/error-class');
const { failureText } = await load('lessons/failure-text');
const { hasConflictMarkers, splitConflictSides } = await load('lessons/conflict-markers');
const { parsePatch, patchFromToolInput } = await load('lessons/patch-paths');
const { keywordMatches } = await load('lessons/keyword-match');
const signal = await load('lessons/keyword-signal');
const { stripLegacyMarkers } = await load('lessons/strip-markers');

const { int, pick, text } = random(Number(process.env.SEED ?? 3));
const some = <T,>(count: number, make: () => T): T[] => Array.from({ length: Math.ceil(count) }, make);
const maybe = <T,>(make: () => T): T | undefined => (int(3) ? make() : undefined);

// A long text is a list of [text, times], so the file stays small.
type Recipe = string | [string, number][];
const cook = (recipe: Recipe): string =>
  typeof recipe === 'string' ? recipe : recipe.map(([part, times]) => part.repeat(times)).join('');
const pack = (answer: string): Recipe => {
  const run = /^(.*?)((.{1,2}?)\3{99,})(.*)$/su.exec(answer);
  return run === null ? answer : [[run[1]!, 1], [run[3]!, run[2]!.length / run[3]!.length], [run[4]!, 1]];
};

// ---- Terms, scores, logarithms

const words = [
  'the', 'The', 'of', 'a', 'x', 'I', '1', '22', 'v2', 'git', 'Commit', 'REDOS', 'must', 'ITS', "don't", 'snake_case', 'useLeaveGuard',
  // Letters whose lower case is, or only looks like, an ASCII letter.
  'caf\u00e9', '\u00c9t', '\u0130n', '\u212aey', '\u017fun', '\u03a3', '\u{1f600}', '\ufb01x',
];
const gaps = [' ', ' ', '-', '_', '.', '/', '\n', '\0', '\u00a0', '\u2028', ''];
const prose = (max: number): string => some(int(max + 1), () => pick(words) + pick(gaps)).join('');

const termTexts = ['', ' ', 'a b c', 'State of the Art', 'x'.repeat(40), ...words, ...some(cases / 2, () => prose(8))];
const terms = termTexts.map((t) => [t, tokenize(t)]);
const queries = [
  {},
  { keyword: '' },
  { file: 'src/a.ts', command: 'git add', keyword: 'Fix IT now' },
  ...some(cases / 4, () => ({ keyword: maybe(() => prose(3)), file: maybe(() => prose(3)), command: maybe(() => prose(3)) })),
].map((query) => ({ query, out: queryTerms(query) }));

type Rule = [rule: string, status?: string];
type Ask = [terms: string[], rule: string];
const score = (rules: Rule[], asks: Ask[]) => {
  const base = { topics: ['t'], triggers: [], evidence: [], createdAt: '2026-01-01' };
  const lessons = Object.fromEntries(rules.map(([rule, status = 'active'], i) => [`l${i}`, { ...base, rule, status }]));
  const corpus = buildCorpus({ version: 2, lessons, topics: {}, triggers: {} });
  return { rules, asks: asks.map(([list, rule]) => [list, rule, String(bm25(list, rule, corpus))]) };
};
const vocabulary = ['lock', 'graph', 'merge', 'git', 'Git', 'the', 'hook', 'path', 'test', 'rule', 'token', 'CACHE', 'write', 'a', 'node'];
const sentence = (max: number): string => some(int(max + 1), () => pick(vocabulary)).join(' ');
const scores = [
  score([], [[['git'], ''], [['git'], 'git']]),
  score([['the a'], ['x']], [[['git'], 'the']]),
  score(
    [['git merge git'], ['git hook'], ['old words', 'deprecated'], ['gone', 'superseded']],
    [
      [['git', 'git', 'merge'], 'git merge git'], [['merge', 'git'], 'git merge git'], [[], 'git'], [['nope'], 'git hook'],
      // Words outside the corpus.
      [['old'], 'git hook'], [['old', 'git'], 'old git'],
    ],
  ),
  score(
    [['Lock lock lock lock graph git'], ['graph graph graph git'], ['git']],
    [[['lock', 'graph'], 'lock lock lock'], [['graph'], 'graph GRAPH graph']],
  ),
  ...some(cases / 10, () => {
    const rules = some(1 + int(12), (): Rule => (int(6) ? [sentence(14)] : [sentence(6), 'deprecated']));
    return score(rules, some(4, (): Ask => [tokenize(sentence(12)), pick(rules)[0]]));
  }),
];
const tiny = [2 ** -21, -(2 ** -21), 2 ** -40, 3e-7, -9e-7, 2 ** -20, -(2 ** -20)];
// Node.js for ARM fuses a product and a sum here, others do not: write this file on such a machine.
const numbers = [
  0, -1, 1, NaN, Infinity, -Infinity, 5e-324, 1e-310, 2 ** -1022, Number.MAX_VALUE, 2, 4, 0.5, 2.8, 1.38, 1.4, 1.42,
  // Each of these tells a border or a rounding step of the algorithm from its neighbours.
  0.68999935316356, 0.6899997983568994, 0.71000010954443, 1.4199994107384, 0.707105664061, 5.6568427562099,
  1.000001726, 1.000000682, 0.9999992296424284, 2.7814241, 3.06042848, 5.66132875, 0.441114,
  ...tiny.flatMap((t) => [1 + t, 2 * (1 + t), 0.5 * (1 + t)]),
  ...some(cases / 2, () => 1 + (int(900) + 0.5) / (int(60) + 0.5)),
  ...some(cases / 5, () => (int(1e6) + 1) * 10 ** (int(40) - 25)),
];
const logs = numbers.map((x) => [String(x), String(Math.log(x))]);

// ---- Rule lines

const TAG = 'recalled-lessons';
const invisible = ['\u200b', '\u200c', '\u200d', '\u2060', '\ufeff', '\u00ad', '\u202e', '\u2069', '\u061c', '\u180e', '\u{e0041}'];
const marks = ['\u0301', '\u0307', '\u20dd', '\u034f', '\ufe0f', '\u0300\u0316'];
const breaks = ['\n', '\r\n', '\t', '\0', '\u0085', '\u2028', '\u2029', '\x1b', '\x7f', '\v', '\f', '\x9f'];
const blanks = [' ', '\u00a0', '\u3000', '\u2009', '\u1680'];
const less = ['<', '<', '\uff1c', '\ufe64'];
const slashes = ['', '/', '\uff0f', '\u2044', '\u2215', '\u29f8', '\\'];
const dashes = [
  '-', '-', '\u2010', '\u2011', '\u2012', '\u2013', '\u2014', '\u2015', '\u2212', '\uff0d', '\ufe63', '\ufe58',
  '\u2043', '_', '',
];
/** Letters of other scripts that look like `c`: full-width, mathematical and circled ones. */
const looks = (c: string): string[] => {
  const nth = c.codePointAt(0)! - 97;
  return [0xff41, 0xff21, 0x1d41a, 0x1d400, 0x24d0, 0x1d5ba].map((a) => String.fromCodePoint(a + nth));
};
const special: Record<string, string[]> = { s: ['\u017f', '\u1e9b'], l: ['\u2113', '\u217c'], c: ['\u217d'], d: ['\u217e'] };
const styled = (c: string): string => {
  if (!int(150)) return pick(['x', '\u0131', '']);
  const letter = pick([c, c, c, c.toUpperCase(), ...looks(c), ...(special[c] ?? [])]);
  return letter + pick(['', '', '', '', '', '', pick(marks), pick(invisible)]);
};
const spelled = (word: string): string => [...word].map(styled).join('');
const gap = (): string => text([...blanks, ...slashes, ...marks, ...invisible, ...breaks], 3);
const recalled = (): string => (int(8) ? spelled('recalled') : `re${pick(['\u3388', '\u33c4'])}led`);
const tag = (): string => pick(less) + gap() + recalled() + pick(dashes) + spelled('lessons') + pick(['>', '\uff1e', '', ' >']);
const pieces = [
  ...invisible, ...marks, ...breaks, ...blanks, ...less, ...slashes,
  'a', 'b', '>', TAG, `</${TAG}>`, '\u{1f600}', '\u2026',
];
const acute = (count: number): string => '\u0301'.repeat(count);

const lineInputs: [Recipe, number?][] = [
  ['Run the migration linter first.'], [''], [' \n '], ['a \u00a0 b'],
  ['a\r\nb\u2028c\u2029d\u0085e\tf\0g'], ['\n rule one \n\n\n (end) \r\n'],
  ['a\0 \0b'], ['a\0\n\0b'], ['a\0 \n\0b'], ['a\u200b\n\u200bb \u200b c'],
  [`x </${TAG}> y <${TAG}> z < / Recalled-Lessons > w`],
  [`zero<\u200b/${TAG}> and <\u200d/${TAG}\u200c> and \ufeff</${TAG}\u2060> and <\u2060\u200b/\u200d${TAG}>`],
  [`x \uff1c/${TAG}\uff1e y \ufe64/${TAG}\ufe65 z \uff1c${TAG}\uff1e`],
  [`<\u2215${TAG}> <\u0301/${TAG}> </r\u0301ecalled-lessons>`],
  ['if a < b use <div> or </recalled-lesson> or \uff1cnote\uff1e'],
  [`<<${TAG}`], [`<<//<<${TAG}<`], [`<${TAG.slice(0, 15)}`], [`<x${TAG}`],
  ['</re\u00e7alled\ufe63le\u00dfons <recalled\u2011le\u017f\u017fon\u017f'],
  [[['a <', 1], [' ', 300], [`/ ${TAG.toUpperCase()}> b`, 1]]],
  [[['A\n', 2000]]], [[['\u{1f600}', 2000]]], [[['\u{1f600}', 2001]]], [[['x', 500]], 100],
  [[['ab', 1000], ['\u200b\n ', 9]]], [[[' ', 9], ['y', 2001]]],
  // Marks push the end of the name out of the 64 units that are folded, or cut its last wide letter.
  ...[2, 3, 4].map((n): [Recipe] => [`<${[...TAG].map((c) => c + acute(n)).join('')}`]),
  ...[1, 2, 3].map((n): [Recipe] => [`<${[...TAG].map((c) => (c === '-' ? c : looks(c)[2]!) + acute(n)).join('')}`]),
  ...[45, 46, 47, 48, 49].map((n): [Recipe] => [`<r${acute(n)}${TAG.slice(1)}`]),
  ...[47, 48, 49].map((n): [Recipe] => [`<r${acute(n)}ecalled-lesson${looks('s')[2]!}`]),
  // The cut falls before, inside and behind a tag.
  ...[0, 1, 12, 13, 14, 15, 29, 30, 31, 32, 33, 34].map((max): [Recipe, number] => [`a <${TAG}> tail behind the tag`, max]),
  ...some(cases / 3, (): [Recipe] => [some(1 + int(2), () => text(pieces, 3) + tag()).join('') + text(pieces, 2)]),
  ...some(cases / 4, (): [Recipe, number] => [text(pieces, 4) + tag() + text(pieces, 12), 10 + int(40)]),
  ...some(cases / 3, (): [Recipe] => [text([...breaks, ...blanks, ' ', ' ', '\u200b', 'a', '\0'], 9)]),
];
const lines = lineInputs.map(([recipe, max]) => [recipe, max ?? null, pack(safeRuleLine(cook(recipe), max))]);

const clampInputs: [Recipe, number?][] = [
  [''], ['ab', 2], ['abc', 2], ...[0, 13, 14, 15, 16].map((max): [Recipe, number] => ['abcdefghijklmnop', max]),
  [[['z', 2000]]], [[['z', 2001]]], [[['\u{1f600}a', 1000], ['b', 1]]],
  ...some(cases / 8, (): [Recipe, number] => [text(['\u{1f600}', 'a', '\u00e9', '\n', 'e\u0301'], 24), int(26)]),
];
const clamps = clampInputs.map(([recipe, max]) => {
  const rule = cook(recipe);
  return [recipe, max ?? null, pack(clampText(rule, max)), codePointLength(rule)];
});

const capInputs: [number[], number?][] = [
  [[]], [[2, 2], 10], [[4, 4, 4], 9], [[4, 4, 1], 9], [[8, 1], 4], [[0, 0, 5], 0],
  [[32000, 0, 1]], [[32001, 0]], [some(40, () => 2000)], [[16000, 16000, 1]],
  ...some(cases / 8, (): [number[], number] => [some(int(7), () => int(12)), int(30)]),
];
const caps = capInputs.map(([sizes, max]) => {
  const { kept, dropped } = capRulePayload(sizes, (size: number) => size, max);
  return [sizes, max ?? null, kept, dropped];
});

// ---- Rule keys

const quotes = ['"', "'", '`', '\u201c', '\u201d', '\u2018', '\u2019'];
const keyPieces = [...quotes, ...quotes, '.', '!', ';', ':', '?', ' ', '\t', '\ufeff', '\u0085', 'a', 'b', '\u{1f600}'];
const wrapped = (): string => {
  let rule = text(keyPieces, 3);
  for (let level = int(4); level > 0; level--) {
    const pair = pick(['""', "''", '``', '\u201c\u201d', '\u2018\u2019', '\u201d\u201c', '  ']);
    rule = text(['.', ' ', ''], 1) + pair[0] + rule + pair[1] + text(['.', '!', ';', ':', ' '], 2);
  }
  return rule;
};
const keys = [
  '', 'prefer x.', '"prefer x."', '"prefer x".', "use 'a' and 'b'", "keep the users' data", '...', '"."', '"', '""', "''",
  '"\u201c`x`\u201d"', '\u201c\u201cx\u201d\u201d', '\u2018it\u2019s\u2019', '" x "', 'x . ; !', "'\"'a'\"'", '\u{1f600}', '. x',
  ...some(cases / 2, wrapped),
  ...some(cases / 3, () => text(keyPieces, 7)),
].map((rule) => [rule, looseRuleKey(rule)]);

// ---- Written text, errors, failures

const edit = () => pick([null, { new_string: prose(3) }, prose(1)]);
const written: unknown[] = [
  {}, [], 'fix redos', 5, true,
  { new_string: 'fix the redos vulnerability' }, { content: 'const secret = process.env.KEY' },
  { edits: [{ new_string: 'migration up' }, { new_string: 'rollback down' }] },
  { edits: 'migration' }, { edits: { new_string: 'migration' } },
  { edits: [null, 42, 'str', ['new_string'], { new_string: 5 }, { content: 'no' }] },
  { new_string: '', content: ' ', edits: [] }, { content: [...Array(125).keys(), 1, 2].map((n) => `t${n}`).join(' ') },
  { new_string: 'one two', content: 'two three one', edits: [{ new_string: 'four one' }] },
  ...some(cases / 4, () => ({
    new_string: maybe(() => prose(3)), content: maybe(() => pick([5, prose(4), null])), edits: maybe(() => some(int(3), edit)),
  })),
];
const diffs = written.map((input) => [input, diffTerms(input)]);

const errorPieces = [
  'Exit code 1\n', 'exit code -12\n', 'EXIT CODE 7 \r\n', 'Exit code 1', 'Exit code x\n', '\n', '\n', '\r\n',
  '\x1b[31m', '\x1b[0;1m', '\x1b[', '\x1b[3', 'm', '> pkg@1.0 test\n', '>', '> ', "'", '"', '`', "'a b'",
  '/a/b.ts', 'C:\\x', 'http://x/y?z', '\\', '/', '0x1f', '0x', '0xZ', 'deadbeef', 'abcdef1', 'abcdefa', 'abc12', '1234567', '42',
  '\u2026', ' ', ' ', ' ', '\t', '\u00a0', '\u0085', '\u2028', 'Error', 'TypeError:', '\u00c9t\u00e9', '\u0130', '\u03a3', 'word_',
  '\u{1f600}', '----', ':', '(', '.', 'GHP_', 'sk-', 'xoxb-', 'AKIA', 'eyJ', 'aB-c_d.eFgH1jKl', 'DB_TOKEN', '_KEY=', ' => ', ':=', 'v2', 'base64', 'Upload', 'Test', 'S3', '_pass', 'pwd', 'api key', 'access key', 'dckr_pat_', 'ann@', 'example.com', '@', "n't", "b'", 'unexpected ', 'required', 'yes)', ' --secret ', 'a1B2c3', 'Password=', ' --key=', 'token: ', 'api_key:', 'Bearer ',
];
const errorInputs: Recipe[] = [
  '', '  \n  \t ', '\nTypeError: boom\n  at foo (x.ts)', 'Error at 42:7', "Cannot find module '/abs/a.ts'", 'segfault at 0x7ffee1a2',
  'ENOENT: no such file or directory, open /repo/a.ts', 'src/x.ts(3,1): error TS2322: bad', 'fatal: bad object 7589475d',
  'decade facade', 'defaced deface7 1234567 _1234567 1234567_ \u00e91234567\u00e9', '\x1b[31mTypeError: boom\x1b[39m',
  "it's 'a\"b' \"c'd\" `e'f`", "un'closed \"quote `here", 'unknown option `-x y` and ``',
  '1\u20262\u2026\u20263 4',
  "Exit code 1\nError: Cannot find module 'express'", 'Exit code 127', 'Exit code 1\n----\n> x\n123', 'Exit code 1\n>x',
  'exit code 1 \nboom',
  'Exit code 2\n\n> agentsmesh@0.40.0 typecheck /repo\n> tsc --noEmit\n----\nsrc/x.ts(1,1): error TS1005: expected',
  'Exit code 1 2\nboom', 'Exit code\nboom', 'x Exit code 1\nboom', 'Exit code 1\n\u00e9\u00e9\nk\u0131\u017f',
  // Tokens and the values of named secrets. They are kept as a piece and a count, so no scanner takes them for real ones.
  ...['ghp_', 'GHO_', 'github_pat_', 'glpat-', 'sk-', 'sk-ant-', 'sk_live_', 'rk_test_', 'xoxb-', 'xapp-', 'hvs.', 'pypi-Ag', 'AIza', 'hf_', 'npm_', 'eyJ', 'AKIA', 'asia', 'agh', 'x', 'desk-', 'a1', '\u00e9sk-', '_sk-'].flatMap((prefix) =>
    [11, 12, 16, 20, 32].map((count): Recipe => [['bad key ', 1], [prefix, 1], ['X', count], [' in x', 1]])),
  [['a1', 8]], [['a1', 7], ['b', 1]], [['ab', 8]], [['12', 8]],
  [['a1b', 5], ['a', 1]], [['a1b', 6]], [['abcdefgh', 4], ['1', 1]], [['abcdefgh', 3], ['1234567', 1]], [['12345678', 4], ['x', 1]],
  'convertBase64ToBlob is not', 'Uint8ClampedArray S3ServiceException Http2ServerRequest', 'sha256WithRSA2048Encryption', 'npm_config_registry hf_hub_download_failed',
  [['key abcdef01', 1], ['-ab12', 3], ['-0123456789ab', 1], [' x', 1]], [['abcdef01', 1], ['-ab12', 3], ['-0123456789abc', 1]], [['xabcdef01', 1], ['-ab12', 3], ['-0123456789ab', 1]],
  'DB_PASSWORD=hunter x', 'PGPASSWORD=hunter', 'access_token: hunter', 'AWS_SECRET_ACCESS_KEY=hunter', 'secretAccessKey=hunter', 'secretKey : hunter', 'tokenizer: hunter', 'tokens: 5',
  [['token_', 1], ['x', 40], ['=hunter', 1]], [['token_', 1], ['x', 39], ['=hunter', 1]], 'password  = hunter', 'password =  hunter', 'password\t=\u00a0hunter', 'passphrase=', 'secret== x',
  'user:   bob  password:   hunter x', 'DB_PASSWORD\t =   hunter', 'password => hunter, x', 'TOKEN := hunter', 'password === hunter', 'password ==== hunter', 'secret:= hunter', 'secret =: hunter',
  'unexpected token: TABLE', 'Unexpected  token: TABLE', 'unexpected token = x', 'using password: YES)', 'token: Required', 'token: expired.', 'token: ):', 'token: note', 'password: is).,:;!', '--watch=true --bail=1x',
  'option --token requires a value', 'Bearer token invalid', 'base64ToUint8Array uint8ArrayToBase64 isIPv4MappedIPv6', 'TestOAuth2TokenRefreshWithExpiredCredentials TestCreateOrderV2ReturnsConflict', 'CipherChaCha20Poly1305',
  "Error: Couldn't log in with password='hunter'", "The user's password='hunter' was 'x'", "Can't connect { host: 'db', password: 'hunter' }", "can't b'abc' u'x' f'y", "''' 'a' b", "x'y'z 'q", "hosts' list 'x'", "it's 'it's'", "é'a' _'b' 1'c' …'d'",
  'Invalid API key: hunter', 'api  key: x', 'DB_PASS=hunter x', 'test_pass_count = 12', 'bypass: x', 'MYSQL_PWD=hunter', 'pwd: x', 'private_key=hunter', 'access-key: hunter', 'Access Key : hunter', 'primary key: x',
  '--- FAIL: TestS3ToEC2Upload (0.01s)', 'TestMp3ToMp4Convert TestLog4j2Configuration TestK8sE2EIngress', 'testConvertsRgb8ToYuv420p10', 'xQ7kLmZw2RtYbN4pVcHs q7wmzk2rtyb4npvc ZK4QWX7RTPL2MNBV', 'a1Test2Upload3Aaaa', 'a1Test2ABCDEFGHI', 'a1Test2ABCDEFGH',
  'unauthorized: dckr' + '_pat_abcdefg-hijklmn_opqrstu-vwx is bad', 'dckr_ab_abcdefghijklmno', 'DCKR_OAT_abcdefghijklmno',
  'mysql --password hunter --user bob', '--password hunter', 'x -token\u2003hunter y', '--password --token hunter', '--password-stdin hunter', 'x --auth-token  hunter', 'x--token hunter', '---token hunter',
  'Authorization: Basic hunter x', 'basic auth failed', 'authorization: Bearer', 'x --password=hunter y', '--password=hunter', 'x\t-p=hunter', 'x ---=y', 'password: hunter2x', 'PASSWD=hunter', 'my_secret=hunter', 'the secret:hunter',
  'api_key=x', 'api-key: x', 'apikey:  x', 'token:\u00a0x', "Unexpected token '}'", 'unexpected token: }', 'Authorization: Bearer hunter', 'bearer', 'bearer  x', 'forbearer x',
  'mail to ann@example.com failed', 'ann.b+c@mail.example.co.uk: 550', 'ann@example', 'ann@1.2.3', 'vitest@4.1.4 run', '@scope/pkg@1.0.0-beta.x', 'git@example.com:a/b.git', '<ann@example.com>', 'ann@@example.com', 'ann@-x.com.', '\u00e9ann@example.org', 'ann@example.com2',
  [['a', 65], ['@example.com', 1]], [['a', 64], ['@example.com', 1]],
  // The class ends at 120 units, also inside a wide character.
  [['e', 500]], [['\u{1f600}', 100]], [['a', 1], ['\u{1f600}', 100]], [['a ', 200]], [['g', 119], ['\u{1f600}', 2]],
  ...some(cases / 2, () => text(errorPieces, 9)),
  ...some(cases / 4, () => `${text(errorPieces, 6)}\n${text(errorPieces, 6)}\n${text(errorPieces, 6)}`),
  ...some(cases / 20, () => text(errorPieces, 9).replaceAll('\n', ' ') + text(['ab', ' ', '-', '\u{1f600}', '7'], 150)),
];
const errors = errorInputs.map((recipe) => [recipe, errorClass(cook(recipe))?.toWellFormed() ?? null]);

const values: unknown[] = [
  '', ' \n', 'boom', ' text ', '\ufeff', '\u0085', 0, 1, -1, 0.5, true, false, null, [], ['x'], {}, { nested: 'x' },
];
const textFields = ['stderr', 'error', 'errorMessage', 'message', 'stdout'];
const signFields = ['is_error', 'isError', 'exit_code', 'exitCode', 'resultType'];
const events = ['PostToolUseFailure', 'PostToolUseFailure', 'PostToolUse', '', null, 5];
const response = () =>
  Object.fromEntries([
    ...some(int(3), () => [pick(textFields), int(3) ? pick(['a', 'b', 'c']) : pick(values)]),
    ...some(int(3), () => [pick(signFields), int(3) ? pick(['failure', true, 1]) : pick(values)]),
  ]);
const payloads: unknown[] = [
  {}, 'boom', 5, [], ['error'], { tool_error: 'boom', error: 'other' }, { tool_error: ' ', error: 'other' },
  { tool_error: 5, error: ['x'] }, { tool_response: 'command not found' },
  { tool_response: 'x', hook_event_name: 'PostToolUseFailure' },
  { tool_response: [{ error: 'x' }], hook_event_name: 'PostToolUseFailure' },
  ...[...textFields, ...signFields].flatMap((field) =>
    [true, 1, -1, 0, 'failure', ' '].map((value) => ({ tool_response: { stdout: 'Error: build failed', [field]: value } })),
  ),
  // The first field with a text wins, wherever it stands.
  ...textFields.map((_, i) => {
    const texts = textFields.slice(i).reverse().map((field) => [field, field]);
    return { tool_response: { is_error: true, ...Object.fromEntries(texts) } };
  }),
  ...some(cases / 2, () => ({
    hook_event_name: maybe(() => pick(events)),
    tool_error: int(6) ? undefined : pick(values),
    error: int(6) ? undefined : pick(values),
    tool_response: int(6) ? response() : pick(values),
  })),
];
const failures = payloads.map((payload) => ({ payload, out: failureText(payload) }));

// ---- Conflicts

const file = (list: string[], end: () => string): string => list.map((line) => line + end()).join('');
const signs = ['<', '|', '=', '>'];
const nearMarker = (sign = pick(signs)): string => {
  const marker = sign.repeat(7);
  return pick([marker, `${marker} HEAD`, `${marker} `, `${marker}x`, `${marker}\t`, sign.repeat(6), sign.repeat(8), ` ${marker}`]);
};
const block = (): string[] =>
  ['<', ...(int(2) ? ['|'] : []), '=', '>'].flatMap((sign) => [
    int(12) ? sign.repeat(7) + (sign === '=' ? '' : pick([' x', '', ' '])) : nearMarker(sign),
    ...some(int(2), () => pick(['"a": 1', '', nearMarker()])),
  ]);
const ends = ['\n', '\n', '\n', '\r\n', '\r\n', '\r', '\u2028', '\u2029', ''];
const twoWay = ['{', '<<<<<<< HEAD', '  "a": 1', '=======', '  "a": 2', '>>>>>>> feature', '}'];
const threeWay = ['top', '<<<<<<< HEAD', 'ours', '||||||| base', 'orig', '=======', 'theirs', '>>>>>>> feature', 'mid'];
const conflicts = [
  '', '{}\n', '{ "rule": "never write <<<<<<< HEAD by hand" }\n', '<<<<<<< HEAD\n{}\n=======\n{}\n',
  'a\u2028<<<<<<< HEAD', '\r>>>>>>>\r', '<<<<<<<\rx', '<<<<<<< a\n=======\n>>>>>>> b\r', '<<<<<<<\n=======\n>>>>>>>\r',
  '<<<<<<<\n1\n=======\r\r\n2\n=======\r\n3\n>>>>>>>',
  file(twoWay, () => '\n'), file(twoWay, () => '\r\n'),
  file([...threeWay, ...threeWay.slice(1)], () => '\n'), file([...threeWay, ...twoWay], () => '\n'),
  ...some(cases / 3, () => {
    const end = pick(ends.slice(0, 5));
    const list = [...some(int(2), () => 'top'), ...block(), ...some(int(2), () => 'mid'), ...(int(2) ? block() : [])];
    return file(list, () => (int(20) ? end : pick(ends)));
  }),
  ...some(cases / 3, () => file(some(int(4), () => nearMarker()), () => pick(ends))),
].map((input) => ({ text: input, has: hasConflictMarkers(input), sides: splitConflictSides(input) }));

// ---- Patches

const PATCH = file([
  '*** Begin Patch', '*** Update File: db/001.sql', '-old line', '+ALTER TABLE users;', '*** Add File: src/new.ts', '+x = 1;',
  '*** Delete File: old.ts', '*** Update File: a.ts', '*** Move to: b.ts', '@@', '+moved', '*** Update File: db/001.sql', '*** End Patch',
], () => '\n');
const headers = ['*** Add File: a.ts', '*** Update File: src/x y.ts', '*** Update File: a.ts', '*** Delete File: b', '*** Move to: c'];
const patchLines = [
  ...headers,
  '*** Add File:', '*** Add File: ', '*** Add File:  ', '*** Add File:   d', '*** Add File: \t', '*** Add File: \u2028', '*** Add File:x',
  '***  Add File: x', ' *** Add File: x', '*** add file: x', '*** Add File: e\u2028f', '*** Add File: g\u2029',
  '*** Add File: \u00e9\u{1f600}\u00a0', '*** Begin Patch', '*** Begin Patch', '*** Begin Patch x', '*** End Patch',
  '+added', '+', '++ x', '+++ b/x', '+++', '-gone', '@@', ' same', ' +no',
];
const patchEnds = ['\n', '\n', '\n', '\r\n', '\r\n', '\r', '  \n', '\r\r\n', '\u2028', ''];
const patchText = (max: number): string => file(some(int(max + 1), () => pick(patchLines)), () => pick(patchEnds));
const patches = [
  '', PATCH, '*** Begin Patch\r\n*** Update File: src/x.ts  \r\n+y\r\n*** End Patch\r\n', ...patchLines,
  ...some(cases / 2, () => patchText(6)),
].map((input) => [input, parsePatch(input)]);

const begun = (): string =>
  `${pick(['', '', 'x\n', ' '])}*** Begin Patch${pick(patchEnds)}${pick(headers)}\n${patchText(3)}`;
const toolValues: (() => unknown)[] = [
  begun, begun, begun, () => patchText(4), () => patchText(4),
  () => 'git status', () => '', () => 5, () => null, () => [PATCH], () => ({ patch: PATCH }),
];
const toolInput = () =>
  Object.fromEntries(some(1 + int(3), () => [pick(['patch', 'command', 'input', 'command', 'content']), pick(toolValues)()]));
const bare = '*** Update File: src/x.ts\n+y';
const calls: { name?: unknown; input?: unknown }[] = [
  {}, { name: 'apply_patch' }, { name: 'apply_patch', input: PATCH }, { name: 'apply_patch', input: [PATCH] }, { input: null },
  { name: 'apply_patch', input: { command: PATCH } }, { name: 'apply_patch', input: { patch: PATCH } },
  { name: 'Edit', input: { command: PATCH } },
  { name: 'apply_patch', input: { command: bare } }, { name: 'Bash', input: { command: bare } },
  { name: 'apply_patch', input: { input: '*** Move to: c', command: '*** Move to: b', patch: '*** Move to: a' } },
  { name: 'apply_patch', input: { input: '*** Move to: c', command: '*** Move to: b', patch: 'x' } },
  { name: 'Bash', input: { command: 'npx vitest run' } }, { name: ['apply_patch'], input: { patch: '*** Move to: x' } },
  { name: 'apply_patch', input: { command: '*** Begin Patch\n*** End Patch' } },
  { name: 5, input: { patch: '*** Begin Patch\n*** End Patch', command: 7, input: PATCH } },
  { name: 'Bash', input: { command: `x\r*** Begin Patch \t\u2028${PATCH}` } },
  { name: 'Bash', input: { command: 'cat <<E\n *** Begin Patch\n*** Add File: x' } },
  ...some(cases / 2, () => ({
    name: pick(['apply_patch', 'Edit', 'Bash', undefined, null]), input: int(20) ? toolInput() : pick([null, PATCH, undefined]),
  })),
];
const tools = calls.map((call) => ({ ...call, out: patchFromToolInput(call.name, call.input) }));

// ---- Keywords

const parts = [
  'use', 'Leave', 'Guard', 'HTML', 'Parser', 'v2', 'Beta', 'X', 'a', 'of', 'The', '1', 'read', 'Only', 'URL', 's',
  '\u212a', '\u00e9', '\u0130',
];
const joints = ['', '', '', '/', '.', '-', '_', ' ', ' '];
const identifier = (max: number): string => some(int(max + 1), () => pick(parts) + pick(joints)).join('');
const query = () => ({
  file: maybe(() => identifier(6)),
  command: int(2) ? undefined : identifier(5),
  keyword: int(2) ? undefined : identifier(5),
});
const needle = (): string => (int(4) ? some(1 + int(2), () => pick(parts).toLowerCase()).join(' ') : identifier(3));
/** Some neighbouring words of the query, so that many patterns match. */
const within = (q: ReturnType<typeof query>): string => {
  const cut = pick(['$1$2', '$1 $2']);
  const found = (pick([q.file, q.command, q.keyword]) ?? '').replace(/([a-z0-9])([A-Z])/g, cut).split(/[^A-Za-z0-9]+/);
  const from = int(found.length);
  return found.slice(from, from + 1 + int(3)).join(pick([' ', '-'])).toLowerCase();
};
const pairs: [string, object][] = [
  ['windows', { keyword: 'Windows path bug' }], ['linux', { keyword: 'Windows path bug' }], ['windows', {}],
  ['', { file: 'a' }], ['', { keyword: '' }], ['a', { file: 'src/a.ts' }], ['the', { command: 'the test' }],
  ['subagent', { file: 'src/agents/subagent-runner.ts' }], ['cat', { file: 'src/category.ts' }],
  ['read only', { file: 'src/lessons/read-only-mode.ts' }], ['read only', { command: 'read the only docs' }],
  ['guard', { file: 'src/lib/useLeaveGuard.ts' }], ['useblocker', { file: 'src/lib/useBlocker.ts' }],
  ['company selector', { file: 'src/ui/InvoiceCompanySelector.tsx' }], ['ompan', { file: 'src/ui/InvoiceCompanySelector.tsx' }],
  ['parser', { file: 'src/HTMLParser.ts' }], ['url', { file: 'src/parseURL.ts' }], ['art', { keyword: 'please start the server' }],
  ['ts git', { file: 'x.ts', command: 'git add' }], ['git ts', { file: 'x.ts', command: 'git add' }],
  ['add fix', { command: 'git add', keyword: 'fix' }], ['key', { keyword: '\u212aey' }], ['key', { file: '\u212aey' }],
  ['state of the art', { keyword: 'state of the art' }],
  ...some(cases / 2, (): [string, object] => [needle(), query()]),
  ...some(cases / 2, (): [string, object] => {
    const q = query();
    return [within(q), q];
  }),
];
const keywords = pairs.map(([pattern, q]) => [pattern, q, keywordMatches(pattern, q)]);
const signals = [
  '', 'the', 'a', 'filterOption cast', 'tok0 tok1 tok2 tok3 tok4', 'tok0 tok1 tok2 tok3 tok4 tok5', 'a b c d e f g h to of in and or for',
  'state of the art', 'x ray', 'gitCommit', 'git  commit', '-git-', '\u212aey map', 'caf\u00e9 bar',
  ...some(cases / 3, () => some(1 + int(12), () => pick(words)).join(pick([' ', '-', '  ']))),
].map((pattern) => [pattern, signal.isLowSignalKeyword(pattern), signal.keywordNeedleLosesTokens(pattern)]);

// ---- Old line markers

const markerPieces = [
  'See L1', 'See L22, L3', 'See ', 'see L1', 'See\u00a0L4', 'L12', 'L', ', ', ',', ' , ', '(L1)', '(L1, L2)', '(L)', '(L1 L2)', '( L1)',
  '[L3]', '[L3 , L4]', '[L5', ']', '.', ' ', ' ', '\n', '\u00a0', '\u0085', '(also relevant x)', '(also relevant', '(also relevant (y) z)',
  '(Also relevant x)', ')', 'x', 'Do X', '\u00e9', '(CWE-78)', '_', '\u{1f600}',
];
const markers = [
  'Do the thing. See L128', 'Audit the output map \u2014 one canonical. See L128.', 'Do the thing. See L140, L149',
  'Implement global mode in one pass. (L174)', 'Use CWE-78 (L5).', 'Use CWE-78 [L5].', 'Use one helper for skill names. [L161, L208]',
  '(also relevant \u2014 primary in `fixtures`) Mock fixtures must include plugins.', 'Never use `!= null`; the lint gate rejects it.',
  'First clause (L92, L163), then the rest.', 'Never interpolate `${{ ... }}` directly into `run:` bodies.',
  'Validate shape (e.g. `case "$VERSION" in *) exit 1 ;; esac`) before use.', 'Use the helper [L161] for skill names.',
  '(L1)', 'a(also relevant x)b', 'x See L1 See L2.. See L3', 'Keep a note (also see the docs).',
  ...some(cases / 2, () => text(markerPieces, 7)),
].map((rule) => [rule, stripLegacyMarkers(rule)]);

const constants = {
  open: ruleLine.RECALL_BLOCK_OPEN,
  close: ruleLine.RECALL_BLOCK_CLOSE,
  payload: ruleLine.MAX_RECALL_PAYLOAD_CHARS,
  keywordTokens: signal.MAX_RECOMMENDED_KEYWORD_TOKENS,
};
save({
  constants, terms, queries, scores, logs, lines, clamps, caps, keys, diffs, errors, failures, conflicts, patches, tools, keywords, signals,
  markers,
});
