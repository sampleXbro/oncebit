// Writes linear.json: which patterns the linear matcher of the host accepts, what they match
// and how much work every match costs. See host.mjs for the usage.
import { cases, load, random, save } from './host.mjs';

const { compileNfa } = await load('lessons/regex-linear/nfa-compile');
const { parseRegex } = await load('lessons/regex-linear/parse');
const { shortestMatch } = await load('lessons/regex-linear/shortest-match');
const { getCommandMatcher, isSafeRegexPattern } = await load('lessons/regex-safety');
const { COMMAND_PROBE_CORPUS, isBroadCommandPattern } = await load('lessons/command-pattern-breadth');

const { int, pick, text } = random(11);
const PLENTY = 1_000_000;

const inputs = new Map<string, number>();
const numbered = (input: string): number => {
  if (!inputs.has(input)) inputs.set(input, inputs.size);
  return inputs.get(input)!;
};

/** [match, work spent] */
const run = (pattern: string, input: string, budget: number): [number, number] => {
  const work = { remaining: budget };
  const hit = getCommandMatcher(pattern).test(input, work);
  return [Number(hit), budget - work.remaining];
};

/**
 * [pattern] when it is refused, else [pattern, broad, runs]. A run is six numbers: the input,
 * the match and its work, then a smaller budget with the match and work under that one.
 */
const check = (pattern: string, texts: string[]): unknown[] => {
  if (!isSafeRegexPattern(pattern)) return [pattern];
  const runs = texts.flatMap((input) => {
    const [hit, spent] = run(pattern, input, PLENTY);
    const small = pick([spent, Math.max(1, spent - 1), 1 + int(spent), 1 + int(spent)]);
    return [numbered(input), hit, spent, small, ...run(pattern, input, small)];
  });
  return [pattern, Number(isBroadCommandPattern(pattern)), runs];
};

