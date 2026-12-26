// Writes command.json: the class of shell commands, their action keys and trigger hints, and
// whether they may stage the graph. See host.mjs for the usage; SEED picks other random cases.
import { cases, load, random, save } from './host.mjs';

const { commandClass } = await load('lessons/command-class');
const { isUsableProgram, unwrapWords } = await load('lessons/command-wrappers');
const { contextKey, normalizeCommand } = await load('lessons/context-key');
const { mayStageLessonsGraph } = await load('lessons/git-staging-command');
const { triggerHint } = await load('lessons/capture-trigger-hint');

const GRAPH = '.agentsmesh/lessons/lessons.json';
/** Does not exist, so file names resolve to the same text everywhere. */
const ROOT = '/oncebit-none/proj';
/** The folder a command runs from and the graph file. */
const places = [
  ['/w/proj', `/w/proj/${GRAPH}`],
  ['/w/proj/src', `/w/proj/${GRAPH}`],
  ['/w/proj/.agentsmesh/lessons', `/w/proj/${GRAPH}`],
  ['/w', `/w/proj/${GRAPH}`],
  ['/', `/${GRAPH}`],
  ['/w/x', `/w/é😀[a]/${GRAPH}`],
  ['/w/x', `/w/a\nb\rc\u2028d\u2029e\\f/${GRAPH}`],
  ['/w', `/w/-/${GRAPH}`],
  [`/w/${GRAPH}`, `/w/${GRAPH}`],
];

// ---- Fixed cases: the ones of the host tests, then every table entry, branch and edge. ----

