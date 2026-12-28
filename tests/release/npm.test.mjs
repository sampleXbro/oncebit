// The npm packages: what is in them, and that each package manager installs a program that starts.
import { spawnSync } from 'node:child_process';
import { after, describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { basename, delimiter, join } from 'node:path';
import { root, tempDir } from './release.mjs';
import { computer, filesOf, makePackages, manifestOf, run, serveRegistry, version } from './registry.mjs';

const YARN = 'yarn@4.0.2';
const isWindows = process.platform === 'win32';
const dist = process.env.ONCEBIT_DIST;
const noFakes = isWindows && 'the small programs of this test are shell scripts';
const own = `@oncebit/${process.platform}-${process.arch}`;
const has = (command, ...args) => {
  const env = { ...process.env, COREPACK_ENABLE_NETWORK: '0' };
  return spawnSync(command, [...args, '--version'], { shell: isWindows, env }).status !== 0 && `no ${[command, ...args].join(' ')} here`;
};

async function place(t, files) {
  const dir = tempDir(t);
  const { url, taken, outside } = await serveRegistry(t, files);
  t.after(() => assert.deepEqual(outside, []));
  return { dir, taken, url, env: computer(dir, url), project: join(dir, 'project') };
}

/** Stops before a tool asks a public registry, which must not hear our name or get a login. pnpm 11 ignores even the proxy. */
async function onlyLocal({ url, env, project }, command, ...args) {
  const name = args[0] === YARN ? 'npmRegistryServer' : 'registry';
  const { out } = await good(command, [...args, 'config', 'get', name], { cwd: project, env });
  assert.equal(out.trim().replace(/\/$/, ''), url, `${command} would ask another registry`);
}

async function good(...call) {
  const done = await run(...call);
  assert.equal(done.code, 0, `${call[0]} ${call[1].join(' ')}\n${done.out}${done.err}`);
  return done;
}

/** Only the program of this system is there. Yarn 1 downloads all of them and keeps one. */
function onlyOwn(name, taken, modules) {
  if (modules) assert.deepEqual(readdirSync(join(modules, '@oncebit')), [own.split('/')[1]]);
  const names = [...new Set(taken)].sort();
  if (/^yarn( 1)?$/i.test(name)) assert.ok(names.includes(own) && names.includes('oncebit'));
  else assert.deepEqual(names, [own, 'oncebit']);
}

/** Installs for the whole computer. Gives the command, and the folder with the packages when it is easy to find. */
const GLOBAL = {
  npm: async there => {
    const { dir, env } = there;
    await onlyLocal(there, 'npm');
    await good('npm', ['install', '--global', '--prefix', join(dir, 'global'), 'oncebit'], { env });
    const modules = join(dir, 'global', isWindows ? '' : 'lib', 'node_modules/oncebit/node_modules');
    return { command: join(dir, 'global', isWindows ? '' : 'bin', 'oncebit'), modules };
  },
  pnpm: async there => {
    const { env } = there;
    await onlyLocal(there, 'pnpm');
    const folders = [env.PNPM_HOME, join(env.PNPM_HOME, 'bin')];
    const path = { ...env, PATH: [...folders, env.PATH].join(delimiter) };
    await good('pnpm', ['add', '--global', 'oncebit'], { env: path });
    return { command: folders.map(folder => join(folder, 'oncebit')).find(existsSync) };
  },
  yarn: async there => {
    const { dir, env } = there;
    await onlyLocal(there, 'yarn');
    await good('yarn', ['global', 'add', 'oncebit', '--prefix', join(dir, 'global'), '--global-folder', join(dir, 'yarn')], { env });
    return { command: join(dir, 'global/bin/oncebit'), modules: join(dir, 'yarn/node_modules') };
  },
};

describe('the npm packages', { concurrency: 4 }, () => {
  const cleanups = [];
  const once = make => { let made; return () => (made ??= make()); };
  const folder = () => tempDir({ after: clean => cleanups.push(clean) });
  const fakes = once(() => makePackages(folder()));
  const real = once(() => makePackages(folder(), dist));
  after(() => cleanups.forEach(clean => clean()));

  test('each package holds its files and nothing else', { skip: noFakes }, () => {
    const files = fakes();
    const systems = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64'];
    assert.deepEqual(files.map(file => basename(file)), [`oncebit-${version}.tgz`, ...systems.map(system => `oncebit-${system}-${version}.tgz`)]);
    const [main, ...programs] = files;
    assert.deepEqual(filesOf(main), [
      'LICENSE', 'NOTICE', 'README.md', ...['answers.d.mts', 'cache.mjs', 'errors.mjs', 'fields.mjs', 'graph.mjs', 'index.d.mts', 'index.mjs', 'lessons.mjs', 'program.mjs', 'projection.mjs', 'sync.mjs']
        .map(name => `adapters/node/${name}`), 'bin/oncebit.cjs', 'index.d.mts', 'index.mjs', 'lib/about.cjs', 'lib/program.cjs', 'package.json', 'tools.json',
    ]);
    const all = [...systems, 'win32-arm64', 'win32-x64'].map(system => [`@oncebit/${system}`, version]);
    assert.deepEqual(Object.entries(manifestOf(main).optionalDependencies).sort(), all);
    programs.forEach((file, i) => {
      assert.deepEqual(filesOf(file), ['LICENSE', 'NOTICE', 'README.md', 'oncebit', 'package.json']);
      const { name, os, cpu, version: made } = manifestOf(file);
      assert.deepEqual([name, `${os}-${cpu}`, made], [`@oncebit/${systems[i]}`, systems[i], version]);
    });
    // Many teams and pnpm do not run install scripts.
    for (const file of files) assert.equal(manifestOf(file).scripts, undefined);
  });

  for (const [name, install] of Object.entries(GLOBAL)) {
    test(`${name} installs the program of this system for the whole computer`, { skip: noFakes || has(name) }, async t => {
      const there = await place(t, fakes());
      const { command, modules } = await install(there);
      onlyOwn(name, there.taken, modules);
      const call = (args, more) => run(command, args, { env: there.env, ...more });
      assert.equal((await call(['--version'])).out, `${version}\n`);
      assert.equal((await call(['args', 'a b', '', '*', '"q"'])).out, '<a b><><*><"q">');
      assert.equal((await call(['in'], { input: 'é\n{}' })).out, 'é\n{}');
      assert.deepEqual(await call(['code', '2']), { code: 2, signal: null, out: '', err: 'to people\n' });
      assert.deepEqual(await call(['wait'], { stop: 'SIGTERM' }), { code: 5, signal: null, out: 'ready\nstopped\n', err: '' });
    });

    test(`the real program from ${name} takes the first day of a new user`, { skip: !dist ? 'set ONCEBIT_DIST to a folder made by scripts/package.sh' : has(name) }, async t => {
      const there = await place(t, real());
      const paths = [join(root, 'scripts/smoke.sh'), (await install(there)).command];
      const done = await good('sh', paths.map(path => path.replaceAll('\\', '/')), { env: there.env });
      assert.match(done.out, /^Smoke test passed/m);
    });
  }

  const LOCAL = {
    npm: { skip: has('npm'), add: ['npm', 'install', 'oncebit'], start: ['npx', '--no', '--', 'oncebit'], node: ['node'] },
    pnpm: { skip: has('pnpm'), add: ['pnpm', 'add', 'oncebit'], start: ['pnpm', 'exec', 'oncebit'], node: ['node'] },
    'Yarn 1': { skip: has('yarn'), add: ['yarn', 'add', 'oncebit'], start: ['yarn', '--silent', 'oncebit'], node: ['node'] },
    "Yarn 4 with Plug'n'Play": { skip: has('corepack', YARN), add: ['corepack', YARN, 'add', 'oncebit'], start: ['corepack', YARN, 'oncebit'], node: ['corepack', YARN, 'node'] },
  };
  for (const [name, { skip, add, start, node }] of Object.entries(LOCAL)) {
    test(`${name}: the command and the Node.js entry in one project`, { skip: noFakes || skip }, async t => {
      const there = await place(t, fakes());
      const { env, project, taken } = there;
      // Yarn 4 finds an ES module only in a project of them. Its own file ends the search for the project.
      writeFileSync(join(project, 'package.json'), '{ "name": "app", "private": true, "type": "module" }');
      if (name.startsWith('Yarn 4')) writeFileSync(join(project, 'yarn.lock'), '');
      const call = ([command, ...args], ...more) => good(command, [...args, ...more], { cwd: project, env });
      await onlyLocal(there, ...add.slice(0, add.indexOf(add.includes('add') ? 'add' : 'install')));
      await call(add);
      // pnpm hides what the project did not ask for, and Yarn 4 has no such folder.
      if (existsSync(join(project, 'node_modules/@oncebit'))) onlyOwn(name, taken, join(project, 'node_modules'));
      else assert.deepEqual([...new Set(taken)].sort(), [own, 'oncebit']);
      assert.match((await call(start, 'args', 'a b')).out, /^<a b>\n?$/);
      writeFileSync(join(project, 'app.mjs'), `import { lessons, programPath } from 'oncebit';
        console.log(JSON.stringify([programPath().split(/[\\\\/]/).at(-1), await lessons(['query', '--file', 'src/a.ts'])]));`);
      assert.deepEqual(JSON.parse((await call(node, 'app.mjs')).out), ['oncebit', { folder: realpathSync(project), file: 'src/a.ts' }]);
    });
  }

  test('a signal that comes while the program starts reaches it', { skip: noFakes || has('npm') }, async t => {
    const there = await place(t, fakes());
    const { command } = await GLOBAL.npm(there);
    // A busy computer can stop the script right behind the start of the program. This makes such a moment.
    const slow = join(there.dir, 'slow.cjs');
    writeFileSync(slow, `const child = require('node:child_process');
      const { spawn } = child;
      child.spawn = (...call) => {
        const made = spawn(...call);
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 500);
        return made;
      };`);
    const env = { ...there.env, NODE_OPTIONS: `--require "${slow}"` };
    const done = await run(command, ['wait'], { env, stop: 'SIGTERM', limit: 10_000 });
    assert.deepEqual(done, { code: 5, signal: null, out: 'ready\nstopped\n', err: '' });
  });

  test('without the package of this system the command says what to do', { skip: noFakes }, async t => {
    const there = await place(t, fakes());
    const { command, modules } = await GLOBAL.npm(there);
    rmSync(modules, { recursive: true });
    const done = await run(command, ['--version'], { env: there.env });
    assert.deepEqual([done.code, done.out], [1, '']);
    assert.match(done.err, new RegExp(`^oncebit: the package ${own} is missing\\. Install oncebit again on this computer, with optional dependencies`));
  });
});
