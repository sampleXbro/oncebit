// How long one call takes, and its largest memory. Needs only Node.js, and lasts about a minute.
//   node scripts/bench.mjs --graph lessons.json [--log outcome-log.jsonl] [--runs 60] PROGRAM [OTHER PROGRAM]
// With two programs their calls take turns, so other work on the computer disturbs both in the same way. The files are
// copied; the times in the log are moved, so that its last row is from now.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, statSync, truncateSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { graph: { type: 'string' }, log: { type: 'string' }, runs: { type: 'string', default: '60' }, only: { type: 'string', default: '' } },
});
const runs = Number(values.runs);
if (!values.graph || !positionals.length || !(runs > 0)) throw new Error('usage: bench.mjs --graph FILE [--log FILE] [--runs N] PROGRAM [OTHER]');

/** A larger log is cut by the next row. */
const LOG_LIMIT = 2_000_000;
const NOW = Date.now();
const graph = readFileSync(values.graph, 'utf8');
const row = (kind, rest) => `${JSON.stringify({ ts: new Date(NOW - 60_000).toISOString(), kind, ...rest })}\n`;
const recent = values.log ? moved(readFileSync(values.log, 'utf8')) : made();
const failures = row('failure', { contextKey: 'cmd:ls', errorClass: 'ls: … no such file', session: 'bench' }).repeat(3);
const LOGS = { none: null, log: recent, failures: recent + failures, full: filled(recent, LOG_LIMIT - 20_000) };

function moved(text) {
  const rows = text.split('\n').filter((line) => line.trim());
  const at = (line) => Date.parse(/"ts":"([^"]+)"/.exec(line)?.[1]);
  const later = NOW - Math.max(...rows.map(at).filter(Number.isFinite));
  const change = (line) => (Number.isFinite(at(line)) ? line.replace(/"ts":"[^"]+"/, `"ts":"${new Date(at(line) + later).toISOString()}"`) : line);
  return `${rows.map(change).join('\n')}\n`;
}

/** Without a real log: as many rows as a busy project has, one failure for 75 deliveries. */
function made() {
  const ids = Object.keys(JSON.parse(graph).lessons);
  const line = (_, i) => {
    const common = { contextKey: `file:src/f${i % 97}.ts`, session: `s${i % 40}` };
    return i % 76 ? row('delivered', { lessonId: ids[i % ids.length], ...common, rank: i % 5 }) : row('failure', { ...common, errorClass: `error ${i % 9}` });
  };
  return Array.from({ length: 7800 }, line).join('');
}

function filled(text, size) {
  const times = Math.max(1, Math.ceil(size / Buffer.byteLength(text)));
  const bytes = Buffer.from(text.repeat(times));
  const cut = bytes.subarray(bytes.length - Math.min(size, bytes.length));
  return cut.subarray(cut.indexOf(10) + 1).toString();
}

const patch = Array.from({ length: 8 }, (_, i) => `*** Update File: src/targets/t${i}/index.ts\n@@\n-old\n+const generated = read(path);`);
// The older form of the commands, so that an older program can take part.
const hook = (payload) => ({ args: ['lessons', 'hook'], payload });
const pre = (tool_name, tool_input) => hook({ hook_event_name: 'PreToolUse', tool_name, tool_input });
const edit = pre('Edit', { file_path: 'src/cli/index.ts', old_string: 'a', new_string: 'const lessons = await readLessons(root);' });
/** Agents run many of these in one session. */
const quiet = { ...pre('Bash', { command: 'uname -a' }), session: 'same' };
const CASES = [
  ['start: --version', 'none', { args: ['--version'] }],
  ['command without lessons, no log', 'none', quiet],
  ['command without lessons', 'log', quiet],
  ['command without lessons, full log', 'full', quiet],
  ['ls, which failed before', 'failures', pre('Bash', { command: 'ls' })],
  ['new edit, no log', 'none', edit],
  ['new edit', 'log', edit],
  ['new edit, full log', 'full', edit],
  ['patch of 8 files', 'log', pre('apply_patch', { command: `*** Begin Patch\n${patch.join('\n')}\n*** End Patch` })],
  ['prompt', 'log', hook({ hook_event_name: 'UserPromptSubmit', prompt: 'Fix the generated files of the import command on Windows paths' })],
  ['query --file', 'log', { args: ['lessons', 'query', '--file', 'src/cli/index.ts'] }],
  ['query --keyword', 'log', { args: ['lessons', 'query', '--keyword', 'generated files on windows paths'] }],
  ['edit in a project without lessons', 'log', { ...edit, folder: 'empty' }],
].filter(([name]) => name.includes(values.only));