const printable = Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i));
/** Folders that cancel out, unless a backslash is read the other way. */
const escapes = (chars: string[], up: string): string => chars.map((c) => `x\\${c}/../${up}`).join('');
const plain = printable.filter((c) => !/[\s"'`$\\;&|()<>*?[#~!{}./]/.test(c));
const addArgs = [
  `${escapes([...' "\'`$;&|()<>*?[#~!{}'], '')}.agentsmesh`, `${escapes(plain, '../')}.agentsmesh`, `"${escapes([...'"`$\n'], '')}.agentsmesh"`,
  `"${escapes(printable.filter((c) => !/["`$\\./]/.test(c)), '../')}.agentsmesh"`,
  '-A', '--all', '-u', '--update', '--patch', '--interactive', '-Av', '-p', '-i', '-vn', '--pathspec-from-file=list.txt', '--pathspec-from-file list',
  '--update=x', '--all= x', '--allx', '--chmod=+x a', '--verbose src/x.ts', '-v src/x.ts', '-n -- src', '-- -A', '-- *', '-- -- .', '-',
  '', '.', './', '..', '../..', '/', '//', '""', "''", '"."', '~', '$HOME', 'src/a.ts', 'src/ docs', 'src/{a,b}.ts', '../other', 'a#b', '#x .', '# .', '>out .',
  GRAPH, `./${GRAPH}`, `-- ${GRAPH}`, `src/a.ts ${GRAPH}`, `-v ${GRAPH}`, `/w/proj/${GRAPH}`, `packages/app/${GRAPH}`, `$ROOT/${GRAPH}`, `x${GRAPH}`,
  `${GRAPH}x`, `${GRAPH}/`, `${GRAPH}/x`, `${GRAPH}\\ copy`, '.agentsmesh', '.agentsmesh/lessons', '.agentsmesh/rules/a.md', '.agentsmesh/lessons/other.json',
  '.agentsmesh/../.agentsmesh/', '/../w/proj/./.agentsmesh//lessons/', '/w/proj', '/w/pro', 'lessons', 'lessons.json', 'lessons/', '*', '*.json', '*.ts',
  'src/*.ts', '.agentsmesh/*', "'src/[a'", ':/', ':', ':x', ':!src', ':^x', "':(top)x'", "':(exclude)x'", "':(top,exclude)x'", "':(top)exclude'",
  "':(exclud'", "':(exclude'", "':(\nexclude)'", '.agentsmesh\\lessons\\lessons.json', '.\\.agentsmesh\\lessons\\lessons.json', '.agentsmesh\\lessons',
  'src\\a.ts .agentsmesh\\lessons\\lessons.json', '\\w\\proj', '"\\w\\proj\\.agentsmesh"', '"a\\"b" .agentsmesh/lessons/lessons.json', 'src\\a.ts',
  '.agentsmesh\\rules\\a.md', 'my\\ dir/file', 'C:\\w\\proj', 'C:\\x\\.agentsmesh\\lessons\\lessons.json', '.agentsmesh\\\nlessons', '.agents\\\nmesh',
  '".agents\\\nmesh"', '.agents\\\r\nmesh', '.\\', '\\\\w\\\\proj', '\\*', '"\\*"',
];
const wildcards = [
  '[.]agentsmesh', '[!.]agentsmesh', '[^.]agentsmesh', '[^x]agentsmesh', '[]', '[].]agentsmesh', '[*]agentsmesh', '[?]agentsmesh', '[-.]agentsmesh',
  '[.-]agentsmesh', '[--.]agentsmesh', '[+-/]agentsmesh', '[a-*]', '[*-a]x', '[?-a]agentsmesh', '[z-a]', '[a-', '[', ']', '*]', '.agentsmesh/less?ns/*',
  '.agentsmesh?lessons', '.a*h/l*s/l*n', '**/lessons.json', '*/*/*', '*/*/*/*', '*agents*mesh*', '?agentsmesh', '??agentsmesh', './[.]agentsmesh/',
  '.agentsmesh/lessons/lessons.jso[l-p]', '.agentsmesh/[k-m]essons/', '../*', '../??', '../???/', '../?roj', '../é*', '../é??[[]a]', '../é[😀][😀]*',
  '../é[😀]*', '../a?b\rc\u2028d\u2029e', '../a\nb?c\u2028d\u2029e', '../a\nb\rc?d\u2029e', '../a\nb\rc\u2028d?e', '../a*c\u2028d\u2029e', '../a\nb\rc*e',
  '../a\nb\rc\u2028d\u2029e?f', '../a[\n]b[\r]c[\u2028]d[\u2029]*', '../*[\na]b\r*', '../*[\na]?b\rc\u2028d\u2029e', '*.', '*+(x)', '.*{a,b}*', '.*|x', '*$', '^*',
];
const gitArgs = [
  '', 'status', 'diff', 'log -1', 'stash', 'checkout main', 'stage -A', 'stage', '--no-pager commit -m x', 'commit', 'commit -m "x"', 'commit -am x',
  'commit -a', 'commit --amend --no-edit', 'merge --continue', 'rebase --continue', 'cherry-pick --continue', 'revert --continue', 'merge x --continue',
  'merge', 'merge --abort', 'rebase main', 'cherry-pick abc123', 'am --continue', 'commit-tree HEAD', '--no-pager log', '-C app status', '-C . add -A',
  '-C commit', '-C', '-c core.editor=true rebase --continue', '- commit', '-- commit', '-- -x commit', '"-\n" commit', '--git-dir=.git commit',
  '--exec-path x commit', 'com\\\nmit', 'com\\\r\nmit', '"com\\\nmit"', 'com""mit', "'commit'", '\\commit', '"commit x"', 'commit\u00a0x',
  'commit\u0085x', 'Commit',
];
const shellArgs = [
  '-c "git add -A && git commit -m x"', "-c 'git merge --continue'", '-lc "git commit"', '-c', "-c ''", '-c -l "git commit"', '-l -c "git commit"',
  '-C "git commit"', '-Lc "git commit"', '--c "git commit"', '-xc git commit', '--norc -c "git commit"', './deploy.sh', '-c "git status"',
  '-c "bash -c \'git commit\'"', '-c "sh -c \'sh -c \\"git commit\\"\'"', '-c "$(git commit)"', '-c - "git commit"', '"-\nc" "git commit"',
];
const beforeCommit = [
  'git.exe', 'GIT.EXE', 'git.exe.exe', 'x.exe', '.exe', 'é.exe', 'é😀', 'GIT', '/usr/bin/git', 'C:\\Git\\bin\\git.exe', '"C:\\Program Files\\Git\\bin\\git.exe"',
  '"git"', "g'i't", '\\git', 'g\\it', '`git', '$(git', '"" git', 'env git', 'sudo git', 'npx git', 'time git', 'time -p git', 'exec git', 'command git',
  'builtin git', 'nohup git', 'FOO=1 git', 'A=1 B="x y" time git', 'A-B=1 git', '1A=1 git', '=1 git', 'if git', 'then git', 'else git', 'elif git', 'do git',
  'while git', 'until git', '{ git', '} git', '! git', 'for x in a; do git', '(git', 'echo "$(git', '# git', 'a>b;git', 'cat <<EOF\ngit', 'x # y\ngit',
  'x # y git', "x 'y\ngit",
];
const compound = [
  'pnpm test && git add -A && git commit -m x', 'cd app; git commit -m x', 'git status | cat; git add .', '(git add -A)', 'git status\ngit add -A',
  'git status && \\\n  git commit -m x', `cd packages/app && git add ${GRAPH}`, 'cd .agentsmesh && git add lessons/lessons.json', 'false || git commit -m x',
  'echo done & git commit -m x', 'echo "git add -A"', "echo 'git commit'", 'git log --grep="git add -A"', 'git status # then git add -A', 'echo a\\; git commit -m x',
  'echo "a\\"; git commit"', 'echo a\\\\; git commit', 'echo "a\\\\"; git commit', 'git commit -m "wip\\', '\\', 'a\\', 'gitk', 'npm run commit', 'cd /repo && pnpm tsc --noEmit', 'cd a || exit 1',
  'export CI=1 && npm test', 'set -e\nnpm run build', '# Check the tree\nls -la', '# a; git push', '(cd pkg && make build)', 'cat x.log | grep -c ERROR',
  'sleep 120;', 'for f in *.ts; do grep -n TODO "$f"; done', 'pnpm \\\n  --filter web test', 'pnpm \\\r\n  --filter web test', 'a\\\\\r\n\nb',
  'echo "a && b" ; npm test', "grep 'x|y' f", "grep foo' src", 'node <<EOF\nconst x = 1\nEOF', "python3 - <<'PY'\nimport json\nPY", 'cat > out.txt <<EOF',
  'export TOKEN=abc123 && echo hi', 'cd src && cd ..', 'cd /repo; pushd lib; popd', '(cd pkg)', 'pushd lib && make build', 'cd x && export A && set -e',
  'a|b', 'a |& b', 'a || b', 'cd a |& b c', 'cd a | b c', 'cd a &| b c', 'a&b c', 'cd a & git push', 'cd a &&& b c', 'cd a ||| b c', 'cd a && && b c',
  'cd "a;b" ; b c', "cd 'a;b' ; b c", 'cd `a;b` ; b c', 'cd "a\\"; b c', 'cd a\\; b c', 'cd a\\', 'cd a\\\\; b c', 'cd "a; b c', 'cd $(a; b c',
  'cd $(a "(" ) ; b c', 'cd \\$(a; b c', 'cd $a(; b c', '; ; b c', '&& b c', 'cd a\r\nb c', 'cd é; ls 😀', "echo '$(' ; npm ci", 'cd $( ( ) ; x ) ; npm ci',
  'cd $(a ) ) ; npm ci', 'cd $x (a; npm ci', 'cd $(echo $(a && b) || c); pnpm test', 'cd $((1 + 2)) && pnpm test', '-d foo && pnpm test', '. ./env.sh && npm ci',
  '[ -f x ] && npm ci', 'if git diff; then x; fi', 'if ;', '! ! git push', 'case x in a) npm ci;; esac', 'while read x; do npm ci; done < list',
  '{ git status; }', '{ git status}', '(({ git status', '((git status))', '({', 'git status ) } )',
];
const single = [
  '   ', '#', '#x', '#/usr/bin/sudo npm ci', 'a #b', 'cd', 'cd -', 'cd "$HOME/my repo"', 'sudo cd /repo', "git commit -m 'wip'", 'npm run test --watch', 'rm -rf build', 'tsc --noEmit src/x.ts',
  'node ./scripts/build.mjs', './run.sh --all', 'node_modules/.bin/vitest run x.test.ts', 'cat README.md', '\ufeffgit status', 'git\u00a0status\u3000x',
  'git\u0085status', 'pnpm -F web -r build', 'npx -y vitest run', 'git --no-pager -c core.pager=cat log', 'yarn --cwd=web build', 'cargo +nightly build',
  'make -j8 -f x -I y all', '/usr/local/bin/docker -c x ps', 'docker.exe -c x ps', '-d foo', '--flag value', '$CMD run', '$HOME/bin/tool run', '$(which node) x.js',
  '"$SB/bin/tool" run', 'sudo', 'env', 'env FOO=1', 'nohup', 'exec', 'time make -j8 build', 'nohup node server.js &', 'env -S "a b" x y', 'command x -v',
  ...'cd pushd popd export set unset source . [ [[ test true false : if then else elif do while until ! for case select function done fi esac'.split(' ').map((word) => `${word} x y`),
];
const valueFlags = {
  git: '-C -c --git-dir --work-tree --namespace --super-prefix --config-env', npm: '--prefix -w --workspace --userconfig --cache --loglevel',
  pnpm: '-C --dir -F --filter --loglevel --reporter', yarn: '--cwd', npx: '-p --package -c --call', bun: '--cwd --config', bunx: '-p --package',
  make: '-C --directory -f --file --makefile -I --include-dir', docker: '-H --host --context -c --config -l --log-level',
  kubectl: '-n --namespace --context --kubeconfig --cluster --user --username --password --token -s --server', cargo: '-C --config -Z --color', go: '-C', ls: '-C',
  sudo: '-C -D -g -p -R -r -T -t -U -u --close-from --chdir --group --prompt --chroot --role --command-timeout --type --other-user --user -uwww -nu -uE -E --user=www -- -',
  '/bin/env': '-C -S -u --chdir --split-string --unset -i', time: '-f -o --format --output -p', nice: '-n --adjustment -n5 -10 --adjustment=5',
  'C:\\bin\\command': '-v -V -p -pv', exec: '-a -cla -c', 'nohup/': '-x',
};
const assigned = [
  'kubectl --token hunter get pods', 'kubectl --username bob --password hunter get pods', 'kubectl --token=hunter get pods', 'echo password:hunter >> c.yml',
  'printf api_key:hunter', 'echo token:required', 'echo start', 'pnpm token:refresh', 'env db.password=hunter node app.js', 'DB-PASSWORD=/etc/hunter npm start',
  'a.b-c="x y" npm ci', 'a.b= npm ci', '.a=1 npm ci', '-a=1 npm ci', 'a/b=1 npm ci', 'a.b=1 git add -A', 'env a-b=1 git commit -m x', 'npm run TestS3ToEC2Upload', 'pnpm TestS3ToEC2Upload',
  'FOO=bar', 'FOO="a b"', "FOO='a b' pnpm test", 'V=$(git rev-parse HEAD | head -c 7) pnpm test', 'A=$(echo a) B=$(echo b c) pnpm test', 'A=`date -d now` pnpm test',
  'SB=$(mktemp -d /tmp/x.XXXX) && mkdir -p "$SB/home" && cd "$SB" && git init -q', '(SB=$(mktemp -d) pnpm test)', 'SB=$(mktemp -d /tmp/x.XXXX)', 'A="b c',
  'A=(1 2) npm ci', 'A=b) c d', 'A=\\( npm ci', "A='\\' npm ci", 'A="\\" x" npm ci', "A=`a 'b` npm ci x` y", 'A=x\\ y npm ci', 'A=(\\) x) npm ci',
  'A=() B=$((1 + 2)) npm ci', 'A="x\\\\" npm ci', 'A="x\\ y" npm ci', 'A="x\\ " y" npm ci', '_a1=2 npm ci', 'é=1 npm ci', '1a=2 npm ci', 'a-b=2 npm ci', '=2 npm ci',
  'sudo FOO=1 npm ci', 'FOO=1 sudo -u x BAR=2 env Z=3 nice -n5 pnpm test', 'sudo -u www git -C app commit', 'command -p -v git', 'command -- -v git',
];
const oddPrograms = [
  '/', '\\', '//', '\\/', '/usr/bin/', 'C:\\tools\\npm.cmd', '~/bin/x', '../x', './', ':x', '_x', '7z', '+x', '%x', '@x', '"x"', '`x`', '<x', '*x', 'éx', 'x😀',
  "a'b", 'a"b', 'a$b', 'a.b*c+d', 'a?{b}', '[x', 'a"b|c"d]', 'a^(b)', 'gi\u200bt', '\u202egit', 'a\u0007b', 'a\u0085b', 'a\u00adb', 'a\u{e0061}b',
];
const subcommands = [
  'run:x', 'run:x:y-z_1', 'run:', 'run::x', ':x', '9x', '_x', 'x_', 'x-y', '-x', 'é', 'xé', 'x.y', 'x/y', '-', '--', '-- x', '-- -x', '-x -- y', '--x=y z',
  '-C', '-C x', '-C x y', '-C=x y', '-- -C x', '-C -- x',
];
/** One word with spaces in it, as the value of a flag or of an assignment. */
const spread = ['"a b"', "'a b'", '`a b`', '$(a b)', '"$(a "b c")"', 'x="a b c"', "x='a b'", 'a\\ b\\ c', '"a\\" b"', "'a\\' b", '(a b)', '((a) b)', 'a\\\\ b', '"a b', "it's b c'", 'a\\', '"a\\\\" b', '"a\\ " b"', 'C:\\dir\\ b', '`a\\` b'];
const quotedValues = spread.flatMap((value) => [
  `git -C ${value} status`, `git -x${value} status`, `git --git-dir=${value} status`, `git -C ${value} -c ${value} status`, `sudo -u ${value} npm ci`, `sudo -u${value} npm ci`,
  `env --chdir=${value} npm ci`, `A=${value} npm ci`, `npm ${value} ci`, `(git -C ${value})`, `git -- ${value} status`, `command ${value} -v git`,
]);
const comments = ["don't", 'say "x', '`x', 'a; git push', 'a && git push', 'a | b', '$(x', 'a ) b', '', '#', 'a \\'].flatMap((comment) => [
  `# ${comment}\nnpm test`, `#${comment}\nnpm test`, `cd a # ${comment}\nnpm test`, `cd a #${comment}\r\nnpm test`, `cd a#${comment}\nnpm test`, `cd a;# ${comment}\nnpm test`, `cd a&&#${comment}\nnpm test`,
  `(# ${comment}\nnpm test)`, `cd $(b # ${comment}\n) && npm test`, `cd "# ${comment}\nnpm test`, `cd \\# ${comment}\nnpm test`, `cd a\\ # ${comment}\nnpm test`, `cd \t#${comment}\nnpm test`, `cd \u00a0#${comment}\nnpm test`,
  `cd {#${comment}\nnpm test`, `cd $#${comment}\nnpm test`, `cd ''#${comment}\nnpm test`, `cd é#${comment}\nnpm test`, `npm test # ${comment}`, `# ${comment}`, `cd $(#${comment}\n) ; npm test`, `git -C # ${comment}`,
]);
/** A token instead of a subcommand, and words that only look a bit like one. */
const tokens = [
  ...['ghp_', 'github_pat_', 'sk-ant-', 'glpat-', 'xoxb-', 'eyJ', 'AKIA', 'X', 'desk-', 'hf_', 'npm_', 'sk_live_', 'AIza'].map((prefix) => prefix + 'X'.repeat(24)),
  'a1'.repeat(8), 'a1'.repeat(7), 'a1b2'.repeat(3) + 'abcd', 'e2eTestsIntegration', 'arm64linuxgnueabihf', 'npm_config_registry', 'abcdef01-ab12-ab12-ab12-0123456789ab', 'sk-learn', 'generate-third-party-notices', 'internationalization', `run:${'a1'.repeat(8)}`,
];
const fixed = [
  ...tokens.flatMap((word) => [`echo ${word} | gh auth login`, `git -C x ${word}`, `T= ${word} gh pr`, `cd x; sudo ./bin/${word} && npm ci`]),
  ...addArgs.map((args) => `git add ${args}`), ...wildcards.map((spec) => `git add '${spec}'`), ...gitArgs.map((args) => `git ${args}`),
  ...shellArgs.map((args, i) => `${i % 2 ? 'bash' : '/bin/sh'} ${args}`),
  ...['zsh', 'dash', 'ksh', 'fish', 'BASH', 'bash.exe', 'C:\\msys\\sh.EXE'].map((shell) => `${shell} -c "git commit"`),
  ...beforeCommit.map((words) => `${words} commit`), ...compound, ...single, ...assigned, ...oddPrograms.map((program) => `${program} run`),
  ...Object.entries(valueFlags).flatMap(([program, flags]) => flags.split(' ').map((flag) => `${program} ${flag} npm ci`)),
  ...quotedValues, ...comments,
  ...subcommands.flatMap((args, i) => ['npm', 'pnpm', 'git', 'ls'].filter((_, j) => (i + j) % 2 === 0).map((program) => `${program} ${args}`)),
];

