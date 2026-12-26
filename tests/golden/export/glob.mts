// Writes glob.json: what AgentsMesh answers for file globs and for paths made project-relative.
// Usage: see host.mjs. CASES=60000 makes a wide round for a local check.
import { mkdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { attempt, cases, load, random, save } from './host.mjs';

const { parseGlob } = await load('lessons/glob-parse');
const { getGlobMatcher, unsafeGlobFinding } = await load('lessons/glob-safety');
const { GLOB_PROBE_PATHS, globNarrowness, isBroadFileGlob, isCatchAllGlob, isNegatedGlob } = await load('lessons/glob-breadth');
const { missingGlobState } = await load('lessons/file-glob-liveness');
const { projectRelativeGlob } = await load('lessons/trigger-file-glob');
const { normalizeRecallFile } = await load('lessons/normalize-query-file');
const picomatch = createRequire(join(process.cwd(), 'package.json'))('picomatch');
const r = random(20261223);
const many = <T,>(count: number, make: (i: number) => T): T[] => Array.from({ length: count }, (_, i) => make(i));

// ---- Globs: the reason of a refusal, breadth, and matches with the work they cost.
const PLAIN = ['a', 'b', 'ab', '.', '.a', 'x.ts', '*', '*', '?', '[ab]', '[a-c]', '[^b]', '[.]', '[^a-y]', '*.*', '{a,b}', '{,a}', '{a,.b}', '{a,b/c}', '{a,{b,.}}', '{*,a}', '{a,*}', '{a/*,b}', '{**/a,b}', '*.', '.*', 'a*', '*a', '/', '+', '@', '$', '#', '!', ',', '}', '\u00e9', 'e\u0301', '😀', '[😀]', '[\u00e9-ü]', '??', ' ', '..', '-', '^', ':'];
const HOSTILE = ['**', '***', '[', ']', '{', '[]', '[^]', '[!a]', '[[:a:]]', '[c-a]', '[b/a]', '[a-]', '[-a]', '[*]', '[**]', '[{a,b}]', '[a]+', '{a,b}+', '[/(]', '+(a)', '(a|b)', '|', ')', '"', '\t', '\\', './', '//', '{a}', '{1..3}', '[(|)]', '[^)]', '[😀-😁]', '{,}', '{[}],a}', '{.*,a}', '{[,],b}', '?'.repeat(9), '*a'.repeat(9), '{a,b}'.repeat(4), '{a,{b,{c,*}}}'];
const FILL = ['a', 'b', 'ab', 'c', '.', '-', '\u00e9', '😀', '\u0301', '*'];
const NAMES = ['a', 'b', 'ab', '.a', 'a.b', 'ba', 'x.ts', 'c', '.b.ts', 'a+b', 'a.', '[ab]', 'a,b', '{a,b}', '.', '..', '', '\u00e9', '😀', '\ud83d\ude01b', 'e\u0301.ts'];

const glob = (): string => {
  const piece = (): string => r.pick(r.int(9) === 0 ? HOSTILE : PLAIN);
  const segment = (): string => (r.int(5) === 0 ? '**' : many(1 + r.int(3), piece).join(''));
  return r.pick(['', '', '', '', '', '', '', '!', './', '../']) + many(1 + r.int(4), segment).join('/');
};
/** A path with a fair chance to match: groups are chosen and wildcards filled in. */
const filled = (pattern: string): string => {
  let text = pattern.replace(/^!/, '').replace(/^\.\//, '');
  for (let n = 0; n < 4; n++) text = text.replace(/\{([^{}]*)\}/g, (_, body) => r.pick(body.split(',')));
  const wild = (m: string, body?: string): string => (body === undefined ? r.text(FILL, m === '?' ? 1 : 3) : r.pick([m, ...body, ...body]));
  return text.split('/').flatMap((s) => (s === '**' ? many(r.int(3), () => r.pick(NAMES)) : [s.replace(/\[([^\]]*)\]|\*|\?/g, wild)])).join('/');
};
const path = (pattern: string): string => {
  if (r.int(4) === 0) return many(1 + r.int(4), () => r.pick(NAMES)).join('/');
  const letters = [...filled(pattern)];
  if (r.int(4) === 0) letters.splice(r.int(letters.length + 1), r.int(2), r.pick(['/', '..', '/..', '.', 'b', '\u0301', 'x', '//', '']));
  const text = letters.join('');
  return r.int(8) === 0 ? text.normalize('NFD') : text;
};

const AMPLE = 1e9;
const spend = (pattern: string, file: string, remaining: number): [number, number] => {
  const budget = { remaining };
  return [getGlobMatcher(pattern).test(file, budget) ? 1 : 0, budget.remaining];
};
/** [path, hit, cells used, small budget, hit with it, what is left of it] */
const run = (pattern: string, file: string): unknown[] => {
  const [hit, left] = spend(pattern, file, AMPLE);
  const used = AMPLE - left;
  if (getGlobMatcher(pattern).test(file) !== (hit === 1)) throw new Error('a budget changed the answer');
  const small = r.pick([r.int(used + 2), used - 1, used, used + 1, -3]);
  return [file, hit, used, small, ...spend(pattern, file, small)];
};
const describe = (pattern: string, paths: string[]): unknown[] => {
  const flags = [isNegatedGlob(pattern), isBroadFileGlob(pattern), isCatchAllGlob(pattern), picomatch.scan(pattern).isGlob];
  const reason = parseGlob(pattern);
  const matcher = getGlobMatcher(pattern);
  const about = [pattern, typeof reason === 'string' ? reason.toWellFormed() : null, globNarrowness(pattern), flags.map(Number).join('')];
  return matcher === null ? about : [...about, paths.map((file) => run(pattern, file))];
};

const known: Record<string, string[]> = {
  'src/**/*.ts': ['src/a/b/c.ts', 'src/c.ts', 'lib/c.ts', 'src/c.tsx', 'src', 'src/.ts', 'src/../a.ts'],
  '**/*.md': ['README.md', 'docs/a/b.md', '.changeset/x.md', '.md', '../a.md'],
  '.github/workflows/*.yml': ['.github/workflows/ci.yml', '.github/workflows/sub/ci.yml'],
  'src/{a,b}/**': ['src/a/x.ts', 'src/b', 'src/c/x.ts', 'src/a/'],
  '*.{ts,tsx}': ['a.tsx', 'a.ts', 'a.js', '.ts'],
  'src/targets/*/{hooks-format,importer}.ts': ['src/targets/claude-code/importer.ts', 'src/targets/claude-code/linter.ts'],
  '**': ['.env', '', 'a//b', '/', '..', '.', 'a/..', '/a'],
  '*': ['.env', 'a/b', '..', '.', '...', '*'],
  '.*': ['.env', '..', '.', 'a'],
  '*.*': ['a.b', 'a.', '.a', '.', '..', 'a.bc', '...'],
  '**/*.*': ['a.b', 'x/a.', 'x/.a', 'LICENSE', 'x/y/a.bc'],
  '!*.*': ['a.', 'a.b'],
  '.env*': ['.env.local', '.env', 'env'],
  './src/x.ts': ['src/x.ts', './src/x.ts'],
  'src/x.ts': ['src/x.ts', 'src/y.ts', 'src/x.ts/'],
  'tests/**/*lessons*': ['tests/unit/lessons/lessons-a.test.ts', 'tests/unit/lessons/a.test.ts'],
  'src/**': ['src', 'src/', 'src/a', 'srca'],
  'a/**/b': ['a/b', 'a/x/b', 'a/x/y/b', 'a/../b', 'a//b'],
  'a*/**': ['a', 'ab', 'ab/c', 'ab/'],
  'a/*/**': ['a', 'a/b', 'a/b/c', 'a/'],
  '**/**/a': ['a', 'b/a', 'b/c/a'],
  'a/**/{,b}': ['a', 'a/', 'a/b', 'a/c/b', 'a/c'],
  'a/**/{,b}/**': ['a', 'a/', 'a/b', 'a/c'],
  'a/**/{b,}*/**': ['a', 'a/', 'a/b', 'a/b/c'],
  'a/**/*': ['a', 'a/', 'a/b', 'a/b/c', 'a/..'],
  'a/**/': ['a', 'a/', 'a/b', 'a/b/'],
  'a?.ts': ['ab.ts', 'a/.ts', 'a😀.ts', 'a\u00e9.ts', 'ae\u0301.ts'],
  'a??.ts': ['a😀.ts', 'abc.ts'],
  '[a-c]x': ['bx', 'dx', '[a-c]x'],
  '[abc]x': ['bx', '[abc]x', '[abc]'],
  '[^a]x': ['bx', 'ax', '[^a]x', '😀x'],
  '[😀]': ['😀', '[😀]'],
  '[😀][😀]': ['😀', '[😀][😀]'],
  '[^a][^a]': ['😀', '\u00e9', 'bb'],
  'app/[slug]/page.tsx': ['app/[slug]/page.tsx', 'app/s/page.tsx'],
  'app/[slug]/*': ['app/s/x', 'app/[slug]/x'],
  '@scope/pkg/*.ts': ['@scope/pkg/a.ts'],
  'c++/*.cc': ['c++/a.cc'],
  '!src/**': ['lib/a.ts', 'src/a.ts', 'src'],
  '!./src/a': ['src/a', 'a'],
  '../**': ['../a/b', 'a', '../..'],
  'a/*/b': ['a/../b', 'a/x/b', 'a//b'],
  'A.ts': ['a.ts', 'A.ts'],
  'caf\u00e9/*': ['cafe\u0301/x', 'caf\u00e9/x'],
  'cafe\u0301/*': ['cafe\u0301/x', 'caf\u00e9/x'],
  'app/[(]auth[)]/page.tsx': ['app/(auth)/page.tsx'],
  'a[|]b': ['a|b'],
  'a/': ['a/', 'a', 'a//'],
  'a[b': ['a[b'],
  '{a,b}{,c}/{*,.x}': ['a/x', 'bc/.x', 'ac/..'],
};
const others = ['**/' + '+(*)'.repeat(12) + 'ZZZ', '(a+)+b', 'a|b', '*.+(ts|tsx)', '@(a|b)', '!(x)', '**.ts', 'src/**x/y', '***', '', '!', './', '!./', '!!src/**', './!src/**', '././a', '{src/**,lib}/*.ts', '{a.*,b}', '{.*}', 'src\\x.ts', '{1..5}.ts', '{a}', 'a{b,c', 'a}b', '}{', '[[:alpha:]]', '[!a]x', '[]a]', '[^]', '[ab]+', ']+', '{+', '{a,b}+', 'a"b"', 'a\u0000b', 'a\u001f', 'a\u007f', '[z-a]', '[\u00e9-a]', '[😀-😁]', '[a/b]', '[/(]x', '[+a]x', '](a[', ']a[', '{a,b}'.repeat(6), '{a,b}'.repeat(7), 'x'.repeat(256), 'x'.repeat(257), 'e\u0301'.repeat(129), '😀'.repeat(129), '**/*', '**/**', '**/**/*', './**', './**/*', '**/?*', '**/{*,x}', '**/*/**', '{src,tests}/**', '!docs/**', '!**', '**/*(a|b)', '{**,a.ts}', 'src/lessons/recall.ts', './src/lessons/recall.ts', 'src/targets/*/index.ts', 'src/lessons/*.ts', 'src/targets/cursor/**', '**/index.ts', 'src\\lib\\*.ts', '.', './.', '//', 'a//b/./c'];
const globs = [
  ...Object.entries(known).map(([pattern, paths]) => describe(pattern, paths)),
  ...others.map((pattern) => describe(pattern, [pattern, 'a/b.ts'])),
  ...many(cases * 2, glob).map((pattern) => describe(pattern, many(5, () => path(pattern)))),
];

// ---- Long paths, written as [text, times] so that the file stays small.
type Long = Array<[string, number]>;
const long = ([
  ['*a'.repeat(40) + 'b', [['a', 38], ['b', 3960], ['ab', 1]]],
  ['**/*a*/'.repeat(20) + 'z', [['b/', 2000], ['a/', 19], ['z', 1]]],
  ['{*a,*b}'.repeat(6) + 'z', [['abab', 1], ['c', 3994], ['az', 1]]],
  ['**/{*a,*b}*z', [['ab/', 1300], ['az', 1]]],
  ['**', [['a', 4096]]],
  ['**', [['a', 4097]]],
  ['**', [['a/', 4096]]],
  ['!b', [['a', 4097]]],
  ['*', [['😀', 2048]]],
  ['*', [['😀', 2049]]],
  ['*', [['e\u0301', 4096]]],
  ['*', [['e\u0301', 4097]]],
  ['?'.repeat(200), [['a', 200]]],
] as Array<[string, Long]>).map(([pattern, parts]) => {
  const file = parts.map(([text, times]) => text.repeat(times)).join('');
  return [pattern, parts, ...spend(pattern, file, AMPLE), ...spend(pattern, file, 150_000)];
});

// ---- picomatch.scan on any text.
const SIGNS = [...'{}{}[]..,,\\*?()!+@/ab', '..', '\u0000', '😀', 'a', 'b', '{', '\\{'];
const SCANS = ['[a\\]', '[a\\]]', '[\u0000]', '[', '[]', '[a*', '{.,a}', '{.}a,b}', '{.{a,b}', '{.\\,a}', '{a\u0000,b}', '{a..b}', '{a.b}', '{a}*', '{{a}}', '{{a},b}', '{\\,a}', '{\\},a}', '\\{a,b}*', '\\\\*', '\\', '!(a)', '!a', './!a', '+(', 'a|b)', '(', ''];
const scans = [...SCANS, ...many(cases * 2, () => r.text(SIGNS, 9))].map((text) => [text, picomatch.scan(text).isGlob ? 1 : 0]);

// ---- Findings of `validate`.
const finding = (pattern: string, kind = 'file_glob'): unknown => [pattern, kind, unsafeGlobFinding('t-1', { kind, pattern })?.message.toWellFormed() ?? null];
const findings = [...['src/**', 'a\\b(', '(a)', '{a}', '😀'.repeat(59) + 'a' + '😀'.repeat(90), '[b-a]' + 'x'.repeat(130), 'e\u0301'.repeat(129)].map((p) => finding(p)), finding('(a)', 'keyword'), finding('(a)', 'command_pattern')];

// ---- What git history says about a glob without a file.
const HOSTILE_GLOB = '**/' + '+(*)'.repeat(16) + 'ZZZ';
const lists = (pattern: string): string[][] => many(3, () => many(r.int(4), () => path(pattern)));
const state = (pattern: string, sets: string[][] | null): unknown[] => {
  const [tracked, deleted, renamedAway] = (sets ?? []).map((paths) => new Set(paths));
  return [pattern, sets, missingGlobState(pattern, sets === null ? null : { tracked, deleted, renamedAway })];
};
const liveness = [
  state('src/api/refunds.ts', null),
  state('src/a.ts', [['src/a.ts'], [], []]),
  state('src/**/*.ts', [['src/x/a.ts'], [], ['src/b.ts']]),
  state('src/api/refunds.ts', [['src/other.ts'], ['lib/x.ts'], ['lib/y.ts']]),
  state('dist/**', [['src/other.ts'], ['lib/x.ts'], ['lib/y.ts']]),
  state('src/doomed.ts', [[], ['src/doomed.ts'], []]),
  state('src/old.ts', [[], [], ['src/old.ts']]),
  state('src/old/**/*.ts', [[], [], ['src/old/a/b.ts']]),
  state('.changeset/*.md', [[], ['.changeset/lucky-fox.md', '.changeset/brave-owl.md'], []]),
  state(HOSTILE_GLOB, [[], [HOSTILE_GLOB], ['src/a.ts']]),
  state('a[b', [[], ['a[b'], []]),
  state('{[}],a}', [[], ['a'], []]),
  state('!a', [[], ['b'], []]),
  ...many(cases / 3, glob).map((pattern) => state(pattern, lists(pattern))),
];

// ---- Paths and trigger globs on a real folder tree. `<T>` stands for its place.
const layout = {
  files: ['proj/README', 'proj/foo.ts', 'proj/src/a.ts', 'proj/src/cli/foo.ts', 'proj/src/util/a.ts', 'proj/lib/b.ts', 'proj/..odd/c.ts', 'proj/lib/\u00e9.ts', 'other/x.ts', 'other/src/a.ts'],
  links: [['link', 'proj'], ['proj/inner', 'src'], ['proj/out', '../other'], ['proj/loop', 'loop'], ['proj/dangling', 'nowhere'], ['other/back', '../link/src'], ['other/up', '../proj/out/../../proj/lib'], ['proj/odd', 'out/../proj/lib'], ['proj/lib/top', '..']],
};
const base = join(realpathSync(tmpdir()), `oncebit-glob-${process.pid}`);
const place = (text: string): string => text.replaceAll('<T>', base);
const hide = <T,>(value: T): T => JSON.parse(JSON.stringify(value).replaceAll(base, '<T>'));
const ROOTS = ['<T>/proj', '<T>/proj', '<T>/proj', '<T>/link', '<T>/proj/src', '<T>/proj/', '<T>/gone'];
const FOLDERS = [null, null, '<T>/proj/src/cli', '<T>/proj/src/cli', '<T>/proj/src', '<T>/link/src', '<T>/proj/inner/cli', '<T>/other', '<T>/proj', '<T>/proj/..odd', '<T>/proj/none', '<T>/proj/out'];
const STARTS = ['', '', '', './', '../', '<T>/proj/', '<T>/link/', '<T>/other/', '<T>/other/back/', '<T>/other/up/', '<T>/PROJ/', '<T>/', 'C:/', ' '];
const PARTS = ['src', 'src', 'cli', 'foo.ts', 'a.ts', 'lib', 'util', 'new.ts', 'fresh', '..', '.', '', 'inner', 'out', 'back', 'up', 'odd', 'loop', 'dangling', 'README', '..odd', 'b.ts', 'c.ts', 'x.ts', '\u00e9.ts'];
const TAILS = ['', '', '*.ts', '**', '/', '{a,b}.ts', '[a', '(x)', ' ', '***', '/../../..'];
const typed = (tails: string[]): string => {
  const text = r.pick(STARTS) + many(r.int(5), () => r.pick(PARTS)).join(r.int(6) === 0 ? '\\' : '/') + r.pick(tails);
  return r.int(12) === 0 ? text.replaceAll('/', '\\') : text;
};
/** Skips what climbs above the tree or needs a file system that ignores case: the answer would differ by machine. */
const stays = (text: string, ...folders: string[]): boolean =>
  !/PROJ.*(out|inner|odd|up)/.test(text)
  && folders.every((folder) => !relative(base, resolve(place(folder), place(text).trim().replaceAll('\\', '/'))).startsWith('..'));
const normalized = (file: string, root: string, cwd: string | null): unknown[] => [file, root, cwd, hide(normalizeRecallFile(place(file), place(root), cwd === null ? undefined : place(cwd)))];
const project = (given: string, root: string): unknown[] => {
  const got = hide(attempt(() => projectRelativeGlob(place(given), place(root))));
  return typeof got === 'string' ? [given, root, got] : [given, root, null, got.code, got.error];
};
const real = (given: string): unknown[] => {
  const got = hide(attempt(() => realpathSync(place(given))));
  return [given, typeof got === 'string' ? got : null];
};
const reals = [
  ...['<T>', '<T>/link', '<T>/link/', '<T>/link/src/../lib', '<T>/link/none/../lib/b.ts', '<T>/proj/inner/cli/foo.ts', '<T>/proj/out/back/cli', '<T>/other/up/b.ts', '<T>/proj/odd/b.ts', '<T>/proj/loop', '<T>/proj/loop/x', '<T>/proj/dangling', '<T>/proj/dangling/x', '<T>/proj/foo.ts/x', '<T>/none/x/y'],
  ...many(cases / 3, () => `<T>/${r.pick(['proj', 'link', 'other'])}/${many(1 + r.int(5), () => r.pick(PARTS)).join('/')}`).filter((text) => stays(text, '<T>')),
];
const triples = [
  ...['src/a.ts', './src/a.ts', '/none/proj/src/a.ts', 'src\\a.ts', '/none/proj/src\\a.ts', '/none/other/x.ts', 'src/./a/../b.ts', '/none/proj', '/none/proj/', '', '.', '..', '../proj', '../project/x', 'C:\\none\\x.ts'].map((file) => [file, '/none/proj', null]),
  ['..', '<T>/proj/lib/top', null], ['<T>/gone/', '<T>/gone', '<T>/gone/x'],
  ['C:\\proj\\src\\x.ts', 'C:/proj', null], ['D:/other/x.ts', 'C:/proj', null], ['/none/a', '/', null], ['none/a', '/', null], ['/', '/', null], ['/none/a', '/none/a/', null],
  ...many(cases * 2, () => [typed(['']), r.pick(ROOTS), r.pick(FOLDERS)]).filter(([file, root, cwd]) => stays(file!, root!, cwd ?? root!)),
] as Array<[string, string, string | null]>;
const pairs = [
  ...['/none/proj/src/lessons/**/*.ts', '/none/proj/src/x.ts', '/elsewhere/x.ts', '/none/proj', '/none/proj/', '/none/proj//', '/none/proj//x', '/none/project', 'src\\**\\*.ts', '**/*.md', ' src/a.ts ', '\ufeffsrc/a.ts', '././src/a.ts', 'src/../src/a.ts', 'src//a.ts', '../x.ts', 'src/../../x.ts', '..', '../', '.', './', '', ' ', 'src/', 'src/+(a|b).ts', 'C:\\none\\x.ts', '1:/x', 'a"b', '!src/a.ts', '!../a.ts', '**/', '{a,b}/', '...', '..a/b'].map((given) => [given, '/none/proj']),
  ['C:\\proj\\src\\x.ts', 'C:/proj'], ['C:\\proj\\src\\x.ts', 'C:\\proj\\'], ['D:\\other\\x.ts', 'C:/proj'], ['c:/proj/x.ts', 'C:/proj'], ['/none/a/*', '/'], ['/', '/'],
  ...['src/cli', 'src/cli/', './src/cli', '<T>/proj', '<T>/link', '<T>/link/', '<T>/proj/src', '<T>/other', '<T>/other/back/a.ts', 'src/new-dir', 'loop', 'loop/x', 'dangling', 'out', 'inner', 'foo.ts', 'foo.ts/', 'foo.ts/x', 'sr*', 'src/c?i', '[src]', '{src}', 'a'.repeat(300), 'a'.repeat(300) + '*'].map((given) => [given, '<T>/proj']),
  ...many(cases, () => [typed(TAILS), r.pick(ROOTS)]).filter(([given, root]) => stays(given!, root!)),
] as Array<[string, string]>;

for (const file of layout.files) {
  mkdirSync(dirname(join(base, file)), { recursive: true });
  writeFileSync(join(base, file), '');
}
for (const [name, target] of layout.links) symlinkSync(target!, join(base, name!));
try {
  save({ probes: GLOB_PROBE_PATHS, globs, long, scans, findings, liveness, layout, reals: reals.map(real), normalize: triples.map((c) => normalized(...c)), project: pairs.map((c) => project(...c)) });
} finally {
  rmSync(base, { recursive: true, force: true });
}
