// Random projects and command sequences. They reach combinations nobody wrote a scenario for.
import { createHash } from 'node:crypto';
import { random } from '../golden/export/host.mjs';
import { spelled } from './spelling.mjs';
import { CONFIG, GRAPH, bash, call, edit, failed, git, graph, lessons, mcp, prompt, start, withoutNewName } from './steps.mjs';

const TOPICS = ['build', 'cli', 'paths', 'release'];
const FILES = [
  'src/cli/main.ts', 'src/cli/print.ts', 'src/cli/print.test.ts', 'src/build/pack.ts', 'src/index.ts', 'src/é/übung.ts',
  'packages/app/src/view.tsx', 'packages/app/package.json', 'docs/guide.md', 'README.md', 'scripts/release.sh', 'a b/c d.txt',
];
const GLOBS = [
  ...FILES, 'src/cli/*.ts', 'src/**/*.ts', 'src/**', '**/*.test.ts', '*.md', 'docs/*.{md,mdx}', 'src/cli/', 'packages/*/src/**',
  '!src/cli/**', '**', '**/*', 'gone/old.ts', 'src/[ab]*.ts', './src/index.ts', '../out.ts', '{root}/src/index.ts', 'src/?ndex.ts', 'src',
];
const COMMANDS = [
  'npm run build', 'npm test -- --watch=false', 'git commit -m "wip"', 'git add -A && git commit -m x', 'cargo test --offline',
  'rm -rf dist', 'ls -la', 'cat README.md', 'FOO=1 npm run lint', 'bash -lc "npm run build"', 'npx tsc --noEmit; echo done', 'git push origin main',
];
const PATTERNS = [
  '\\bnpm run build\\b', '\\bgit commit\\b', '^git (add|commit)', 'npm (test|run lint)', '\\brm -rf\\b', 'tsc', 'cargo\\s+test',
  '\\bnpx?\\b.*--no', 'push( --force)?$',
];
const ODD_PATTERNS = ['.*', 'git', '(a+)+$', '(unclosed', '(a)\\1'];
const WORDS = ['installer', 'release notes', 'type check', 'windows paths', 'the build', 'test', 'snapshot', 'übung', 'ab', 'changelog'];
const VERBS = ['Run', 'Never skip', 'Check', 'Update', 'Quote', 'Prefer'];
const THINGS = [
  'the type check', 'the release notes', 'every path in the output', 'the build cache', 'the snapshot files', 'exact versions', 'the "é" case <b>',
];
const ENDS = ['before a commit.', 'after a rename', 'in the CLI.', 'on Windows paths, see L12.', 'before the release.', 'when tests fail (L3, L9).'];
const ERRORS = [
  'error TS2322: Type string is not assignable to type number', 'Error: ENOENT: no such file or directory, open \'dist/x.js\'',
  'AssertionError: expected 3 to equal 4', 'npm ERR! code 1', 'Command failed with exit code 2', '',
];

const sha = (text) => createHash('sha1').update(text).digest('hex').slice(0, 8);
const slug = (text) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');

/** Random steps over one project; ids are remembered roughly, so most of them exist. */
class Maker {
  constructor(seed) {
    Object.assign(this, random(seed));
    this.ids = ['build-unknown'];
    /** `[lesson, trigger]` pairs. */
    this.pairs = [['build-unknown', 't-glob-00000000']];
  }

  /** A graph as a project has it after some months. */
  graph(size) {
    this.seeded = true;
    const some = (list, max) => Array.from({ length: this.int(max + 1) }, () => this.pick(list));
    const patterns = this.chance(50) ? PATTERNS : [...PATTERNS, ...ODD_PATTERNS];
    const rows = {};
    for (let i = 0; i < size; i += 1) {
      const [topic, rule] = [this.pick(TOPICS), this.rule()];
      const id = `${topic}-${slug(rule).slice(0, 30)}`;
      const more = [{}, {}, {}, {}, { evidence: ['commit:1'] }, { status: 'deprecated' }, { status: 'superseded', supersededBy: this.pick(this.ids) }, { scope: 'always' }];
      const date = `2026-0${1 + this.int(9)}-1${this.int(10)}`;
      rows[id] = [rule, topic, { files: some(GLOBS, 2), commands: some(patterns, 1), keywords: some(WORDS, 1) }, { createdAt: date, ...this.pick(more) }];
      this.ids.push(id);
    }
    const made = graph(rows);
    for (const [id, lesson] of Object.entries(made.lessons)) this.pairs.push(...lesson.triggers.map((trigger) => [id, trigger]));
    return { ...made, topics: Object.fromEntries(TOPICS.map((topic) => [topic, { summary: `About ${topic}.` }])) };
  }