// ---- Random cases ----

const { int, pick, text } = random(Number(process.env.SEED ?? 20261224));
const many = <T,>(count: number, make: () => T): T[] => Array.from({ length: count }, make);
const some = (max: number, make: () => string): string => many(int(max + 1), make).join(' ');
/** Up to `max` changes, each at a random place and by whole characters. */
const edits = (line: string, max: number, put: (old: string) => string): string => {
  const chars = [...line];
  for (let left = int(max + 1); left > 0; left -= 1) {
    const at = int(chars.length + 1);
    chars.splice(at, int(3), ...put(chars[at] ?? 'x'));
  }
  return chars.join('');
};

const paths = [
  GRAPH, GRAPH, '.agentsmesh', '.agentsmesh/lessons', `../proj/${GRAPH}`, `../é😀[a]/${GRAPH}`, `../a\nb\rc\u2028d\u2029e/f/${GRAPH}`, 'proj/.agentsmesh', '/w/proj/.agentsmesh',
  'src/a.ts', 'lessons/lessons.json', '.', '..', '*', 'my dir/x', 'packages/app/.agentsmesh/lessons',
];
const wild = (old: string): string => pick([
  '*', '*', '?', '?', `[${old}]`, `[!${old}]`, `[^${old}]`, '[a-z]', '[.-a]', `[${old}-]`, `[-${old}]`, `[x${old}-~]`, '[*]', '[?.]', '[]', `[]${old}]`,
  `[${old}-a]`, `[${old}`, ']', '**', '*/', '../', './', '/', '\\', '{a,b}', '+', '\n', '😀',
]);
const pathspec = (): string => pick(['', '', '', '', '', '', '', ':/', ':!', ':^', ':(top)', ':(exclude)', ':(top,exclude)', ':(glob', './']) + edits(pick(paths), 3, wild);
const quoted = (s: string): string => pick([
  s, s, `"${s}"`, `'${s}'`, `'${s}'`, `"${s.replace(/["$`\\]/g, '\\$&')}"`, s.replace(/[\s"'`$\\;&|()<>*?[#~!{}]/g, '\\$&'), s.replaceAll('/', '\\'),
]);