// The first part comes from the host's own tests.
const known: [string, string[]][] = [
  ['git commit', ['git commit -m x', 'git status', 'do git commit now', '']],
  ['^pnpm test:e2e', ['pnpm test:e2e', 'run pnpm test:e2e', 'pnpm test']],
  ['^pnpm test$', ['pnpm test', 'pnpm test --watch', ' pnpm test']],
  ['(npm|pnpm) root -g', ['npm root -g', 'pnpm root -g', 'yarn root -g']],
  ['https?://', ['http://x', 'https://x', 'ftp://x', 'see https://y']],
  ['sed.*SKILL\\.md', ['sed -i x SKILL.md', 'sed SKILLxmd', 'SKILL.md']],
  ['rg -n.*src/index\\.ts|rg -n.*src/lessons\\.ts', ['rg -n foo src/index.ts', 'rg -n x src/lessons.ts', 'rg src/other.ts']],
  ['[a-z]+/[a-z]+', ['src/lib', 'ABC/DEF', 'a/b', 'nope']],
  ['\\d{2,4}-\\d+', ['12-3', '1-3', '12345-6', '99-100']],
  ['a+b', ['aaab', 'b', 'aaa', 'xab']],
  ['(a+)+$', ['aaa', 'aaab', '', `${'a'.repeat(60)}!`]],
  ['(a|aa)+$', ['aaaa', 'aaab', 'a', `${'a'.repeat(60)}!`]],
  ['a+a+$', ['aa', 'a', 'aaa', `${'a'.repeat(60)}!`]],
  ['colou?r', ['color', 'colour', 'colouur']],
  ['foo\\b', ['foo', 'foobar', 'a foo b']],
  ['\\bword\\b', ['a word b', 'wordy', 'sword']],
  ['[^x]+y', ['aay', 'xy', 'y']],
  ['g(re|ar)y', ['grey', 'gary', 'gry']],
  ['a{3}', ['aaa', 'aa', 'aaaa']],
  ['a{2,}b', ['aab', 'ab', 'aaaab']],
  ['a{0,2}c', ['c', 'ac', 'aac', 'aaac']],
  ['x\\ty', ['x\ty', 'x y']],
  ['a\\nb', ['a\nb', 'ab']],
  ['\\r\\f\\v', ['\r\f\v', 'rfv']],
  ['\\D+', ['abc', '123', 'a1']],
  ['\\W', ['!', 'a', ' ', 'é']],
  ['\\S+', ['abc', '   ', ' a ', '\u00a0\ufeff', '\u0085']],
  ['[\\d]+', ['12', 'ab', '1a']],
  ['[^a-z]+', ['ABC', 'abc', 'A1']],
  ['[a\\-z]+', ['a-z', 'b', '-']],
  ['[]]', [']', 'x']],
  ['(?:ab)c', ['abc', 'ac']],
  ['(?<name>ab)+c', ['ababc', 'c', 'abc']],
  ['a*?b', ['b', 'aaab', 'a']],
  ['a+?b', ['ab', 'b']],
  ['a??b', ['b', 'ab']],
  ['a{1,3}?b', ['ab', 'aaab', 'b']],
  ['a.b', ['axb', 'a\nb', 'ab', 'a\rb', 'a\u2028b', 'a\u2029b', 'a😀b', 'aéb']],
  ['a..b', ['a😀b', 'axb']],
  ['x|', ['x', '', 'y']],
  ['\\w+', ['abc_1', '   ', '!a!']],
  ['a\\0b', ['a\0b', 'ab']],
  ['\\Bx', ['ax', 'x', ' x', 'axb']],
  ['[\\.-\\/]+', ['./', 'a', '/.']],
  ['a{0}b', ['b', 'ab', 'c']],
  ['a{1}b', ['ab', 'b', 'aab']],
  ['\\uZZ', ['uZZ', 'a', '\0ZZ']],
  ['\\x61', ['a', 'x61', 'x', 'ba']],
  ['\\u0061', ['a', 'u0061', 'A']],
  ['[\\x61-\\x63]+', ['abc', 'ABC', 'a1']],
  ['[\\b]', ['\b', 'b', '']],
  ['\\xZZ', ['xZZ', 'a']],
  ['x$', ['x', 'x\n', 'xy', 'ax']],
  ['\\cA', ['\x01', 'cA', '']],
  ['\\cZ', ['\x1a', 'cZ']],
  ['git\\s+commit', ['git   commit', 'git status']],
  ['\\bmake\\b.*\\bbuild\\b', ['time make -j8 build', 'make', 'makes a build']],
  ['\\bgit\\b.*\\bcommit\\b', ['git -C packages/app commit -m x', 'digit commit']],
  ['.*x.*x.*x.*x.*x.*x$', [`${'x'.repeat(80)}y`, 'xxxxxx']],
  ...['.*', ' ', '.', '^', '$', '\\s', 'x*', '\\w', '[a-z]', '(git)?', '\\brm\\b', '\\bgit\\b', 'pnpm (test|lint)', '>', 'sed|cat', '\\b(vitest|test)\\b', ' --global']
    .map((p): [string, string[]] => [p, ['', 'rm -rf dist']]),
  // Ten and eleven of the twenty probes, then eleven of which two cost more than a probe may.
  ...['^$', '[td]$', '[ts]$', '.{0,498}[ts]$'].map((p): [string, string[]] => [p, ['', 'npm install --global typescript']]),
  ...['(a)\\1', '\\k<n>x', '(?=foo)bar', '(?!foo)bar', '(?<=foo)bar', '(?<!foo)bar', '(', 'a)b', '*abc', 'a\\', 'a{1,100000}', '[a-z', '\\c1', '\\u{1F600}', 'x[\\u{41}]']
    .map((p): [string, string[]] => [p, []]),
  // Corners of the parser.
  ['', ['', 'x']],
  ['{2}x', ['{2}x', 'xx']],
  ['a{2}{3}', ['aa{3}', 'aaaaaa']],
  ['a{3,1}b', ['aaab', 'ab']],
  ['a{,2}', ['a{,2}', 'aa']],
  ['a{}{2', ['a{}{2', 'a']],
  ['a{2,3,4}', ['a{2,3,4}', 'aaa']],
  ['a{ 2}|a{2 }', ['a{ 2}', 'a{2 }', 'aa']],
  ['a{٣}', ['a{٣}', 'aaa']],
  ['a{002,0003}b', ['aab', 'ab', 'aaaab']],
  ['a{2}?b{1,}?c', ['aabbc', 'abc']],
  ['(ab{2}){2}', ['abbabb', 'abbab']],
  ['(){0}|(a{1000}){0}b', ['b', '']],
  ['^*a|\\b+b|$?c|\\B{2}d', ['xa', 'xb b', 'c', 'dd']],
  ['(^a|b$)+', ['ab', 'ba', 'a', 'xb']],
  ['a\\b\\B', ['a', 'a ']],
  ['[b-a]|[^b-a]c', ['a', 'bc']],
  ['[a-\\d]', ['a', 'b', 'd', 'e', '5', '-']],
  ['[\\d-z]', ['5', '-', 'y', 'z']],
  ['[\\d-a-c]', ['5', '-', 'b', 'c']],
  ['[a-]|[-b]', ['-', 'b', 'a', 'c']],
  ['[a-c-e]', ['b', 'd', '-', 'e']],
  ['[^]a]', ['xa]', 'a]']],
  ['[^^]', ['^', 'a']],
  ['[\\]\\\\]+', ['\\]', 'x']],
  ['[\\1\\k\\B\\8]+', ['1', 'k', 'B', '8', '\x01']],
  ['[\\cA\\x4\\u004]', ['\x01', '4', 'x', 'u', 'c']],
  ['\\07\\x\\u', ['\x007xu', '\x07xu']],
  ['\\p{2}\\-\\/\\é', ['pp-/é', 'p{2}-/é']],
  ['\\x6|\\u12', ['x6', 'u12', '\x06']],
  ['😀*x', ['😀x', '😀😀x', 'x']],
  ['[😀]', ['😁', '😀', 'x']],
  ['^\\ud83d\\ude00$', ['😀', '😁']],
  ['^.$', ['😀', 'é', '\n', '']],
  ['(?<a b>x)(?<n>)(?<a)b>y)', ['xy', 'x']],
  ['|a||', ['', 'b']],
  ['a||b', ['', 'b']],
  ['((a)|(b|(c)))*d', ['abcd', 'abc']],
  ['((a*)*)*b', ['aaab', 'aaa']],
  ['(a|b|c|d)(e|f|)+$', ['aeef', 'xd', 'dg']],
  ['a\nb\u2028', ['a\nb\u2028']],
  ...['a**', 'a*??', 'a???', 'a|*', '+', ')', '())', '(()', '[', '[^', '[a-', '[\\', '[a-\\', '[\\c]', '[\\u{]', '\\', '\\c', '\\8', '\\k', '\\u{', '(?', '(?)', '(?:', '(?:a', '(?i:a)', '(?-i:a)', '(?#a)', '(?P<n>a)', '(?<n', '(?<n>', '(?<>a)', '(?<1>a)', '(?<_a>x)', '(?<é>x)', '(?<']
    .map((p): [string, string[]] => [p, []]),
];