  chance(percent) {
    return this.int(100) < percent;
  }

  maybe(percent, ...args) {
    return this.chance(percent) ? args : [];
  }

  json() {
    return this.maybe(35, '--json');
  }

  rule() {
    return `${this.pick(VERBS)} ${this.pick(THINGS)} ${this.pick(ENDS)}`;
  }

  trigger() {
    const [flag, short, kind, value] = this.pick([
      ['--trigger-file', 'glob', 'file_glob', this.pick(GLOBS)], ['--trigger-file', 'glob', 'file_glob', this.pick(FILES)],
      ['--trigger-cmd', 'cmd', 'command_pattern', this.pick([...PATTERNS, ...PATTERNS, ...ODD_PATTERNS])], ['--trigger-kw', 'kw', 'keyword', this.pick(WORDS)],
    ]);
    this.pairs.push([this.ids.at(-1), `t-${short}-${sha(`${kind}|${value}`)}`]);
    return [flag, value];
  }

  add() {
    const [topic, rule] = [this.pick(this.chance(6) ? ['new-one', 'Bad Topic'] : TOPICS), this.rule()];
    this.ids.push(slug(`${topic} ${rule.split(' ').slice(0, 5).join(' ')}`).slice(0, 40 + topic.length + 1));
    const triggers = Array.from({ length: this.chance(8) ? 0 : 1 + this.int(3) }, () => this.trigger()).flat();
    const args = [
      ...triggers, ...this.maybe(6, '--scope', 'always'), ...this.maybe(30, '--evidence', `commit:${sha(rule)}`),
      ...this.maybe(12, '--rationale', 'It broke once.'), ...this.maybe(this.seeded ? 6 : 70, '--new-topic', '--topic-summary', `About ${topic}.`), ...this.json(),
    ];
    return lessons('add', rule, '--topic', topic, ...args, this.chance(10) ? { cwd: 'src' } : {});
  }

  query() {
    const targets = [
      ...this.maybe(65, '--file', this.pick([...FILES, 'src/new.ts', '{root}/src/index.ts'])),
      ...Array.from({ length: this.chance(25) ? 1 + this.int(4) : 0 }, () => ['--file', this.pick(FILES)]).flat(),
      ...this.maybe(45, '--cmd', this.pick(COMMANDS)), ...this.maybe(45, '--keyword', `${this.pick(WORDS)} and ${this.pick(THINGS)}`),
      ...this.maybe(15, '--always'),
    ];
    return lessons('query', ...targets, ...this.maybe(20, '--top', String(this.int(7))), ...this.maybe(10, '--all'),
      ...this.maybe(12, '--max-tokens', String(this.int(60))), ...this.maybe(30, '--session', this.pick(['s1', 's2', 'auto'])),
      ...this.maybe(10, '--no-dedup'), ...this.maybe(30, '--ids'), ...this.maybe(30, '--format', this.pick(['md', 'json', 'plain'])), ...this.json());
  }

  event() {
    const session = { session_id: this.pick(['s1', 's1', 's2']) };
    return this.pick([
      () => edit(`{root}/${this.pick(FILES)}`, session), () => edit(this.pick(FILES), session), () => bash(this.pick(COMMANDS), session),
      () => bash(this.pick(COMMANDS), session), () => failed({ command: this.pick(COMMANDS) }, this.pick(ERRORS), session),
      () => failed({ command: this.pick(COMMANDS) }, this.pick(ERRORS), session), () => failed({ file_path: this.pick(FILES) }, this.pick(ERRORS), session),
      () => prompt(`Please update ${this.pick(WORDS)} and ${this.pick(THINGS)}`, session), () => start(this.pick(['startup', 'clear', 'compact', 'resume']), session),
    ])();
  }

  curate() {
    const [id, other] = [this.pick(this.ids), this.pick(this.ids)];
    return this.pick([
      () => lessons('deprecate', id, ...this.maybe(40, '--superseded-by', other), ...this.json()), () => lessons('merge', id, other, ...this.json()),
      () => lessons('untrigger', ...this.pick(this.pairs), ...this.json()), () => lessons('untrigger', id, this.pick(this.pairs)[1], ...this.json()),
      () => lessons('prune', ...this.maybe(60, '--apply'), ...this.maybe(30, '--cap', String(1 + this.int(3))), ...this.json()),
      () => lessons('strip-markers', ...this.maybe(40, '--dry-run'), ...this.json()),
    ])();
  }