/** A Git project with the graph, another one without, and a temporary folder. */
class Place {
  constructor(base, name, program) {
    this.program = resolve(program);
    this.dir = join(base, name);
    this.project = join(this.dir, 'project');
    this.log = join(this.project, '.agentsmesh/lessons/outcome-log.jsonl');
    for (const folder of ['project/.git', 'project/.agentsmesh/lessons', 'project/src/cli', 'empty/.git', 'empty/src/cli', 'tmp', 'home']) {
      mkdirSync(join(this.dir, folder), { recursive: true });
    }
    writeFileSync(join(this.project, '.agentsmesh/lessons/lessons.json'), graph);
    const { PATH, SystemRoot } = process.env;
    const [tmp, home] = [join(this.dir, 'tmp'), join(this.dir, 'home')];
    this.env = { PATH, SystemRoot, TMPDIR: tmp, TEMP: tmp, TMP: tmp, HOME: home, USERPROFILE: home };
  }

  reset(log) {
    const size = existsSync(this.log) ? statSync(this.log).size : -1;
    if (LOGS[log] === null) rmSync(this.log, { force: true });
    else if (this.state !== log || size < Buffer.byteLength(LOGS[log])) writeFileSync(this.log, LOGS[log]);
    else truncateSync(this.log, Buffer.byteLength(LOGS[log]));
    this.state = log;
  }

  /** One call, in a new session unless the case names one. Returns the milliseconds, or with `before` what that program says about it. */
  call([, log, { args, payload, folder = 'project', session }], id, before = []) {
    this.reset(log);
    const cwd = join(this.dir, folder);
    const input = payload ? JSON.stringify({ session_id: session ?? id, cwd, ...payload }) : '';
    const [program, ...rest] = [...before, this.program, ...args];
    const began = performance.now();
    const { status, stderr, error } = spawnSync(program, rest, { cwd, env: this.env, input, encoding: 'utf8', timeout: 20_000 });
    const took = performance.now() - began;
    if (error || status !== 0) throw new Error(`${this.program} ${args.join(' ')}: ${error?.message ?? stderr}`);
    return before.length ? stderr : took;
  }

  /** In megabytes. Windows has no program that tells it. */
  memory(test) {
    const ask = { darwin: ['-l', /(\d+)\s+maximum resident/, 1e6], linux: ['-v', /Maximum resident.*?(\d+)/, 1e3] }[process.platform];
    if (!ask || !existsSync('/usr/bin/time')) return NaN;
    const once = (i) => Number(ask[1].exec(this.call(test, `${test[0]} ${i}`, ['/usr/bin/time', ask[0]]))?.[1]) / ask[2];
    return at([0, 1, 2].map(once).sort((a, b) => a - b), 0.5);
  }
}

const at = (sorted, share) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))];
const base = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-bench-')));
try {
  const places = positionals.map((program, i) => new Place(base, `p${i}`, program));
  const times = CASES.map(() => places.map(() => []));
  for (let run = -2; run < runs; run += 1) {
    for (const [i, test] of CASES.entries()) {
      for (let turn = 0; turn < places.length; turn += 1) {
        const which = (turn + Math.abs(run)) % places.length;
        const took = places[which].call(test, `s${run}-${i}`);
        if (run >= 0) times[i][which].push(took); // the first calls fill the caches
      }
    }
  }
  const memory = CASES.map((test) => places.map((place) => place.memory(test)));
  const cell = (value, unit) => (Number.isNaN(value) ? '?' : `${value.toFixed(1)} ${unit}`);
  const rows = CASES.map(([name], i) => {
    const each = places.flatMap((_, which) => {
      const sorted = times[i][which].sort((a, b) => a - b);
      return [cell(at(sorted, 0.5), 'ms'), cell(at(sorted, 0.95), 'ms'), cell(memory[i][which], 'MB')];
    });
    return [name, ...each];
  });
  const head = ['case', ...places.flatMap((_, which) => ['median', 'p95', 'memory'].map((what) => `${what} ${which + 1}`))];
  for (const line of [head, head.map(() => '---'), ...rows]) console.log(`| ${line.join(' | ')} |`);
} finally {
  rmSync(base, { recursive: true, force: true });
}
