// Random hook payloads from a seed: combinations of hosts, tools and fields nobody wrote a step for.
// ONCEBIT_RANDOM sets how many sequences, ONCEBIT_SEED the first seed.
import { random } from '../../golden/export/host.mjs';
import { CONFIG, GRAPH, graph, hook } from '../steps.mjs';

const FILES = ['src/cli/main.ts', 'src/index.ts', 'src/cli/print.test.ts', 'docs/guide.md', 'a b/ü.txt', 'packages/app/view.tsx', 'it\'s.ts'];
const PLACES = ['', '', '', '{root}/', './', 'src/../', '{side}/elsewhere/'];
const GLOBS = ['src/**', 'src/cli/*.ts', '**/*.test.ts', '*.md', 'docs/**', 'a b/*', 'packages/*/**', '!src/cli/**', '**/*'];
const COMMANDS = [
  'npm test', 'git commit -m "wip"', 'npm run build -- --watch', 'git add -A', 'ls -la', 'cd app && CI=1 npm test',
  'sudo rm -rf dist | tee log', 'cat docs/guide.md', 'bash -lc "git push"', '',
];
const PATTERNS = ['\\bnpm test\\b', '\\bgit (add|commit)\\b', 'rm -rf', 'npm run', '^cat', '(a+)+$', '(x', '.*'];
const WORDS = ['installer', 'release notes', 'windows paths', 'the', 'snapshot', 'übung', 'type-check', 'camelCaseWord', 'x', '42', 'secret'];
const ERRORS = [
  'error TS2322: Type string is not assignable to type number', 'Exit code 1\n\nError: ENOENT: no such file, open \'dist/7.js\'',
  'Exit code 2', 'Timed out after 30s', '\u001b[31mFAIL\u001b[0m a.test.ts (3 tests)', '   ', '',
];
const TOOLS = ['Edit', 'Edit', 'Write', 'MultiEdit', 'NotebookEdit', 'Bash', 'Bash', 'Read', 'grep_search', 'apply_patch', 'mcp__x__y', undefined];
const ODD = [null, 5, true, [], ['src/index.ts'], {}, ''];
const CONFIGS = [{}, { telemetry: true }, { outcomeLog: false }, { recallMaxTokens: 20 }, { recallMaxTokens: 5000, recallLimit: 1 }, '{', null];
const TIME = '2026-09-22T10:00:00Z';

