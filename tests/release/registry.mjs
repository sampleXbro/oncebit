// The npm packages of a release, and a registry for them on this computer. Nothing is asked elsewhere.
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { mkdirSync, readFileSync, readdirSync, realpathSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { packFakes, root, tempDir } from './release.mjs';

const isWindows = process.platform === 'win32';
export const version = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "(.*)"$/m)[1];

/** What a caller can see of a program: its arguments, its input, its exit code and how it ends. */
const FAKE = target => `#!/bin/sh
while :; do case "$1" in --json | --root=* | --folder=* | --as=* | --marker=*) shift ;; *) break ;; esac; done
case "$1" in
  --target) echo ${target} ;;
  args) shift; printf '<%s>' "$@" ;;
  in) cat ;;
  code) echo "to people" >&2; exit "$2" ;;
  wait) trap 'echo stopped; exit 5' TERM; echo ready; while :; do sleep 0.05; done ;;
  end) kill -KILL $$ ;;
  query) printf '{"success":true,"data":{"folder":"%s","file":"%s"}}' "$(pwd -P)" "$3" ;;
  *) echo ${version} ;;
esac
`;

export function makePackages(dir, dist) {
  if (!dist) packFakes(dist = join(dir, 'dist'), version, FAKE);
  const out = join(dir, 'packages');
  const done = spawnSync(process.execPath, [join(root, 'scripts/npm.mjs'), dist, out], { encoding: 'utf8' });
  if (done.status !== 0) throw new Error(done.stderr);
  return readdirSync(out).sort().map(name => join(out, name));
}

/** A folder with the packages below `node_modules`, and the program of this system when it is wanted. */
export function unpacked(t, withProgram) {
  const dir = realpathSync(tempDir(t));
  const files = makePackages(dir);
  const program = `@oncebit/${process.platform}-${process.arch}`;
  for (const name of ['oncebit', ...(withProgram ? [program] : [])]) {
    const folder = join(dir, 'node_modules', name);
    mkdirSync(folder, { recursive: true });
    tar('-xzf', files.find(file => manifestOf(file).name === name), '--strip-components', '1', '-C', folder);
  }
  return { dir, program: join(dir, 'node_modules', program, 'oncebit') };
}

/** In the folder of the file: for the `tar` of Git the `D:` of a Windows path is the name of another computer. */
function tar(what, file, ...names) {
  const done = spawnSync('tar', [what, basename(file), ...names], { cwd: dirname(file), encoding: 'utf8' });
  if (done.status !== 0) throw new Error(`tar ${what} ${file}: ${done.error?.message ?? done.stderr}`);
  return done.stdout;
}

