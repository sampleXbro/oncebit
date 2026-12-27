// Random projects with damaged, hostile or merely unusual files, and calls that touch them. See builds.mjs.
import { random } from '../golden/export/host.mjs';
import { CONFIG, GRAPH, graph, hook, lessons } from './steps.mjs';

const LOG = '.agentsmesh/lessons/outcome-log.jsonl';
const LOG_LIMIT = 2_000_000;
const FILES = ['src/cli/main.ts', 'src/index.ts', 'src/a.test.ts', 'docs/guide.md', 'a b/ü.txt', 'K/x.ts', 'packages/app/view.tsx', '../out.ts', 'src\\win.ts'];
const GLOBS = [
  ...FILES, 'src/**', 'src/cli/*.ts', '**/*.test.ts', '*.md', '!src/**', '!docs', './src/index.ts', '.\\src', '{src,docs}/**', 'src', 'src/', 'docs/{a,guide}.md',
  's[r]c/index.ts', 'src/../docs/*', 'src//index.ts', '/src/*.ts', 'a b/*', 'a b/u\u0308.txt', '**', '***', '[z-a]/x', '{a', 'src/[[:alpha:]].ts', 'x'.repeat(5000),
  `${'*a'.repeat(400)}/b`, `${'{a,b}'.repeat(12)}/*`, 'packages/*/view.{ts,tsx}', '\\!src', 'SRC/index.ts', 'src/index.ts/', 'src/index', '?rc/**', '.', '..', '../*',
];
const PATTERNS = ['\\bnpm test\\b', '\\bgit (add|commit)\\b', 'rm -rf', '^cat', '(a+)+$', '(x', '.*', '(\\w+\\s?)*$', 'ls', '\\d{4}', '[Kk]ill', 'x{1,900}y', 'ı'];
const COMMANDS = ['npm test', 'git commit -m "wip"', 'ls -la', 'ls', 'cat README.md', 'rm -rf dist', 'uname -a', 'kill 1234', `echo ${'a'.repeat(3000)}!`, 'cd x && ls'];
const WORDS = [
  'installer', 'release', 'notes', 'windows', 'paths', 'the', 'is', 'a', 'snapshot', 'übung', 'type-check', 'camelCaseWord', 'x', '42', '\u212Aelvin', '\u0130stanbul',
  'kelvin', 'istanbul', 'graph—load', 'İ', 'ſet', 'ls', 'npm', 'src', 'main', 'must', 'Must', 'MUST', 'THE', 'test', '生成', '😀', 'e\u0301', '"quoted"', '\\', '\t', '\n', '\u2028',
];
const ERRORS = ['Error: ENOENT: no such file', 'error TS2322: wrong type', 'Exit code 2', 'FAIL a > b "q" \\d', 'ошибка: нет файла', ''];
const SESSIONS = ['s1', 's1', 's2', 's1:agent-a1', undefined];
const NOT_TEXT = [null, 5, true, [], {}, '', ['a'], 1e999, -0];
const IDS = ['__proto__', '7', '007', '42', 'Bad Id', '', 'ends-\n', 'ı', '\u212A', 'a'.repeat(301), 'x'.repeat(300), '-', 'constructor', 'a_b', '4294967295', '4294967294'];
const DATES = [
  '2026-01-01', '2026-13-99', '2026-1-1', '2026-01-01T00:00:00', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00.1Z', '2026-01-01T00:00:00.1234Z', '2026-01-01T00:00:00.Z',
  '2026-01-01\n', '２０２６-01-01', '2026-01-01T00:00', '2026-01-01T00:00:00+01:00', '', ' 2026-01-01', '2026-01-01Z', '2026-01-01T00:00:00.12',
];

class Odd {
  constructor(seed) {
    Object.assign(this, random(seed));
    // What this project is mostly about, so that failures come back.
    this.usual = { path: this.pick(FILES.slice(0, 5)), command: this.pick(COMMANDS.slice(0, 5)) };
  }

  path() {
    return this.chance(50) ? this.usual.path : this.pick(FILES);
  }

  command() {
    return this.chance(50) ? this.usual.command : this.pick(COMMANDS);
  }

  chance(percent) {
    return this.int(100) < percent;
  }

  list(max, make) {
    return Array.from({ length: this.int(max + 1) }, make);
  }

  words(max) {
    return this.list(max, () => this.pick(WORDS)).join(this.pick([' ', ' ', ' ', '-', ', ']));
  }