// Any order of pieces: much of it is refused.
const pieces = [...'aabbc1_- .,^$||', '(', '(', ')', ')', ')', '[', '[^', ']', ']', '{', '}', '*', '+', '?', '\\', '{2}', '{1,2}', '{0}', '{2,}', '{0,3}?', '{3,1}', '(?:', '(?<n>', '(?=', '(?<', '\\b', '\\B', '\\d', '\\D', '\\w', '\\W', '\\s', '\\S', '\\n', '\\x61', '\\u0062', '\\x4', '\\u00', '\\cA', '\\c', '\\0', '\\1', '\\k', '\\.', '\\]', 'a-c', '-', '[a-c]', '[^a]', '[\\d-', '[\\s\\S]', '😀', 'é'];

// Always complete groups and classes.
const literals = [...'aaabbbcc1_- ./', '\\.', '\\/', '\\-', '😀', 'é', '"', '\\n'];
const sets = ['.', '.', '\\d', '\\D', '\\w', '\\W', '\\s', '\\S', '[abc]', '[^abc]', '[a-c1]', '[^\\s]', '[\\w.-]', '[]', '[^]', '[😀]', '[\\d-z]', '[c-a]', '[a-\\d]', '[^\\W_]', '[\\b]'];
const signs = ['*', '*', '+', '+', '?', '?', '*?', '+?', '??', '{2}', '{0}', '{1,}', '{0,2}', '{2,3}?', '{3,1}', '{,2}', '{'];
const times = (n: number, make: () => string, between = ''): string => Array.from({ length: n }, make).join(between);
const atom = (depth: number): string => {
  const kind = int(12);
  if (kind < 5) return pick(literals);
  if (kind < 7) return pick(sets);
  if (kind < 8) return pick(['^', '$', '\\b', '\\b', '\\B']);
  return depth === 0 ? pick(literals) : `${pick(['(', '(', '(?:', '(?<n>'])}${either(depth - 1)})`;
};
const either = (depth: number): string => times(pick([1, 1, 1, 2, 3]), () => times(int(5), () => atom(depth) + (int(3) === 0 ? pick(signs) : '')), '|');
const shortText = (): string => text([...'aaaabbbbcccA1__-- ./"', '\n', '\u2028', '😀', '😁', 'é', '\b', '\x01', '{', '}', '2'], 12);