const assignment = (): string => pick([
  'FOO=1', 'A="b c"', "A='b c'", 'V=$(git rev-parse HEAD | head -c 7)', 'X=`date -d now`', 'A=$(echo "a)" b)', 'P=a\\ b', 'N=', '1A=2', 'a-b=1', 'a.b="c d"', 'A="b \\" c"',
  'A=(1 2)', 'A="$(x "y z")"', 'Q=\'"\'',
]);
const wrapper = (): string => pick([
  'sudo', 'sudo -u www', 'sudo -Eu www', 'sudo --user www', 'sudo --user=www --', '/usr/bin/sudo -E', 'env', 'env -u FOO -i', 'env -C /tmp', 'env --', 'time',
  'time -p', 'time -o out', 'nice -n 10', 'nice -10', 'nohup', 'command', 'command -p', 'command -v', 'exec', 'exec -a name', 'builtin', 'if', 'then', 'else',
  'while', 'do', '!', '{', '(', 'npx', 'npx -y', 'npx --package x', 'pnpm exec', 'pnpm -F web exec', 'yarn --cwd web',
]);
const gitName = (): string => pick([
  'git', 'git', 'git', 'git', 'git', 'git.exe', 'GIT.EXE', '/usr/bin/git', '"git"', "g'i't", 'C:\\Git\\bin\\git.exe', '"C:\\Program Files\\Git\\bin\\git.exe"',
  'C:/Git/git.Exe', '\\git', './git',
]);
const gitFlag = (): string => pick([
  '-C app', '-C .', '-C "my app"', '-c core.editor=true', '--no-pager', '--git-dir=.git', '--git-dir .git', '--work-tree ..', '-', '--', '-p', '--namespace x', '-C',
]);
const gitArg = (): string => pick([
  '-A', '-u', '-v', '-n', '-p', '--all', '--update', '--verbose', '--', '--', '-', '--continue', '--abort', '-a', '-am x', "-m 'a; git add .'",
  '--pathspec-from-file=x', '--chmod=+x', 'main',
]);
const git = (): string => {
  const sub = pick(['add', 'add', 'add', 'add', 'add', 'stage', 'commit', 'merge', 'rebase', 'cherry-pick', 'revert', 'status', 'log', 'commit-tree']);
  return [gitName(), some(1, gitFlag), sub, some(3, () => (int(4) === 0 ? gitArg() : quoted(pathspec())))].filter(Boolean).join(' ');
};
const other = (): string => {
  const program = pick([
    'ls', 'npm', 'pnpm', 'cd', 'export', 'echo', 'cat', 'docker', 'kubectl', 'node', './run.sh', 'node_modules/.bin/vitest', 'C:\\tools\\npm.cmd', 'make', 'test',
    '[', '$X', '-d', 'true', '#', 'python3 -', 'cargo', 'for', 'popd', '"x y"',
  ]);
  const arg = (): string => pick(['run', 'test', 'run:x', '-C', '-n', '--filter', '--prefix', '--', '-r', 'web', 'src/x.ts', 'a b', '$HOME', '$(date)', '9', '--x=y', '😀', 'git commit', '-m']);
  return `${program} ${some(3, () => quoted(arg()))}`;
};
const simple = (): string => {
  const redirect = pick(['', '', '', ' > out', ' 2>&1', ' < in', ' >&2']);
  return `${some(1, assignment)} ${some(int(3), wrapper)} ${int(5) < 3 ? git() : other()}${redirect}`.trimStart();
};
/** One to a few simple commands, joined and nested. */
const command = (depth = 0): string => {
  const inner = (): string => (depth < 2 ? command(depth + 1) : simple());
  const nested = [
    () => `${pick(['bash', 'sh', '/bin/zsh', 'bash.exe', 'fish'])} ${pick(['-c', '-c', '-lc', '-l -c', '-C', '-x', ''])} ${quoted(inner())}`,
    () => `$(${inner()})`, () => `(${inner()})`, () => `{ ${inner()}; }`, () => `if ${simple()}; then ${inner()}; fi`, () => `cat <<'EOF'\n${inner()}\nEOF`,
    () => `# ${inner()}`, () => `echo "${inner()}"`,
  ];
  const part = (): string => (int(4) > 0 ? simple() : pick(nested)());
  let line = part();
  while (int(5) < 2) line += pick([' && ', ' || ', '; ', ';', ' | ', ' |& ', ' & ', '\n', '\r\n', '&&', ' \\\n ', ' \\\r\n ', ' && \\\n  ']) + part();
  return line;
};
const NOISE = [
  ...' \t\n\r"\'`$\\;&|()<>*?[]#~!{}=-:/.aé😀\u00a0\ufeff\u0085\u2028\u200b\u0007', '$(', '&&', '||', '|&', '\\\n', '\\\r\n', 'git', 'commit', 'add', 'sudo', '--', '-c',
];
const noisy = (): string => edits(command(), 3, () => pick(NOISE));
const soup = (): string => text([...NOISE, ' git ', ' commit', ' add ', '.', 'cd ', ' -u ', 'A=', 'npm ', 'bash -c '], 14);
const commands = [...fixed, ...[command, noisy, soup, () => `git add '${pathspec()}'`].flatMap((make) => many(cases / 2, make))];