  graph() {
    const patterns = (list, max) => this.list(max, () => this.pick(list));
    const row = () => [
      `Rule ${this.words(14)}.`, this.pick(['build', 'cli', 'x9']),
      { files: patterns(GLOBS, 2), commands: patterns(PATTERNS, 1), keywords: this.list(1, () => this.words(3) || 'x') },
      { createdAt: this.pick(DATES.slice(0, 6).filter((date) => date !== '2026-1-1')), ...this.pick([{}, {}, {}, {}, { scope: 'always' }, { status: 'deprecated' }, { rationale: 'r', evidence: ['e'] }]) },
    ];
    const made = graph(Object.fromEntries(Array.from({ length: 2 + this.int(40) }, (_, i) => [this.chance(5) ? `${i}` : `l-${i}`, row()])));
    this.ids = Object.keys(made.lessons);
    for (let left = this.chance(20) ? 1 + this.int(3) : 0; left > 0 && made.lessons && made.triggers; left -= 1) this.spoil(made);
    return this.file(JSON.stringify(made, null, this.pick([0, 2, '\t'])));
  }

  /** Something that the schema refuses, or nearly. */
  spoil(made) {
    const lesson = made.lessons[this.pick(this.ids)];
    const copy = structuredClone(lesson);
    const place = this.pick([lesson, lesson, lesson, made, made.topics, made.triggers, ...Object.values(made.triggers).slice(0, 2)]) ?? made;
    const key = this.pick([...Object.keys(place), 'rationale', 'supersededBy', 'scope', 'extra', 'evidence']);
    this.pick([
      () => (place[key] = this.pick(NOT_TEXT)), () => delete place[key], () => (place[this.pick(IDS)] = this.pick([copy, 5, { summary: 's' }])),
      () => (lesson && (lesson.createdAt = this.pick(DATES))), () => (lesson && (lesson.topics = this.pick([[], '', ['a', this.pick(IDS)], this.list(130, () => 'B')]))),
      () => (made.version = this.pick([1, 2, 3, 2.5, '2', -1])), () => (lesson && (lesson.triggers = this.list(3, () => this.pick(IDS)))),
      () => (made.lessons[this.pick(IDS)] = { ...copy, supersededBy: this.pick(IDS) }), () => (lesson && (lesson.evidence = ['ok', this.pick(NOT_TEXT)])),
    ])();
  }

  /** The text of a JSON file as other programs or a broken merge would leave it. */
  file(json) {
    if (this.chance(85)) return json;
    const at = this.int(json.length);
    return this.pick([
      () => `\uFEFF${json}`, () => json.slice(0, at), () => `${json}\n\n`, () => json.replaceAll('\n', '\r\n'), () => `${json}x`,
      () => json.replace(/[a-z]/g, (letter) => (this.chance(3) ? escaped(letter) : letter)), () => json.replace(/"rule":/, '"rule":"twice","rule":'),
      () => json.replace('Rule', 'Rule \\ud83d'), () => Buffer.concat([Buffer.from(json.slice(0, at)), Buffer.from([0xff, 0xe2, 0x80]), Buffer.from(json.slice(at))]),
      () => `<<<<<<< ours\n${json}\n=======\n${json}\n>>>>>>> theirs\n`, () => `${'['.repeat(1200)}${json}`,
    ])();
  }