// Triggers as people write them, and commands.
const programs = ['git', 'npm', 'pnpm', 'npx', 'node', 'cargo', 'docker', 'vitest', 'tsc', 'rm', 'gh', 'python3', 'eslint', 'make', 'curl'];
const actions = ['commit', 'add', 'push', 'install', 'test', 'run', 'build', 'publish', 'status', 'rebase', 'stash', 'exec', 'release'];
const flags = ['-m', '--force', '--no-verify', '-rf', '--global', '--json', '-C', '-u', '--coverage', '--amend'];
const files = ['src/index.ts', 'README.md', 'dist/', 'tests/a.test.ts', '"a b.json"', 'origin', 'HEAD~1', 'é.md', '😀.txt', '1 2'];
// Every case draws from two words of a kind, so that triggers and commands meet.
let words: string[][] = [];
const [p, a, f] = [0, 1, 2].map((kind) => () => pick(words[kind]!));
const triggers = [
  () => `\\b${p()} ${a()}\\b`, () => `\\b${p()}\\b.*\\b${a()}\\b`, () => `^${p()} ${a()}`, () => `${p()} (${a()}|${a()})`,
  () => `(${p()}|${p()}) ${a()}`, () => `${p()}\\s+(${a()}|${a()})\\b`, () => `${p()}.*${f()}\\b`, () => `${p()}[^|]*${f()}`,
  () => `\\b${p()}\\s+-[a-zA-Z]*f`, () => `^${p()} (${a()}|${a()})$`, () => `(^|[;&|]\\s*)${p()}\\b`, () => '>\\s*\\S+\\.(json|md)',
  () => `${p()} ${a()}( --?\\w+)* ${f()}`, () => `\\b(${p()}|${p()}|${p()})\\b`, () => `${p()}[\\s\\S]{0,20}${f()}`, () => `${p()} ${a()}( |$)`,
  () => `${p()} ${f()}`, () => a(), () => `${p()}@?\\d* ${a()}`, () => `${a()} https?://`, () => `${p()} ${a()}.*\\.md\\b|${a()} [a-z]+/`,
];
const oneCommand = (): string => [int(5) ? '' : pick(['sudo ', 'CI=1 ', 'time ']), p(), ' ', a(), times(int(4), () => ` ${int(2) ? f() : pick(files)}`)].join('');
const command = (): string => times(pick([1, 1, 1, 2, 3]), oneCommand, pick([' && ', '; ', ' | ', ' > ', '\n']));
const trigger = (): string => {
  words = [programs, actions, flags].map((list) => [pick(list), pick(list)]);
  return pick(triggers)();
};

const three = (make: () => string): string[] => [make(), make(), make()];
const made = Array.from({ length: cases }, () => [
  check(text(pieces, 8), three(shortText)),
  check(either(3), three(shortText)),
  check(trigger(), three(command)),
]).flat();

/** Every UTF-16 unit that a one-unit pattern takes, as from, to, from, to… */
const taken = (pattern: string): number[] => {
  const { test } = compileNfa(parseRegex(pattern)).states.flatMap((s: { chars: { test: (c: string) => boolean }[] }) => s.chars)[0];
  const ranges: number[] = [];
  for (let unit = 0, inside = false; unit <= 0x10000; unit += 1) {
    const hit = unit < 0x10000 && test(String.fromCharCode(unit));
    if (hit !== inside) ranges.push(hit ? unit : unit - 1);
    inside = hit;
  }
  return ranges;
};
const members = ['a', 'z', '0', '-', '-', '^', '\\d', '\\D', '\\w', '\\W', '\\s', '\\S', '\\b', '\\-', '\\]', 'é', '\\uffff', '\\x00', '\\cA', '😀', '0-9', 'a-f', 'e-z', '\\x20-\\x7e', '\\u0100-\\uffff', '\\u00ff', 'z-a', '\\t', '\\n', '\u2028'];
const classes = ['a', '\\0', '\\t', '\\n', '\\v', '\\f', '\\r', '\\e', '\\cz', '\\uffff', '.', '\\d', '\\D', '\\w', '\\W', '\\s', '\\S', '[]', '[^]', '[^\\d\\D]', '[\\s\\S]', '[\\0-\\uffff]', '[b-cf-a]'];
classes.push(...Array.from({ length: 30 + cases / 10 }, () => `[${pick(['', '^'])}${text(members, 5)}]`));

