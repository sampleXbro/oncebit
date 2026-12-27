// Writes error-class.json: which line of a failed command names the error, and the class it gets.
// Usage: cd AGENTSMESH && CASES=150 SEED=5 node_modules/.bin/tsx error-class.mts OUT
import { cases, load, random, save } from './host.mjs';

const { errorClass, errorWords } = await load('lessons/error-class');
/** The table of the host's own tests: what about 60 common tools print when they fail. */
const { TOOL_FAILURES } = await load('../tests/unit/lessons/tool-failures');

const HEADER = 'Exit code 1';
const tools: string[] = TOOL_FAILURES.map(([, lines]: [string, string[]]) => lines.join('\n'));

// ---- One line each, behind a line that names nothing. Every branch of the patterns, and what just misses it.
const leads = ['a.c:3:5: ', '[x] ', '│ ', '#5 1.2 ', 'a/b test: ', '- - - ', '- - - - ', 'word ', '\u00a0- ', 'E ', 'E   ', '_ ', 'a_ ', 'é ', '😀 ', '-\u2028'];
const names = [
  'error: x y z', 'Error: boom', 'TypeError: boom', 'my.pkg.FooException: boom', 'error[E0425]: boom', 'Error [ERR_X]: boom', 'Error  [ERR_X]: boom', 'Error [a-b]: boom',
  'fatal: boom', 'panic: boom', 'Fatal error: boom', 'PHP Fatal error:  boom', 'one two three error: boom', '1st error: boom', 'error:boom', 'error:', 'errors: boom', 'terror: boom',
  'KeyError', 'x KeyError', 'E   KeyError', 'FooException', 'Exception', 'error', 'KeyErrors', 'error TS1: boom', 'error  boom', '[error] boom', '[ERROR]boom', 'error boom', 'error-boom here',
  'ERR_PNPM_X  boom', '[ERR_PNPM_X] boom', 'ERR_ boom', 'npm error boom', 'npm ERR! boom', 'npm err boom', 'npm  error  boom', 'npm error code 1', 'npm error code ENOENT', 'npm error errno 1', 'npm error path /x', 'npm error syscall open',
  'An error occurred', 'CMake Error at x', 'an errors x', 'Exception in thread "main" boom', "thread 'main' panicked at src/a.rs:1:2:", 'thread panicked at x', 'What went wrong:', 'E: boom now', 'e:boom', 'CONFLICT (content): x', 'CONFLICT content',
  '! [rejected] main', '! [remote rejected] main', '! [new] main', 'curl: (7) boom', 'curl: boom', 'gh: boom', 'ghx: boom', 'Traceback (most recent call last):',
  'Command timed out after 5m 0s', 'command timed out after 5m 0s', 'FAIL  a.ts > b > c', 'FAIL a.ts >b', 'FAILED a/b.py::test_x - boom', 'FAIL: test_x', 'FAIL a.ts', '--- FAIL: TestX (0.00s)', 'fail: x',
  '● a › b', '●a', '● Console', '● Test suite failed to run', 'not ok 1 - b', 'not ok - b', '1) b', '12) b', '1)b', '(1) b', 'x 1) b', '- 1) b', '(fail) b [1ms]', 'test a::b ... FAILED', 'a ... FAILED (5ms)', '... FAILED', 'A > b FAILED', 'A > b FAILED x', 'Failed A [5 ms]', 'Failed A b',
  '✖ a (0.5ms)', '✖ a (5 ms)', '✖ 1 problem (1 error, 0 warnings)', '✖ a (.5ms)',
  '✓ a error: b', '√ error: b', '✔ error: b', 'ok 1 - error: b', 'ok error: b', 'PASS error: b', 'passed error: b', 'passing error: b', 'pass, error: b', 'warn error: b', '[warn] error: b', 'warning: error: b', 'WARNINGS error: b', 'info: error: b', 'note: error: b', 'hint: error: b', 'debug: error: b', 'npm warn error: b', 'npm notice error: b', 'error: b ... ok', 'error: b ... okay',
  './main.go:5:2: boom', 'main.go:5: boom', 'main.go:5:2:boom', 'subprocess.TimeoutExpired: boom', 'a.b.C: boom', 'a.b: boom', 'A.B : boom', 'Foo.bar: boom',
  'cat: x: No such file or directory', 'sh: x: command not found', 'zsh: no matches found: x', 'x: Permission denied', 'No test files found', 'No tests found', 'x is not recognized', 'Connection refused', 'it timed out', 'undefined: x', 'undefined x', 'Segmentation fault: 11', 'out of memory', 'Killed: 9',
  'It cannot be', 'It cannot', "I can't be", 'It could not be', "It couldn't be", 'Unable to be', 'x not found', 'no such x', 'x denied', 'x refused', 'Unexpected x', 'unexpectedly x',
  'say "command not found"', "say 'cannot be'", '"error: x y z"', '* It cannot be', '# It cannot be', '// It cannot be', '/* It cannot be', '/** It cannot be', '*It cannot be', '12: * It cannot be', '* x: Permission denied', '# error: boom',
  'error: string;', 'error: string,', 'error: f(', 'error: a[', 'error: a]', 'error: a)', 'It cannot be;', '1) b,', 'FAIL a > b (',
  'error: script "x" exited with code 1', 'error: exit code: 1', 'error: exit status 1', 'error: exiting with code 1', 'error: due to 1 previous error', 'error: test failed, to rerun pass `--lib`', '[ELIFECYCLE] error: x y', 'error Command failed', 'Error: Command failed: git x', 'error: exited code 1',
  '> error: x y', '$ error: x y', '>error: x y', '$error: x y', 'src/a.ts', '{"a":"b"}', ' M a.ts', 'abc', 'ab', 'a1bc', 'été', 'Ошибка: файл не найден', 'да', '错误: 文件不存在', '错误', '── ✕ ×', 'ﬁﬂﬃ', '\u00de\u00df\u1fff', '\u3040\ud7ff\u4e00', '\u2000\u303f\u2c00', 'code', 'npm error', 'fatal error', 'Compilation error', 'error during build:', 'path syscall',
];
const status = ['http', 'HTTPError', 'status', 'statusCode', 'status_code', 'exit code', 'error', 'errors', 'errored', 'decode', 'é error', '9code'].flatMap((label) =>
  [': 404', ' 503', '=451', ' (429)', ':(=404', ': (=404', '404', ': E403', ': EE403', ' 400.', ' 400.5', ': 404:7', ': 404,7', ': 404, 7', ' 404x', ' 404_', ' 4040', ' 440', ' 452', ' 530', ' 529', ' 399', ' -404', ' 404:7error: 503', '\u00a0404', '\t404'].map((tail) => `x ${label}${tail} y`));
