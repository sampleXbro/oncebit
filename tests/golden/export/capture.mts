// Writes capture.json: what the commands that change lessons answer, print and save. A session runs its steps one
// after the other in one project. Usage: see host.mjs. CASES=20000 SEED=9 makes a wide round for a local check.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

for (const name of Object.keys(process.env)) if (/^(AGENTSMESH_|GIT_|FORCE_COLOR)/.test(name)) delete process.env[name];
Object.assign(process.env, { NO_COLOR: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' });
const { parseArgs } = await load('cli/index');
const { runLessons } = await load('cli/commands/lessons');
const { renderLessons } = await load('cli/renderers/lessons');
const hint: string = (await load('cli/commands/lessons-usage')).lessonsAddHint();

type Obj = Record<string, any>;
/** One of: a command and the folder it runs in, files to write or remove, a Git command, a file to make read-only. */
type Step = { run?: string[]; in?: string; write?: Obj; git?: string[]; lock?: string };
type Session = { about: string; files: Obj; steps: Step[] };

const GRAPH = '.agentsmesh/lessons/lessons.json';
const CONFIG = '.agentsmesh/lessons/config.json';
const today = new Date().toISOString().slice(0, 10);

/** Content is a text or JSON; `null` removes the file, `{ link }` makes a link, `{ dir }` a folder. */
function write(root: string, files: Obj): void {
  for (const [name, content] of Object.entries(files)) {
    const path = join(root, name);
    rmSync(path, { recursive: true, force: true });
    if (content === null) continue;
    mkdirSync(dirname(path), { recursive: true });
    if (typeof content === 'string') writeFileSync(path, content.replaceAll('{root}', root));
    else if (content.dir) mkdirSync(path);
    else if (content.link) symlinkSync(content.link, path);
    else writeFileSync(path, JSON.stringify(content));
  }
}

/** A short mark for a file, without what differs from run to run; `-` when it is missing. */
function mark(root: string, name: string): string {
  const path = join(root, name);
  if (!existsSync(path)) return '-';
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch {
    return 'folder';
  }
  const now = new Date().toISOString().slice(0, 10);
  const plain = text.replace(/"ts":"[^"]*"/g, '"ts":"<now>"').replaceAll(`"${today}"`, '"<today>"').replaceAll(`"${now}"`, '"<today>"');
  return createHash('sha1').update(plain.replaceAll(root, '{root}')).digest('hex').slice(0, 10);
}
const marks = (root: string): string[] => [GRAPH, '.gitignore', '.agentsmesh/lessons/capture-log.jsonl'].map((name) => mark(root, name));

const GIT = ['-c', 'user.name=t', '-c', 'user.email=t@localhost'];

/** Run a command as the program does and collect what it answers and prints. */
async function command(root: string, step: Step): Promise<Obj> {
  const { flags, args } = parseArgs(['lessons', ...step.run!.map((word) => word.replaceAll('{root}', root))]);
  let said = '';
  const streams = [process.stdout, process.stderr];
  const writes = streams.map((stream) => stream.write);
  for (const stream of streams) stream.write = ((text: string) => ((said += text), true)) as typeof stream.write;
  let answer: Obj;
  try {
    const result = await runLessons(flags, args, join(root, step.in ?? '.'));
    renderLessons(result);
    // A failure prints its error and nothing else.
    answer = { exit: result.exitCode, data: result.data, error: result.error, code: result.code, said: result.error === undefined ? said : undefined };
  } catch (e) {
    answer = { exit: 1, error: (e as Error).message };
  } finally {
    streams.forEach((stream, i) => (stream.write = writes[i]!));
  }
  const inJson = (text: string): string => JSON.stringify(text).slice(1, -1);
  return JSON.parse(rename(JSON.stringify(answer).replaceAll(inJson(hint), '{hint}').replaceAll(root, '{root}').replaceAll(dirname(root), '{above}')));
}

/** Run a session; `next` may add steps that look at the project. */
async function play({ about, files, steps }: Session, next: (root: string) => Step | undefined = () => undefined): Promise<Obj> {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-capture-')));
  try {
    write(root, files);
    const played: Obj[] = [];
    for (let i = 0; ; i++) {
      const step = steps[i] ?? next(root);
      if (step === undefined) return { about, files, steps: played };
      if (step.write) write(root, step.write);
      if (step.lock) chmodSync(join(root, step.lock), 0o444);
      if (step.git) execFileSync('git', [...GIT, ...step.git], { cwd: root, stdio: 'ignore' });
      played.push(step.run ? { ...step, ...(await command(root, step)), files: marks(root) } : step);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

// ---- Short forms for the sessions.
const run = (...args: string[]): Step => ({ run: args });
const add = (rule: string, ...args: string[]): Step => run('add', rule, '--topic', 'build', ...args);
const file = (glob: string): string[] => ['--trigger-file', glob];
const word = (text: string): string[] => ['--trigger-kw', text];
const inside = (folder: string, step: Step): Step => ({ ...step, in: folder });
const session = (about: string, files: Obj, ...steps: Step[]): Session => ({ about, files, steps });

const glob = (pattern: string): Obj => ({ kind: 'file_glob', pattern });
const kw = (pattern: string): Obj => ({ kind: 'keyword', pattern });
const lesson = (rule: string, triggers: string[] = ['g'], more: Obj = {}): Obj =>
  ({ rule, topics: ['build'], triggers, evidence: [], status: 'active', createdAt: '2026-01-01', ...more });
const replaced = (rule: string, by: string): Obj => lesson(rule, ['g'], { status: 'superseded', supersededBy: by });
const graph = (lessons: Obj, triggers: Obj = { g: glob('src/a.ts') }, more: Obj = {}): Obj =>
  ({ [GRAPH]: { version: 2, topics: { build: { summary: 'Building.' } }, triggers, lessons, ...more } });
const project = { 'src/a.ts': '', 'src/cli/x.ts': '', 'packages/app/src/m.ts': '', 'packages/app/vite.config.ts': '', 'package.json': '{}', 'docs/readme.md': '' };
const seeded = { ...project, ...graph({}) };
const activated = { ...seeded, [CONFIG]: {} };

const newTopic = ['--topic', 'lint', '--new-topic', '--topic-summary', 'Linting.'];
const captures = [
  session('the first capture', project,
    run('add', 'Run the linter.', ...newTopic, ...file('src/**/*.ts'), ...word('linter')), run('add', 'Run the linter.', '--topic', 'lint', ...file('src/**/*.ts')),
    run('add', 'run the LINTER', '--topic', 'lint', ...word('eslint'), '--evidence', 'pr-1', '--rationale', 'It is fast.', '--scope', 'always'),
    { write: { '.gitignore': null } }, run('add', 'Fix what it says.', '--topic', 'lint', ...word('fix it')), { write: { [CONFIG]: {} } }, run('add', 'Fix what it says.', '--topic', 'lint')),
  ...['node_modules\ndist', '# ours\r\n.agentsmesh\r\n', '*.log\n.agentsmesh/lessons/*.tmp\n\n', '.agentsmesh/lessons/**'].map((lines) =>
    session('an ignore file that is there', { ...project, '.gitignore': lines }, run('add', 'Run the linter.', ...newTopic, ...file('src/a.ts')))),
  session('an ignore file that cannot be written', { ...project, '.gitignore': { dir: true } }, run('add', 'Run the linter.', ...newTopic, ...file('src/a.ts'))),
  session('a refused first capture', { ...project, [CONFIG]: { telemetry: true } }, run('add', 'Run the linter.', '--topic', 'lint', ...file('src/a.ts')), run('add', 'Run the linter.', ...newTopic)),
  session('what a capture needs', seeded,
    run('add'), run('add', ''), run('add', '', '--topic', 'build'), run('add', 'A rule.'), run('add', 'A rule.', '--rule', 'Another rule.', '--topic', 'build', ...word('other')),
    run('add', '--rule=--no-verify is forbidden', '--topic', 'build', '--trigger-cmd=--no-verify'), ...['sometimes', 'Always', '"', 'always'].map((scope) => add('For all.', '--scope', scope))),
  session('refused captures', activated,
    ...['nope', 'Bad Topic!', '日本', '-x'].map((topic) => run('add', 'A rule.', '--topic', topic, ...word('alpha'))), run('add', 'A rule.', '--topic', 'nope', '--new-topic', ...word('alpha')),
    run('add', 'A rule.', '--topic', 'nope', '--new-topic', '--topic-summary', ' ', ...word('alpha')), add('  ', ...word('alpha')), add('x'.repeat(2001), ...word('alpha')), add('No trigger.'),
    add('Broad.', '--trigger-cmd', '.*'), add('Dead.', '--trigger-cmd', '['), add('Dead.', ...word('of the')), ...['**', '/etc/hosts', '../x.ts', '.', '{root}', 'src', 'src/+(a|b).ts'].map((path) => add('Glob.', ...file(path)))),
  session('lists', activated,
    add('Commas.', ...file('src/{a,b}.ts'), '--trigger-cmd', '^a{1,3}$', ...word('one,two'), '--evidence', 'a, b,,a'), add('Repeated.', ...file('src/a.ts'), ...file('src/a.ts'), ...word('x1'), ...word('x2'), '--evidence', 'a,b', '--evidence', 'c'),
    add('One dead command.', '--trigger-cmd', '(?<=a)b', '--trigger-cmd', '\\bmake\\b')),
  session('globs typed in a sub-folder', activated,
    ...['vite.config.ts', './vite.config.ts', 'src/**/*.ts', 'src/{m,n}.ts', 'src\\m.ts', ' src/m.ts ', '../../docs/readme.md', '../app/src/m.ts', 'package.json', 'docs/new.md', 'later.ts', 'later/new.ts', '**/*.ts', '*.ts', '{src,lib}/*.ts',
      '{root}/packages/app/src/m.ts', 'src//m.ts', '../../../x.ts', '!src/gen/**', '../../src/a.ts', 'src/..', '.', 'src/[m].ts', '..', ''].map((path, i) => inside('packages/app', add(`Rule ${i}.`, `--trigger-file=${path}`))),
    inside('packages/app', add('Three.', ...file('vite.config.ts'), ...file('package.json'), ...file('a "b".ts')))),
  session('the capture log', { ...seeded, [CONFIG]: { telemetry: true } },
    add('One.', ...file('src/a.ts'), ...word('one'), ...word('two'), '--trigger-cmd', '\\bone\\b'), add('One.', ...word('three')), inside('src', add('Two.', ...file('cli/x.ts'), '--trigger-cmd', '[')), add('Dead.', ...word('of the')), add('None.'),
    run('add', 'Three.', ...newTopic, ...file('src/new.ts')), run('add', 'No topic.')),
];

const cruft = {
  version: 1, topics: { build: { summary: 'B.' }, gone: { summary: 'G.' }, left: { summary: 'L.' } },
  triggers: { g: glob('src/a.ts'), moved: glob('src/moved.ts'), late: glob('src/late.ts'), o1: kw('o1'), o2: kw('o2') },
  lessons: { live: lesson('Live.', ['g', 'moved', 'late']), only: lesson('Only.', ['moved']), old: lesson('Old.', ['o1'], { status: 'deprecated' }) },
};
const history: Step[] = [
  { git: ['init', '-q', '-b', 'main'] }, { write: { 'src/moved.ts': 'moved\n' } }, { git: ['add', '-A'] }, { git: ['commit', '-qm', 'one'] }, { git: ['mv', 'src/moved.ts', 'src/there.ts'] }, { git: ['commit', '-qm', 'two'] },
];
const pruned = [
  session('pruning after a capture', { ...project, [GRAPH]: cruft, [CONFIG]: { autoPrune: true, telemetry: true } }, ...history, add('New.', ...file('src/a.ts')), add('New.', ...word('again')), add('Refused.'), add('Both.', ...file('src/a.ts'), ...file('src/moved.ts'))),
  session('pruning without Git', { ...project, [GRAPH]: { ...cruft, topics: { build: { summary: 'B.' }, gone: { summary: 'G.' } } }, [CONFIG]: { autoPrune: true } }, add('New.', ...file('src/moved.ts'))),
  ...[{ autoPrune: false }, { autoPrune: 1 }, '{ broken', 42].map((config) => session('pruning that is off', { ...project, [GRAPH]: cruft, [CONFIG]: typeof config === 'string' ? config : config === 42 ? '42' : config }, add('New.', ...file('src/a.ts')))),
  session('prune', { ...project, [GRAPH]: cruft }, ...history, run('prune'), run('prune', '--cap', '1'), run('prune', '--apply'), run('prune', '--apply'), run('prune'), run('prune', '--apply', '--cap', '1'),
    add('Left.', ...file('src/moved.ts')), run('prune', '--apply')),
  session('prune: many', { ...project, ...graph({
    a: lesson('A.', ['k1', 'k2', 'k3']), b: lesson('B.', ['k3', 'k2']), c: lesson('C.', ['m1', 'm2', 'k1']), d: lesson('D.', ['m1', 'k1', 'k3']), e: lesson('E.', ['m1']), f: lesson('F.', ['m2', 'm1']),
  }, { k1: kw('k1'), k2: kw('k2'), k3: kw('k3'), m1: glob('src/moved.ts'), m2: glob('src/{moved,x}.ts'), z: kw('z') }) }, ...history, run('prune'), run('prune', '--cap', '2'), run('prune', '--apply', '--cap', '2'), run('prune', '--apply', '--cap', '1')),
  session('prune: the cap', seeded, ...['0', 'x', '1.5', '-1', '1e1', ' 3 ', '007', '99'].map((cap) => run('prune', `--cap=${cap}`)), run('prune', '--cap', '4294967297')),
  session('prune: nothing there', project, run('prune'), run('prune', '--apply')),
];

const chain = graph({
  a: lesson('A.'), b: lesson('B.'), c: lesson('C.', ['g', 'k']), old: replaced('Old.', 'b'), older: replaced('Older.', 'old'), past: lesson('Past.', ['g'], { status: 'deprecated' }), all: lesson('All.', [], { scope: 'always' }),
}, { g: glob('src/a.ts'), k: kw('kk') });
const curated = [
  session('deprecate', chain,
    run('deprecate'), run('deprecate', ''), run('deprecate', 'nope'), run('deprecate', 'a', '--superseded-by', 'nope'), run('deprecate', 'nope', '--superseded-by', 'nope'), run('deprecate', 'a', '--superseded-by', 'a'),
    run('deprecate', 'a', '--superseded-by', 'past'), run('deprecate', 'b', '--superseded-by', 'old'), run('deprecate', 'b', '--superseded-by', 'c'), run('deprecate', 'b'), run('deprecate', 'c'), run('deprecate', 'c'), run('deprecate', 'past'),
    run('deprecate', 'all', '--superseded-by', 'a')),
  session('merge', { ...graph({
    one: lesson('One.', ['g', 'k'], { evidence: ['x'], createdAt: '2026-03-01' }), two: lesson('Two.', ['k', 'h'], { evidence: ['y', 'x'], rationale: 'Two.', topics: ['cli', 'build'] }), three: lesson('Three.', ['h'], { rationale: 'Three.', createdAt: '2026-01-01T10:00:00Z' }),
    was: replaced('Was.', 'one'), past: lesson('Past.', ['g'], { status: 'deprecated' }), all: lesson('All.', [], { scope: 'always', createdAt: '2025-01-01' }), all2: lesson('All 2.', ['k'], { scope: 'always' }),
  }, { g: glob('src/a.ts'), k: kw('kk'), h: kw('hh') }, { topics: { build: { summary: 'B.' }, cli: { summary: 'C.' } } }) },
    run('merge'), run('merge', 'one'), run('merge', '', 'two'), run('merge', 'one', ''), run('merge', 'one', 'one'), run('merge', 'nope', 'nope'), run('merge', 'nope', 'two'), run('merge', 'one', 'nope'), run('merge', 'one', 'past'), run('merge', 'past', 'past2'),
    run('merge', 'past', 'was'), run('merge', 'past', 'one'), run('merge', 'one', 'two'), run('merge', 'one', 'two'), run('merge', 'all', 'two'), run('merge', 'two', 'three'), run('merge', 'three', 'all2')),
  session('untrigger', graph({
    a: lesson('A.', ['g', 'k', 'x']), b: lesson('B.', ['g']), past: lesson('Past.', ['k'], { status: 'deprecated' }), all: lesson('All.', ['h'], { scope: 'always' }),
  }, { g: glob('src/a.ts'), k: kw('kk'), h: kw('hh'), x: kw('xx') }),
    run('untrigger'), run('untrigger', 'a'), run('untrigger', '', 'g'), run('untrigger', 'a', ''), run('untrigger', 'nope', 'g'), run('untrigger', 'b', 'k'), run('untrigger', 'b', 'g'), run('untrigger', 'a', 'k'), run('untrigger', 'a', 'x'), run('untrigger', 'a', 'g'),
    run('untrigger', 'past', 'k'), run('untrigger', 'all', 'h')),
  session('strip-markers', graph({
    z: lesson('Do it. See L1, L2.'), a: lesson('First (L3), then [L4] (also relevant - x) more.'), 10: lesson('Ten [L10]'), 9: lesson('(L9) [L9]'), clean: lesson('Keep (CWE-78) as it is.'), past: lesson('Past (L5).', ['g'], { status: 'deprecated' }),
  }), run('strip-markers', '--dry-run'), run('strip-markers'), run('strip-markers'), { write: graph({ one: lesson('One (L1).') }) }, run('strip-markers', '--dry-run'), run('strip-markers')),
  session('strip-markers: nothing there', project, run('strip-markers'), run('strip-markers', '--dry-run'), run('deprecate', 'a'), run('merge', 'a', 'b'), run('untrigger', 'a', 'b')),
];

const change = [add('New.', ...file('src/a.ts')), run('deprecate', 'a'), run('merge', 'a', 'b'), run('untrigger', 'c', 'k'), run('strip-markers'), run('strip-markers', '--dry-run'), run('prune'), run('prune', '--apply')];
const conflict = '{\n<<<<<<< HEAD\n  "version": 2,\n=======\n  "version": 1,\n>>>>>>> topic\n}\n';
const unreadable = [
  ...Object.entries({ conflict, 'no JSON': '{ "version": 2, ', 'newer version': '{"version":9}', 'wrong schema': '{"version":2,"lessons":{},"topics":{"t":{}},"triggers":{}}' }).map(([about, text]) => session(about, { ...project, [GRAPH]: text }, ...change)),
  session('a read-only graph', { ...project, ...chain }, { lock: GRAPH }, ...change),
  session('a folder that leads elsewhere', { ...project, '.agentsmesh': { dir: true }, '.agentsmesh/lessons': { link: '../..' } }, ...change),
];

// ---- Random sessions: each step picks from the graph as it is then.
const RULES = ['Run the linter before a commit.', 'Run the linter after a commit.', 'run THE linter before a commit', 'Never push to main.', 'Never push to the main branch.', 'Quote paths (L12).', 'See L4. Quote paths.',
  'Keep files small [L9], really.', 'Test (also relevant: x) the paths.', 'Перевіряй шляхи.', 'Use "tabs" \\ here.', ' Trim me. ', '(L7)', ''];
const TOPICS = ['build', 'build', 'build', 'cli', 'cli', 'docs', 'fresh', 'fresh-2', 'Bad Id'];
const GLOBS = ['src/a.ts', 'src/*.ts', 'src/moved.ts', 'src/{moved,a}.ts', 'src/gone.ts', 'src/gone/**', 'a.ts', 'cli/x.ts', 'x.ts', '*.ts', '**/*.md', '../src/a.ts', '../docs/*.md', 'docs', '**', '!src/a.ts', '{root}/src/a.ts', '/etc/x', 'src\\a.ts', 'packages/**/*.ts'];
const COMMANDS = ['\\bgit push\\b', 'npm (test|run)', '^make\\b', '.*', '[', '(a+)+$', 'git commit'];
const WORDS = ['linter', 'main branch', 'the', 'of', 'push', 'commit', 'paths', 'a', 'шляхи'];
const FOLDERS = ['.', '.', '.', 'src', 'src/cli', 'packages/app', 'docs'];

function randomGraph(r: any): Obj {
  const triggers: Obj = {};
  for (let i = r.int(7); i > 0; i--) triggers[`t${i}`] = r.pick([() => glob(r.pick(GLOBS.slice(0, 10))), () => kw(r.pick(WORDS)), () => ({ kind: 'command_pattern', pattern: r.pick(COMMANDS) })])();
  const ids = Object.keys(triggers);
  const some = (list: string[], max: number): string[] => [...new Set(Array.from({ length: r.int(max + 1) }, () => r.pick(list)))].filter((x) => x !== undefined) as string[];
  const names = ['a', 'b', 'c', 'd', 'e', '7'].slice(0, r.int(7));
  const lessons: Obj = {};
  for (const [i, name] of names.entries()) {
    const status = r.pick(['active', 'active', 'active', 'deprecated', 'superseded']);
    lessons[name] = {
      rule: `${RULES[(i * 3 + r.int(3)) % 11]!.trim()}`, topics: some(['build', 'cli', 'docs'], 2).concat('build').slice(0, 2).filter((x, at, all) => all.indexOf(x) === at), triggers: some(ids, 4), evidence: some(['pr-1', 'pr-2', 'x'], 2),
      status, createdAt: r.pick(['2026-01-02', '2026-03-04T05:06:07Z', '2025-12-31']), ...(status === 'superseded' ? { supersededBy: r.pick(names) } : {}), ...(r.int(4) === 0 ? { rationale: `Why ${name}.` } : {}), ...(r.int(6) === 0 ? { scope: 'always' } : {}),
    };
  }
  return { [GRAPH]: { version: r.pick([1, 2, 2]), topics: { build: { summary: 'B.' }, cli: { summary: 'C.' }, docs: { summary: 'D.' }, ...(r.int(3) === 0 ? { orphan: { summary: 'O.' } } : {}) }, triggers, lessons } };
}

function randomStep(r: any, root: string): Step {
  const path = join(root, GRAPH);
  const now: Obj = existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : { lessons: {}, triggers: {} };
  const id = (from: Obj): string => r.pick([...Object.keys(from), ...Object.keys(from), 'nope']);
  const own = id(now.lessons);
  const several = (flag: string, list: string[], odds: number): string[] => Array.from({ length: Math.max(0, r.int(odds) - odds + 3) }, () => [`--trigger-${flag}`, r.pick(list)]).flat();
  switch (r.int(12)) {
    case 0: return run('deprecate', own);
    case 1: return run('deprecate', own, '--superseded-by', id(now.lessons));
    case 2: case 3: return run('merge', own, id(now.lessons));
    case 4: case 5: return run('untrigger', own, r.pick([...(now.lessons[own]?.triggers ?? []), id(now.triggers)]));
    case 6: return run('strip-markers', ...r.pick([[], ['--dry-run']]));
    case 7: return run('prune', ...r.pick([[], ['--apply'], ['--apply']]), ...r.pick([[], ['--cap', '1'], ['--cap', '2'], ['--cap=0']]));
    default: return { run: ['add', r.pick([...RULES, now.lessons[own]?.rule ?? 'Another rule.', `Rule number ${r.int(99)}.`]), '--topic', r.pick(TOPICS), ...several('file', GLOBS, 4), ...several('cmd', COMMANDS, 7), ...several('kw', WORDS, 6),
      ...r.pick([[], [], ['--new-topic'], ['--new-topic', '--topic-summary', 'Fresh.']]), ...r.pick([[], [], ['--evidence', 'pr-2, y'], ['--rationale', 'Because.']]), ...(r.int(9) === 0 ? ['--scope', 'always'] : [])], in: r.pick(FOLDERS) };
  }
}

async function randomSession(seed: number): Promise<Obj> {
  const r = random(seed);
  const config = r.pick([{}, { [CONFIG]: {} }, { [CONFIG]: { telemetry: true } }, { [CONFIG]: { telemetry: true, autoPrune: true } }, { [CONFIG]: { autoPrune: true } }]);
  const steps = r.int(5) === 0 ? history : [];
  let left = 8;
  return play({ about: `seed ${seed}`, files: { ...project, ...config, ...(r.int(8) === 0 ? {} : randomGraph(r)) }, steps }, (root) => (left-- > 0 ? randomStep(r, root) : undefined));
}

const sessions: Obj[] = [];
for (const one of [...captures, ...pruned, ...curated, ...unreadable]) sessions.push(await play(one));
const first = Number(process.env.SEED ?? 1) * 100_000;
for (let i = 0; i < cases / 15; i++) sessions.push(await randomSession(first + i));
save({ hint: rename(hint), sessions });