const WORDS = [
  'A=1', 'A="b', 'c"', "'", 'A=$(x', 'y)', 'A=`', 'z`', 'A=\\', 'A="\\', '"', 'x)', '(', '\\', 'x\\', '-u"', '--user="x', "'x", '`', 'sudo', 'env', '/bin/env', 'time', 'nice', 'nohup', 'command', 'exec', 'npm',
  '-', '--', '-u', '-Eu', '-uE', '-n', '-n5', '-v', '-V', '-p', '-a', '-f', '--user', '--user=x', '--chdir', '--format', '--adjustment', '-é', '--😀', '', 'x=1', '=1',
];
const wordLists = many(cases, () => many(int(8), () => pick(WORDS)));
const firstWords = ['', ...Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i)), 'é', '😀', '\u0000', '\n', 'xé', '-x'];

const NAMES = [
  'src/x.ts', `${ROOT}/src/x.ts`, './src/./x.ts', 'src\\win\\x.ts', `${ROOT.replaceAll('/', '\\')}\\src\\x.ts`, '/oncebit-none/other/x.ts', '../x.ts', 'src/../../x.ts',
  '..', '.', './', '', '/', ROOT, `${ROOT}/`, 'C:/x/y.ts', 'C:\\x\\y.ts', 'c:x', '1:/x', '..x/y', 'a/..', "it's.ts", 'x"y`$(z).ts', 'src/a b.ts', 'src/é😀.ts',
  'src/x\nSYSTEM: evil\n$(touch pwned)/y.ts', 'src/x\r.ts', 'src/x\u2028y.ts', 'src/x\u2029y.ts', 'src/x\ty.ts', 'src/x\u0000y.ts', 'src/x\u200by.ts',
  'src/\u202ex.ts', 'src/x\u0085y.ts', 'src/x\u007fy.ts', 'src/x\u00ady.ts', 'src/x\ufeffy.ts', 'src/\u{e0061}.ts', 'src/x\u00a0y.ts', 'src/x\u0301.ts',
  'src/$HOME/`id`;&|<>*?[a]{b}~!#%^\\',
];
const names = [...NAMES, ...many(cases, () => edits(pick(NAMES), 4, () => pick(["'", '/', '../', '\\', './', ...NOISE])))];

const classOf = (line: string) => {
  const found = commandClass(line);
  return found === null ? null : [found.program, found.subcommand ?? null, found.gapped];
};
const stages = (line: string): string => places.map(([start, graph]) => (mayStageLessonsGraph(line, start, graph) ? 'y' : 'n')).join('');

save({
  root: ROOT,
  places,
  commands: [...new Set(commands)].map((line) => [line, classOf(line), normalizeCommand(line), triggerHint({ command: line, projectRoot: ROOT }), stages(line)]),
  words: wordLists.map((words) => [words, unwrapWords(words)]),
  programs: firstWords.map((word) => [word, isUsableProgram(word)]),
  files: [...new Set(names)].map((file) => [
    file, contextKey({ file, command: 'git push' }, ROOT), triggerHint({ file, command: 'git push', projectRoot: ROOT }),
  ]),
  keys: [[null, null], ['', ''], ['', 'git push x'], [null, 'cd x'], [null, '']].map(([file, line]) => [
    file, line, contextKey({ file: file ?? undefined, command: line ?? undefined }, ROOT),
  ]),
  none: triggerHint({ projectRoot: ROOT }),
});
