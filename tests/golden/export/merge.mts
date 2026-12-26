// Writes merge.json: launcher lookups and conflict texts of the host. See host.mjs for the usage.
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { gitOperation } = await load('lessons/git-operation');
const { commandLauncherExists, commandProgram, localBinExists } = await load('lessons/launcher');
const { mergeDriverSetupLine } = await load('lessons/merge-driver-setup');
const { wholeFileConflict } = await load('lessons/textual-merge');

// A Git hook names its repository in the environment, and that must never become the one used here.
for (const name of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE', 'GIT_COMMON_DIR']) delete process.env[name];

const { pick, text } = random(7);
const folder = mkdtempSync(join(tmpdir(), 'oncebit-golden-'));

// ---- Launchers: `{root}` stands for the folder that holds the files. ----

const files = [
  'bin/tool', 'bin/my tool', 'bin/-x', 'cache/_npx/a1/node_modules/.bin/only-npx', 'app/node_modules/.bin/only-app', 'app/node_modules/.bin/tool',
  'node_modules/bin/plain', '_npx-old/plain', 'odd/.bin/plain', 'repo/node_modules/.bin/tool.cmd', 'repo/node_modules/.bin/other', 'repo/packages/app/x', 'bin/folder/x',
];
for (const file of files) {
  mkdirSync(dirname(join(folder, file)), { recursive: true });
  writeFileSync(join(folder, file), '');
}
const full = (path: string): string => path.replaceAll('{root}', folder);

const commands = [
  '', '   ', '\t\n', 'tool', 'tool lessons merge-driver %O %A %B', ' \u00a0\ufefftool x', 'missing x', 'folder', 'my tool', '"my tool" x', "'my tool' x", "'my tool", '"my tool', '"tool"x', '""', "''", '"" tool',
  `"'tool'"`, `'"tool"'`, '-x', '--x', 'only-npx', 'only-app', 'plain', '{root}/bin/tool', '{root}/bin/none', '"{root}/bin/my tool" x', '{root}/bin/my tool x', '{root}/bin', './tool', 'bin/tool', 'a\\tool', '.', '..', 'tool\u0085x', 'tool\u2028x',
];
const folders = [
  '{root}/bin', '{root}/bin/', '{root}/odd/../bin', '{root}/nowhere', '', '{root}/cache/_npx/a1/node_modules/.bin', '{root}/app/node_modules/.bin', '{root}/app/node_modules/.bin//', '{root}/app//node_modules/.bin',
  '{root}/node_modules/bin', '{root}/_npx-old', '{root}/odd/.bin', '{root}/bin/tool', '/', '.', 'node_modules/.bin',
];
const words = ['tool', 'my tool', '"', "'", ' ', '\t', '/', '\\', '-x', 'é', '\u00a0', '\u0085', '{root}/bin/', '%O'];
const programs = [...commands, ...Array.from({ length: cases }, () => text(words, 5))].map((command) => [command, commandProgram(command)]);
const paths = [...folders, ...Array.from({ length: 40 }, () => [pick(folders), pick(folders), pick(folders)].join(':'))];
const found = (path: string): string[] => commands.filter((command) => commandLauncherExists(full(command), { PATH: full(path) }, 'linux'));
const starts = ['{root}', '{root}/repo', '{root}/repo/packages/app', '{root}/repo/missing', '{root}/app', '{root}/bin', '/'];
const bins = starts.map((from) => [from, ['tool', 'other', 'only-app', 'x'].filter((name) => localBinExists(full(from), name))]);
const launchers = { files, commands, programs, paths: paths.map((path) => [path, found(path)]), bins };
rmSync(folder, { recursive: true, force: true });

// ---- Unfinished Git operations: every mix of the marks that Git leaves. ----

const marks = ['MERGE_HEAD', 'REVERT_HEAD', 'CHERRY_PICK_HEAD', 'rebase-apply', 'rebase-merge'];
const operations = Array.from({ length: 1 << marks.length }, (_, bits) => marks.filter((_, i) => bits & (1 << i))).map((present) => {
  const repo = mkdtempSync(join(tmpdir(), 'oncebit-golden-'));
  execFileSync('git', ['init', '-q'], { cwd: repo });
  for (const name of present) writeFileSync(join(repo, '.git', name), '');
  const operation = gitOperation(repo);
  rmSync(repo, { recursive: true, force: true });
  return [present, operation];
});

// ---- One conflict over whole files. ----

const texts = ['', 'a', 'a\n', 'a\nb', '\n', 'a\r\n', 'a\r', '=======\n'];
const places = texts.flatMap((odd) => [[odd, 'ours\n', 'theirs'], ['base', odd, 'theirs\n'], ['base\n', 'ours', odd]]);
const conflicts = places.map(([base, ours, theirs]) => [base, ours, theirs, wholeFileConflict(ours, theirs, base)]);

// ---- What people read about the merge driver. ----

const command = 'agentsmesh lessons merge-driver %O %A %B';
const setups = [
  ...['configured', 'updated', 'unchanged', 'skipped'].map((status) => ({ status, command })),
  { status: 'custom', command, existing: 'my-merge "%O" %A %B' }, { status: 'custom', command, existing: '' }, { status: 'custom', command, existing: 'x', reason: 'no program' }, { status: 'failed', command, reason: 'git config failed (x)' },
];
const lines = setups.map((setup) => {
  const line = mergeDriverSetupLine(setup);
  return [rename(JSON.stringify(setup)), line && rename(line)];
});

save({ launchers, operations, conflicts, lines });