export const filesOf = file => tar('-tzf', file).trim().split('\n').map(name => name.replace(/^package\//, '')).sort();
export const manifestOf = file => JSON.parse(tar('-xOzf', file, 'package/package.json'));

/**
 * Serves the packages. `taken` gets the name of each one that was downloaded. It is also the proxy for other addresses:
 * `outside` gets each request for one of them. Not every tool uses a proxy.
 */
export async function serveRegistry(t, files) {
  const [taken, outside] = [[], []];
  const packages = new Map(files.map(file => [manifestOf(file).name, file]));
  const systems = Object.keys(manifestOf(packages.get('oncebit')).optionalDependencies);
  let url;
  const about = name => {
    const file = packages.get(name);
    const [os, cpu] = name.split('/').at(-1).split('-');
    // The archives of some systems are not here. A real registry has all packages.
    const manifest = file ? manifestOf(file) : { name, version, os: [os], cpu: [cpu] };
    const hash = (kind, form) => createHash(kind).update(file ? readFileSync(file) : name).digest(form);
    const dist = { tarball: `${url}/-/${file ? basename(file) : 'missing.tgz'}`, integrity: `sha512-${hash('sha512', 'base64')}`, shasum: hash('sha1', 'hex') };
    return { name, 'dist-tags': { latest: version }, versions: { [version]: { ...manifest, _id: `${name}@${version}`, dist } } };
  };
  const server = createServer((request, response) => {
    if (!request.url.startsWith('/')) {
      outside.push(request.url);
      return response.writeHead(403).end();
    }
    const path = decodeURIComponent(request.url).slice(1);
    const wanted = files.find(file => path === `-/${basename(file)}`);
    if (wanted) {
      taken.push(manifestOf(wanted).name);
      return response.end(readFileSync(wanted));
    }
    if (packages.has(path) || systems.includes(path)) return response.setHeader('content-type', 'application/json').end(JSON.stringify(about(path)));
    return response.writeHead(404).end('{}');
  });
  server.on('connect', (request, socket) => { outside.push(request.url); socket.end('HTTP/1.1 403 Forbidden\r\n\r\n'); });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  url = `http://127.0.0.1:${server.address().port}`;
  t.after(() => { server.closeAllConnections(); server.close(); });
  return { url, taken, outside };
}

/** One computer with nothing installed. No setting and no login of the person who runs the test counts. */
export function computer(dir, registry) {
  for (const name of ['home', 'tmp', 'project']) mkdirSync(join(dir, name));
  const kept = Object.entries(process.env).filter(([name]) => !/^(npm_|pnpm_|yarn_|corepack_|xdg_)|proxy|token|auth/i.test(name));
  const home = join(dir, 'home');
  // Each tool reads the registry from another place, and pnpm 11 no longer from `npm_config_registry`.
  for (const folder of [home, join(dir, 'project')]) writeFileSync(join(folder, '.npmrc'), `registry=${registry}/\n`);
  const cache = process.env.COREPACK_HOME ?? join(process.env.HOME ?? process.env.LOCALAPPDATA ?? '', process.env.HOME ? '.cache/node/corepack' : 'node/corepack');
  const settings = { registry, update_notifier: 'false', fetch_retries: '0' };
  return {
    ...Object.fromEntries(kept), HOME: home, USERPROFILE: home, TMPDIR: join(dir, 'tmp'),
    XDG_DATA_HOME: join(home, 'data'), XDG_CONFIG_HOME: join(home, 'config'), XDG_CACHE_HOME: join(home, 'cache'), XDG_STATE_HOME: join(home, 'state'),
    ...Object.fromEntries(['npm', 'pnpm'].flatMap(tool => Object.entries(settings).map(([name, value]) => [`${tool}_config_${name}`, value]))),
    npm_config_cache: join(home, 'npm-cache'), npm_config_userconfig: join(home, '.npmrc'), npm_config_audit: 'false', npm_config_fund: 'false',
    pnpm_config_store_dir: join(home, 'store'), PNPM_HOME: join(home, 'pnpm'), YARN_REGISTRY: registry, YARN_CACHE_FOLDER: join(home, 'yarn-cache'), YARN_NPM_REGISTRY_SERVER: registry,
    YARN_UNSAFE_HTTP_WHITELIST: '127.0.0.1', YARN_ENABLE_TELEMETRY: '0', YARN_GLOBAL_FOLDER: join(home, 'yarn'),
    COREPACK_ENABLE_NETWORK: '0', COREPACK_ENABLE_STRICT: '0', COREPACK_HOME: cache,
    ...Object.fromEntries(['HTTP_PROXY', 'HTTPS_PROXY'].flatMap(name => [[name, registry], [name.toLowerCase(), registry]])), NO_PROXY: '127.0.0.1', no_proxy: '127.0.0.1',
  };
}

/**
 * Runs a command. Those of npm are scripts, which Windows starts only with a shell. It gets one line, so a path with a
 * space needs quotes.
 */
export async function run(command, args, { cwd, env, input = '', stop, limit = 60_000 } = {}) {
  const shell = isWindows && !command.endsWith('.exe');
  const [program, ...words] = [command, ...args].map(word => shell && !/^[\w.:/\\@=-]+$/.test(word) ? `"${word}"` : word);
  const child = spawn(program, words, { cwd, env, shell });
  // What the command started can live on and hold the output open, so both ends are closed here.
  const late = setTimeout(() => {
    child.kill('SIGKILL');
    child.stdout.destroy();
    child.stderr.destroy(new Error(`${command} did not end in ${limit} ms`));
  }, limit);
  const said = { out: '', err: '' };
  child.stdout.on('data', data => { said.out += data; });
  // Only once: dash runs the trap again for a signal that comes before its `exit`, and each run prints a line.
  if (stop) child.stdout.once('data', () => child.kill(stop));
  child.stderr.on('data', data => { said.err += data; });
  child.stdin.on('error', () => {});
  child.stdin.end(input);
  return new Promise((done, failed) => {
    child.on('error', failed);
    child.stderr.on('error', failed);
    child.on('close', (code, signal) => {
      clearTimeout(late);
      done({ code, signal, ...said });
    });
  });
}