function sequence(seed, length = 25) {
  const { int, pick } = random(seed);
  const chance = (percent) => int(100) < percent;
  /** Mostly one of the first two, so that actions come back. */
  const often = (list) => (chance(60) ? list[int(2)] : pick(list));
  /** `{ name: value }` in this many of a hundred cases, now and then with a value of the wrong type. */
  const some = (percent, name, make) => (chance(percent) ? { [name]: chance(4) ? pick(ODD) : make() } : {});
  const list = (max, make) => Array.from({ length: 1 + int(max) }, make);
  const file = () => pick(PLACES) + often(FILES);
  const words = () => list(6, () => pick(WORDS)).join(pick([' ', '-', '\n', ', ']));
  const change = () => `*** ${pick(['Update', 'Add', 'Delete'])} File: ${file()}\n+${words()}`;
  const patch = () => ['*** Begin Patch', ...list(3, change), '*** End Patch'].join('\n');
  const session = () => pick(['s1', 's1', 's1', 's2', undefined]);

  const input = () => ({
    ...some(60, 'file_path', file), ...some(5, 'notebook_path', file), ...some(8, 'path', file),
    ...some(40, 'command', () => (chance(10) ? patch() : often(COMMANDS))), ...some(8, 'patch', patch),
    ...some(20, 'content', words), ...some(25, 'new_string', words), ...some(8, 'edits', () => list(3, () => ({ new_string: words() }))),
  });
  const action = () => ({ tool_name: pick(TOOLS), tool_input: chance(50) ? { command: often(COMMANDS) } : input() });
  const trouble = () => pick([
    () => ({ error: often(ERRORS) }), () => ({ tool_error: often(ERRORS) }), () => ({ tool_response: often(ERRORS) }),
    () => ({
      tool_response: { ...some(70, 'is_error', () => true), ...some(30, 'exit_code', () => int(3)), ...some(70, 'stderr', () => often(ERRORS)), stdout: words() },
    }),
  ])();
  /** One command that comes back and fails in the same way, for the second note and the warning. */
  const usual = { tool_name: 'Bash', tool_input: { command: often(COMMANDS) } };
  const problem = { error: often(ERRORS) };
  const call = () => ({
    hook_event_name: pick(['PreToolUse', 'PreToolUse', 'PreToolUse', 'PostToolUse', undefined, 'Stop']), ...(chance(25) ? usual : action()),
  });
  const lost = () => ({
    hook_event_name: pick(['PostToolUseFailure', 'PostToolUseFailure', 'PostToolUse']),
    ...(chance(45) ? { ...usual, ...problem } : { ...action(), ...trouble() }), ...some(5, 'is_interrupt', () => true),
  });
  const task = () => ({ hook_event_name: 'UserPromptSubmit', ...some(90, 'prompt', words), ...some(10, 'user_message', words) });
  const start = () => ({ hook_event_name: 'SessionStart', ...some(90, 'source', () => pick(['startup', 'resume', 'clear', 'compact'])) });
  const claude = () => ({
    session_id: session(), ...some(10, 'agent_id', () => 'a1'), ...pick([call, call, call, call, call, lost, lost, lost, lost, task, task, start])(),
  });

  /** What the other hosts send: Gemini CLI, Cursor, Copilot CLI and Copilot in VS Code. */
  const copilot = () => ({ sessionId: session(), timestamp: 1, cwd: '{root}' });
  const other = () => pick([
    () => ({ session_id: session(), timestamp: TIME, transcript_path: '/t', hook_event_name: 'BeforeAgent', prompt: words() }),
    () => ({ session_id: session(), timestamp: TIME, transcript_path: '/t', hook_event_name: 'AfterTool', ...action(), ...trouble() }),
    () => ({ conversation_id: session(), hook_event_name: 'sessionStart', workspace_roots: ['{root}'] }),
    () => ({
      conversation_id: session(), hook_event_name: 'postToolUseFailure', ...action(), error_message: often(ERRORS),
      ...some(20, 'failure_type', () => 'permission_denied'),
    }),
    () => ({ ...copilot(), source: pick(['new', 'startup', 'resume']), ...some(70, 'initialPrompt', words) }),
    () => ({ ...copilot(), toolName: pick(TOOLS), toolArgs: chance(50) ? input() : JSON.stringify(input()), error: often(ERRORS) }),
    () => ({ hook_event_name: 'SessionStart', session_id: session(), timestamp: TIME, source: 'new', ...some(70, 'initial_prompt', words) }),
  ])();

  const step = () => {
    const payload = chance(20) ? other() : claude();
    return hook(payload, { env: { ...(chance(10) && { AGENTSMESH_SESSION_ID: 'e1' }), ...(chance(5) && { AGENTSMESH_LESSONS_OUTCOME_LOG: '0' }) } });
  };
  const rows = Array.from({ length: 16 }, (_, i) => [`l-${i}`, [
    `Rule ${i}: ${words().replaceAll('\n', ' ')}.`, `t${int(3)}`,
    { files: chance(60) ? list(2, () => pick(GLOBS)) : [], commands: chance(40) ? [pick(PATTERNS)] : [], keywords: chance(40) ? [pick(WORDS)] : [] },
    { createdAt: `2026-01-1${int(10)}`, ...(chance(12) && { scope: 'always' }), ...(chance(8) && { status: 'deprecated' }) },
  ]]);
  const steps = Array.from({ length }, () => (chance(8) ? [{ files: { [CONFIG]: pick(CONFIGS) } }, step()] : [step()])).flat();
  return { name: `random payloads, seed ${seed}`, files: { [GRAPH]: graph(Object.fromEntries(rows)) }, steps };
}

const first = Number(process.env.ONCEBIT_SEED ?? 1);
export default Array.from({ length: Number(process.env.ONCEBIT_RANDOM ?? 1) }, (_, i) => sequence(first + i));