  look() {
    const name = this.pick([...TOPICS, ...this.ids]);
    return this.pick([['topics'], ['show', name], ['show', name], ['validate'], ['validate'], ['stats'], ['journal']].map((args) => () => lessons(...args, ...this.json())))();
  }

  change() {
    const file = this.pick(FILES);
    return this.pick([
      () => git('add', '-A'), () => git('commit', '-qam', 'step'), () => git('mv', '-f', file, `src/moved-${this.int(5)}.ts`),
      () => ({ files: { [file]: null } }), () => ({ files: { [file]: 'again\n' } }),
      () => ({
        files: {
          [CONFIG]: {
            recallLimit: this.pick([1, 3, 10, 99, 0]), recallMaxTokens: this.pick([20, 1200, 9999]), autoPrune: this.chance(30),
            telemetry: this.chance(70), outcomeLog: this.chance(85),
          },
        },
      }),
    ])();
  }

  server() {
    const trigger = { [this.pick(['trigger_file', 'trigger_kw'])]: this.pick([...FILES, ...WORDS]) };
    const requests = [
      call('query', { file: this.pick(FILES), command: this.pick(COMMANDS) }), call('add', { rule: this.rule(), topic: this.pick(TOPICS), ...trigger }),
      call('topics', {}), call('show', { id: this.pick(this.ids) }), call('deprecate', { id: this.pick(this.ids) }),
    ];
    return mcp(Array.from({ length: 1 + this.int(3) }, () => this.pick(requests)));
  }

  step() {
    const roll = this.int(100);
    if (roll < 32) return this.add();
    if (roll < 48) return this.query();
    if (roll < 72) return this.event();
    if (roll < 83) return this.curate();
    if (roll < 91) return this.look();
    return roll < 97 ? this.change() : this.server();
  }

  steps(count) {
    return Array.from({ length: count }, () => this.step());
  }
}

const project = (maker) => {
  const files = Object.fromEntries(FILES.map((file) => [file, `${file}\n`]));
  return maker.chance(85) ? { ...files, [GRAPH]: maker.graph(4 + maker.int(28)) } : files;
};
const known = (steps, maker) =>
  steps.map((step) => spelled(step.run?.includes('validate') ? { ...step, view: withoutNewName } : step, (names) => maker.pick(names)));
const begin = [git('init', '-q', '-b', 'main'), git('add', '-A'), git('commit', '-qm', 'one')];

/** One long session in one project. */
export function session(seed, length = 40) {
  const maker = new Maker(seed);
  const files = project(maker);
  const setup = maker.chance(50) ? [{ files: { [CONFIG]: { telemetry: true } } }] : [];
  return { name: `session ${seed}`, files, steps: known([...begin, ...setup, ...maker.steps(length), lessons('validate', '--json')], maker) };
}

/** Two branches change the lessons, then Git merges them; what is left over is resolved by hand. */
export function branches(seed, length = 8) {
  const maker = new Maker(seed);
  const files = project(maker);
  const save = (message) => [git('add', '-A'), git('commit', '-qm', message, '--allow-empty')];
  const changes = () => Array.from({ length }, () => maker.pick([() => maker.add(), () => maker.add(), () => maker.curate()])());
  const driver = [git('config', 'merge.agentsmesh-lessons.driver', '$PROGRAM lessons merge-driver %O %A %B')];
  const attributes = { files: { '.gitattributes': `${GRAPH} merge=agentsmesh-lessons\n` } };
  return {
    name: `branches ${seed}`,
    files,
    steps: known([
      ...begin, ...(maker.chance(60) ? [attributes, ...driver] : []), ...changes(), ...save('base'),
      git('checkout', '-q', '-b', 'topic'), ...changes(), ...save('theirs'), git('checkout', '-q', 'main'), ...changes(), ...save('ours'),
      git('merge', '-q', '--no-edit', 'topic'), lessons('validate'), lessons('resolve', ...maker.json()), lessons('resolve'),
      ...save('merged'), lessons('validate', '--json'), maker.query(),
    ], maker),
  };
}
