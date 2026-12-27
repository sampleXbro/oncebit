// Makes the npm packages of a release from its archives: one with the program for each system, and `oncebit`, which
// names them as optional dependencies. A package manager installs only the one that fits, without an install script.
//
// Usage: node scripts/npm.mjs DIST OUT
//   DIST  a folder with oncebit-VERSION-TARGET.tar.gz or .zip. Archives of other systems may be missing.
//   OUT   gets one .tgz for each package. An older one is replaced.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';

/** A Rust target, and its `os` and `cpu` in npm. The Linux programs need no library, so they fit every Linux. */
const SYSTEMS = {
  'aarch64-apple-darwin': ['darwin', 'arm64'],
  'x86_64-apple-darwin': ['darwin', 'x64'],
  'aarch64-unknown-linux-musl': ['linux', 'arm64'],
  'x86_64-unknown-linux-musl': ['linux', 'x64'],
  'aarch64-pc-windows-msvc': ['win32', 'arm64'],
  'x86_64-pc-windows-msvc': ['win32', 'x64'],
};
const SCOPE = '@oncebit';

const root = dirname(import.meta.dirname);
const [dist, out] = process.argv.slice(2).map(path => resolve(path));
if (!out) throw new Error('usage: node scripts/npm.mjs DIST OUT');
const setting = name => readFileSync(join(root, 'Cargo.toml'), 'utf8').match(new RegExp(`^${name} = "(.*)"$`, 'm'))[1];
const version = setting('version');
const common = {
  version,
  homepage: 'https://samplexbro.github.io/oncebit/',
  repository: { type: 'git', url: `git+${setting('repository')}.git` },
  bugs: `${setting('repository')}/issues`,
  license: setting('license'),
};
const isWindows = process.platform === 'win32';
const work = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-npm-')));

function pack(folder, fields) {
  for (const file of ['LICENSE', 'NOTICE']) cpSync(join(root, file), join(folder, file));
  writeFileSync(join(folder, 'package.json'), `${JSON.stringify({ ...fields, publishConfig: { access: 'public' } }, null, 2)}\n`);
  // Windows starts npm through a shell, which would cut a folder with a space in two.
  const env = { ...process.env, npm_config_pack_destination: out };
  execFileSync('npm', ['pack', '--silent', '--offline'], { cwd: folder, env, shell: isWindows, stdio: ['ignore', 'ignore', 'inherit'] });
}

function packProgram([target, [os, cpu]]) {
  const name = `oncebit-${version}-${target}`;
  const archive = join(dist, name + (os === 'win32' ? '.zip' : '.tar.gz'));
  if (!existsSync(archive)) return;
  const folder = join(work, target);
  mkdirSync(folder);
  const program = `oncebit${os === 'win32' ? '.exe' : ''}`;
  // The tar of Windows reads both kinds. Git Bash has another one in front of it, and Linux needs unzip.
  const [command, ...args] = isWindows
    ? [join(process.env.SystemRoot, 'System32/tar.exe'), '-xOf'] : os === 'win32' ? ['unzip', '-p'] : ['tar', '-xzOf'];
  const bytes = execFileSync(command, [...args, archive, `${name}/${program}`], { maxBuffer: 64 * 1024 * 1024 });
  writeFileSync(join(folder, program), bytes, { mode: 0o755 });
  writeFileSync(join(folder, 'README.md'), `The program of [oncebit](${setting('repository')}) for ${os} on ${cpu}. Install \`oncebit\`, not this package.\n`);
  // Yarn keeps packages in zip files. A program must be a real file.
  pack(folder, { name: `${SCOPE}/${os}-${cpu}`, description: `The program of oncebit for ${os} on ${cpu}`, ...common, os: [os], cpu: [cpu], files: [program, 'NOTICE'], preferUnplugged: true });
}

function packMain() {
  const folder = join(work, 'oncebit');
  cpSync(join(root, 'packaging/npm'), folder, { recursive: true });
  cpSync(join(root, 'adapters/node'), join(folder, 'adapters/node'), { recursive: true });
  cpSync(join(root, 'src/mcp/tools.json'), join(folder, 'tools.json'));
  pack(folder, {
    name: 'oncebit',
    description: setting('description'),
    keywords: ['claude-code', 'codex', 'cursor', 'gemini-cli', 'copilot', 'coding-agents', 'agent-memory', 'mcp', 'hooks', 'cli'],
    ...common,
    bin: { oncebit: 'bin/oncebit.cjs' },
    exports: { '.': { types: './index.d.mts', default: './index.mjs' }, './package.json': './package.json' },
    files: ['bin', 'lib', 'adapters', 'index.mjs', 'index.d.mts', 'tools.json', 'NOTICE'],
    engines: { node: '>=18' },
    optionalDependencies: Object.fromEntries(Object.values(SYSTEMS).map(system => [`${SCOPE}/${system.join('-')}`, version])),
  });
}

try {
  mkdirSync(out, { recursive: true });
  Object.entries(SYSTEMS).forEach(packProgram);
  packMain();
} finally {
  rmSync(work, { recursive: true, force: true });
}