const files = ['a/b.py::test_x', 'a/b.py::T::test_x[1/2]', 'a/b.py::1x', 'a\\CartTest::testAdd', 'a/b::c', 'CartTest::testAdd', 'a/b.py:test_x', 'a/b.py::', 'Test::a/b', 'a/b.pyc::x', 'https://[::1]:3/x', 'a/Test::é', 'a/b.py::sk-test', 'a/b.py::x Test::y'];

const single = [...names, ...status, ...files].flatMap((line) => [`${HEADER}\nfirst line\n${line}\nlast line`, `${HEADER}\n${line}`]);
const behind = names.flatMap((line, i) => [`${HEADER}\nfirst line\n${leads[i % leads.length]}${line}\nlast line`]);

// ---- Any mix of them.
const { int, pick, text } = random(Number(process.env.SEED ?? 5));
const some = (count: number, make: () => string): string[] => Array.from({ length: Math.ceil(count) }, make);
const allLines = [...names, ...status, ...files, ...tools.flatMap((output) => output.split('\n')), 'plain words', 'more words', '', '   '];
const cut = (line: string): string => (int(4) === 0 ? line.slice(int(6), line.length - int(6)) : line);
const line = (): string => (int(3) === 0 ? pick(leads) : '') + cut(pick(allLines)) + (int(6) === 0 ? ` ${cut(pick(allLines))}` : '');
const output = (): string => some(1 + int(7), line).join(pick(['\n', '\n', '\n', '\r\n', '\n\n']));
const pieces = [
  ...'-:[]().>$●✖✓*#/! \t\n'.split(''), ' ', ' ', '\n', 'error', 'Error', 'fatal', 'E', 'npm ', 'FAIL', 'FAILED', ' > ', '::', '... ', 'ok', '1)', '404', '503', 'status', 'code', 'cannot ', 'abc', 'x', 'Test', '.py', 'й', 'ф', '\u4e00', '\u00df', '\u2c00', 'exit code', 'ms)', '\u2026', '"', "'",
];
const long = [`${'x '.repeat(95)}error: b`, `${'- '.repeat(2)}${'x'.repeat(190)} error: b`, `- ${'y'.repeat(196)}ok`, `error: ${'😀'.repeat(120)};`, `${'😀'.repeat(99)}a cannot b`, `${'😀'.repeat(96)} cannot b`, `${' '.repeat(5)}${'z'.repeat(130)}`];

const texts = [
  ...tools.flatMap((output) => [`${HEADER}\n${output}`, output]), ...single, ...behind, ...long.map((line) => `${HEADER}\nfirst line\n${line}`),
  ...some(cases * 2, () => `${HEADER}\n${output()}`), ...some(cases, output), ...some(cases, () => `${HEADER}\n${text(pieces, 24)}`),
].map((text) => text.toWellFormed());

/** The text, its class, and its class when a command printed it. */
const classes = (text: string) => [false, true].map((fromCommand) => errorClass(text, fromCommand)?.toWellFormed() ?? null);
/** The error behind the name of a failed test. */
const second = (text: string) => errorWords(text, true)?.split('\n')[1]?.toWellFormed() ?? null;
save({ outputs: [...new Set(texts)].map((text) => [text, ...classes(text), second(text)]) });