  /** A row of the log: mostly as this program writes it, else with one of the oddities that a cheap look could misread. */
  row() {
    const minutes = this.pick([1, 5, 20, 50, 60 * 30, -10]);
    const ts = this.chance(4) ? this.pick([...DATES, null]) : new Date(Date.now() - minutes * 60_000 - this.int(1000)).toISOString();
    const contextKey = this.chance(50) ? `file:${this.path()}` : `cmd:${this.chance(10) ? '"q"' : this.command().split(' ').slice(0, 2).filter((word) => /^[a-z]+$/.test(word)).join(' ')}`;
    const session = this.pick(SESSIONS);
    const row = this.chance(45)
      ? { ts, kind: 'failure', contextKey, errorClass: this.pick(ERRORS.slice(0, 2)), session }
      : { ts, kind: 'delivered', lessonId: this.pick(this.ids), contextKey, rank: this.int(5), session };
    if (this.chance(70)) return JSON.stringify(row);
    const key = this.pick(Object.keys(row));
    const [name, value] = [JSON.stringify(key), JSON.stringify(row[key]) ?? 'null'];
    const plain = JSON.stringify(row);
    const other = JSON.stringify(this.pick([...NOT_TEXT, 'failure', 'delivered', this.pick(this.ids), 'kind', 'lessonId', contextKey]));
    return this.pick([
      () => plain.replace(/[a-zA-Z]/g, (letter) => (this.chance(8) ? escaped(letter) : letter)), () => plain.replace(name, `"${escaped(key[0])}${key.slice(1)}"`),
      () => plain.replaceAll(':"', this.pick([' : "', ':\t"', ': "'])), () => plain.replace('{', `{${name}:${other},`), () => plain.replace(/\}$/, `,${name}:${other}}`),
      () => plain.replace(`${name}:${value}`, `${name}:${other}`), () => `{"nested":${plain},${plain.slice(1)}`, () => `{"nested":${plain}}`, () => `[${plain}]`,
      () => plain.replace(/\}$/, `,"more":${other}}`), () => JSON.stringify(Object.fromEntries(Object.entries(row).reverse())), () => JSON.stringify(plain),
      () => plain.slice(0, this.int(plain.length)), () => `${plain}${plain}`, () => `${plain},`, () => `\uFEFF${plain}`, () => `  ${plain}\t`, () => `${plain}\r`,
      () => JSON.stringify({ ...row, note: `"kind":"failure" ${'long '.repeat(this.int(20_000))}` }), () => `{"note":"failure","x":"\\"lessonId\\":\\"${row.lessonId}\\"",${plain.slice(1)}`,
      () => ['', '   ', '\uFEFF', '\u2028', 'failure', '"failure"', '\\', 'null'][this.int(8)], () => plain.replaceAll('"', '\\"'), () => plain.replace(/"/g, "'"),
      () => plain.replace('failure', '\\u0066ailure').replace('delivered', 'd\\u0065livered'), () => Buffer.concat([Buffer.from(plain.slice(0, 30)), Buffer.from([0xff]), Buffer.from(plain.slice(30))]),
    ])();
  }

  log(max) {
    const rows = this.list(max, () => this.row()).flatMap((row) => [Buffer.from(row), Buffer.from(this.chance(95) ? '\n' : '\r\n')]);
    if (this.chance(15)) rows.pop();
    const text = Buffer.concat(rows);
    // Just below the size where the next row cuts the log, or above it, so that only its end is read.
    if (!this.chance(4)) return text;
    const row = `${JSON.stringify({ ts: new Date().toISOString(), kind: 'delivered', lessonId: 'l-1', contextKey: 'cmd:ls', rank: 0, session: 's3' })}\n`;
    const room = LOG_LIMIT + this.pick([-300, -900, -100, 0, 50, 5000]) - text.length;
    return room > 0 ? Buffer.concat([Buffer.from(row.repeat(Math.ceil(room / row.length))).subarray(-room), text]) : text;
  }

  payload() {
    const session_id = this.pick(SESSIONS.slice(0, 4).concat('s3', `n${this.int(1e6)}`));
    const failed = this.chance(30);
    const event = failed ? { hook_event_name: 'PostToolUseFailure', error: this.pick(ERRORS) } : { hook_event_name: this.pick(['PreToolUse', 'PreToolUse', 'PreToolUse', 'PostToolUse']) };
    const file = () => this.pick(['', '', '{root}/', './']) + this.path();
    const patch = () => `*** Begin Patch\n${Array.from({ length: 1 + this.int(12) }, () => `*** Update File: ${file()}\n+${this.words(6)}`).join('\n')}\n*** End Patch`;
    return this.pick([
      () => ({ tool_name: 'Edit', tool_input: { file_path: file(), new_string: this.words(12) } }), () => ({ tool_name: 'Edit', tool_input: { file_path: file() } }),
      () => ({ tool_name: 'Write', tool_input: { file_path: file(), content: this.words(200) } }), () => ({ tool_name: 'Bash', tool_input: { command: this.command() } }),
      () => ({ tool_name: 'Bash', tool_input: { command: this.command() } }), () => ({ tool_name: 'Bash', tool_input: { command: this.command(), file_path: file() } }),
      () => ({ tool_name: 'apply_patch', tool_input: { command: patch() } }), () => ({ hook_event_name: 'UserPromptSubmit', prompt: this.words(20) }),
      () => ({ hook_event_name: 'UserPromptSubmit', prompt: this.words(4) }), () => ({ hook_event_name: 'SessionStart', source: this.pick(['startup', 'resume', 'compact']) }),
    ].map((make) => () => ({ session_id, cwd: '{root}', ...event, ...make() })))();
  }

  query() {
    const some = (percent, ...args) => (this.chance(percent) ? args : []);
    const files = Array.from({ length: this.pick([0, 1, 1, 1, 3]) }, () => ['--file', this.path()]).flat();
    return lessons('query', ...files, ...some(35, '--cmd', this.command()), ...some(45, '--keyword', this.words(12) || 'x'), ...some(12, '--always'),
      ...some(25, '--top', String(1 + this.int(9))), ...some(25, '--max-tokens', String(1 + this.int(80))), ...some(10, '--all'), ...some(35, '--session', this.pick(['s1', 's2', 'auto'])),
      ...some(20, '--ids'), ...some(40, '--json'));
  }

  step() {
    const roll = this.int(100);
    if (roll < 70) return hook(this.payload());
    if (roll < 88) return this.query();
    if (roll < 93) return lessons(this.pick(['stats', 'validate', 'validate', 'topics']), '--json');
    if (roll < 95) return { files: { [LOG]: this.log(60) } };
    if (roll < 97) return { files: { [GRAPH]: this.graph() } };
    return { files: { [CONFIG]: this.pick([{}, { telemetry: true }, { outcomeLog: false }, { recallMaxTokens: 20 }, { recallLimit: 2, telemetry: true }, '{', null]) } };
  }
}