/** Long texts are kept as [piece, times]. */
type Long = [string, number][];
const long = (parts: Long): string => parts.map(([piece, count]) => piece.repeat(count)).join('');
const limits: Long[] = [
  [['a', 1000]], [['a', 1001]], [['é', 1000]], [['😀', 500]], [['😀', 500], ['a', 1]],
  ...['a{1000}', 'a{1000}b', 'a{999}b', 'a{1001}', 'a{1,1001}', 'a{1001,}', '(){900}', '(){1000}', '(){1000}|', '\\b{1000}', '[a]{1000}', '.{999}$', 'a{998,}', 'a{999,}', 'a{0,499}b', 'a{0,500}', 'a{0,501}', '(a?){500}', '(a?){501}', '(a{999}b)+', '(a{998}b)+', '(a{998})?b', '(a{998})+b', '(a{998}|b)', '(a{997}|b)', '(a{1000}){1000}', '((a{1000}){1000}){0}b', '((a{0}){1000}){1000}', '(a+){666}ab', '(a+){667}', 'x{1000}{1000}',
    // Refused for the count alone: the group is never built.
    '(a{1000}){0}b', '(a{1001}){0}b', '(a{1,1001}){0}b', '(a{1001,}){0}b', '(a{1001,5}){0}b']
    .map((pattern): Long => [[pattern, 1]]),
  [['a{1000}', 10]], [['(){1000}', 5]], [['a{1,100}', 10]], [['a{1,99}', 10]],
  // A count beyond the largest number is infinite, so it means "no maximum".
  [['a{1,', 1], ['9', 309], ['}b', 1]], [['a{1,', 1], ['9', 308], ['}b', 1]], [['a{', 1], ['9', 309], ['}b', 1]], [['a{', 1], ['0', 400], ['2}b', 1]],
  [['(', 500], [')', 500]], [['(', 501], [')', 500]], [['(', 1000]], [['(', 499], ['a', 1], [')', 499]], [['(?:', 249], ['a', 1], [')', 249]],
  [['(', 333], [')*', 333]], [['(|', 333], [')', 333]], [['(|a', 200], [')*', 200]], [['(', 333], ['a)', 333]], [['(a', 249], ['b)', 249]], [['(a', 249], [')?', 249]], [['(', 333], [')+', 333]],
  // Refused for the length alone.
  [['[', 1], ['a', 998], [']', 1]], [['[', 1], ['a', 999], [']', 1]], [['[', 1], ['😀', 499], [']', 1]], [['[', 1], ['😀', 500], [']', 1]],
  [['[^', 1], ['\\s', 240], [']{250}', 1]], [['{', 1000]], [['|', 998]], [['|', 999]], [['a|', 332], ['a', 1]], [['a|', 333], ['a', 1]],
];

// Long commands: the budget of a whole recall ends here.
const heavy: [string, Long, number][] = [
  ['a{1,100}b', [['a', 30_000], ['b', 1]], 5_000_000],
  ['a{999}b', [['a', 30_000]], 50_000],
  ['a+b', [['a', 30_000]], 5_000_000],
  ['.*x.*x.*x.*x.*x.*x$', [['x', 5_000], ['y', 1]], 5_000_000],
  ['\\bgit commit\\b', [['echo 1; ', 5_000], ['git commit', 1]], 5_000_000],
  ['[^\\n]*\\bpush\\b', [['git status && ', 2_000], ['push', 1]], 5_000_000],
];

save({
  known: known.map(([pattern, texts]) => check(pattern, texts)),
  made,
  inputs: [...inputs.keys()],
  units: classes.map((pattern) => [pattern, taken(pattern)]),
  shortest: [...new Set([...known, ...made].map(([pattern]) => pattern as string))].map((pattern) => [pattern, shortestMatch(pattern)]),
  // [pattern] when it is refused, else [pattern, match, work].
  limits: limits.map((parts) => (isSafeRegexPattern(long(parts)) ? [parts, ...run(long(parts), 'aaaab', PLENTY)] : [parts])),
  heavy: heavy.map(([pattern, parts, budget]) => [pattern, parts, budget, ...run(pattern, long(parts), budget)]),
  corpus: COMMAND_PROBE_CORPUS,
});