export function odd(seed) {
  const maker = new Odd(seed);
  const files = { [GRAPH]: maker.graph(), 'src/index.ts': '', '.git/HEAD': 'ref: refs/heads/main\n', ...(maker.chance(75) && { [LOG]: maker.log(80) }) };
  return { name: `odd project ${seed}`, files, steps: Array.from({ length: 20 }, () => maker.step()) };
}

/** Few calls on a real graph, with a large part of a real log whose times are moved to now. */
export function real(seed, sample) {
  const maker = new Odd(seed);
  const { lessons: all, triggers } = JSON.parse(sample.graph);
  const patterns = Object.values(triggers);
  const some = (kind) => maker.pick(patterns.filter((trigger) => trigger.kind === kind)).pattern;
  const file = () => some('file_glob').replaceAll('**/', 'a/').replace(/\*+/g, 'b').replace(/\{([^,}]*)[^}]*\}/g, '$1');
  const command = () => maker.pick([some('command_pattern').replace(/\\[bs]|[\\^$()+*?]/g, ' ').trim(), 'ls', 'cat x', 'grep -r a .', 'exit 1']);
  const text = () => `${some('keyword')} ${maker.pick(Object.values(all)).rule.slice(0, 20 + maker.int(200))}`;
  const rows = sample.log.trimEnd().split('\n').slice(-1000 - maker.int(3000));
  const later = Date.now() - Date.parse(JSON.parse(rows.at(-1)).ts);
  const log = rows.map((row) => row.replace(/"ts":"([^"]+)"/, (_, ts) => `"ts":"${new Date(Date.parse(ts) + later).toISOString()}"`)).join('\n');
  const tool = (tool_name, tool_input) => hook({ hook_event_name: 'PreToolUse', session_id: maker.pick(['r1', 'r2']), cwd: '{root}', tool_name, tool_input });
  const step = () => maker.pick([
    () => tool('Edit', { file_path: file(), new_string: text() }), () => tool('Edit', { file_path: file() }), () => tool('Bash', { command: command() }), () => tool('Bash', { command: command() }),
    () => tool('apply_patch', { command: Array.from({ length: 1 + maker.int(9) }, () => `*** Update File: ${file()}\n+${text()}`).join('\n') }),
    () => hook({ hook_event_name: 'PostToolUseFailure', session_id: 'r1', cwd: '{root}', tool_name: 'Bash', tool_input: { command: command() }, error: maker.pick(ERRORS) }),
    () => hook({ hook_event_name: 'UserPromptSubmit', session_id: 'r1', cwd: '{root}', prompt: text() }),
    () => lessons('query', '--file', file(), '--keyword', text(), '--json'), () => lessons('query', '--keyword', text(), '--max-tokens', String(50 + maker.int(900))),
    () => lessons('query', '--file', file(), '--file', file(), '--cmd', command(), '--top', String(1 + maker.int(12))),
  ])();
  return { name: `real graph, seed ${seed}`, files: { [GRAPH]: sample.graph, [LOG]: `${log}\n`, '.git/HEAD': '' }, steps: Array.from({ length: 12 }, step) };
}

const escaped = (letter) => `\\u${letter.charCodeAt(0).toString(16).padStart(4, '0')}`;
