// One of the two equal places a scenario runs in: a project, a home, a temp folder and a PATH.
import { spawn } from 'node:child_process';
import {
  chmodSync, existsSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, statSync, symlinkSync, utimesSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { normalize } from './normalize.mjs';

const FIXED = '2026-01-02T03:04:05Z';
const LIMIT = 3 * 60_000;

/** The commands that start the two builds. */
export const builds = (old, now) => ({ old: [resolve(old)], new: [resolve(now)] });

export class Side {
  constructor(base, name, programs) {
    mkdirSync(join(base, name), { recursive: true });
    this.dir = realpathSync(join(base, name));
    this.names = [this.dir, join(base, name)];
    for (const folder of ['project', 'home', 'tmp', 'bin']) mkdirSync(join(this.dir, folder));
    for (const [build, command] of Object.entries(programs)) this.script(`bin/${build}/oncebit`, command);
  }

  script(path, command) {
    mkdirSync(dirname(join(this.dir, path)), { recursive: true });
    writeFileSync(join(this.dir, path), `#!/bin/sh\nexec ${command.map((c) => `"${c}"`).join(' ')} "$@"\n`);
    chmodSync(join(this.dir, path), 0o755);
  }

  get root() {
    return join(this.dir, 'project');
  }

  /** Text with `{root}` and `{side}` filled in. */
  fill(value) {
    if (typeof value === 'string') return value.replaceAll('{root}', this.root).replaceAll('{side}', this.dir);
    if (Buffer.isBuffer(value)) return value;
    if (Array.isArray(value)) return value.map((v) => this.fill(v));
    if (value && typeof value === 'object') {
      return Object.fromEntries(Object.entries(value).map(([k, v]) => [this.fill(k), this.fill(v)]));
    }
    return value;
  }

  /** `$PROGRAM` is the build whose turn it is, for shell steps and for what Git starts, and `$OTHER` the other one. */
  env(extra = {}) {
    return {
      PATH: `${join(this.dir, 'bin', this.program)}:/usr/bin:/bin:/usr/sbin:/sbin`,
      HOME: join(this.dir, 'home'),
      PROGRAM: 'oncebit',
      OTHER: join(this.dir, 'bin', this.program === 'old' ? 'new' : 'old', 'oncebit'),
      TMPDIR: join(this.dir, 'tmp'),
      LANG: 'en_US.UTF-8',
      GIT_CONFIG_NOSYSTEM: '1',
      GIT_CONFIG_GLOBAL: join(this.dir, 'home', '.gitconfig'),
      GIT_AUTHOR_NAME: 'T', GIT_AUTHOR_EMAIL: 't@example.invalid', GIT_AUTHOR_DATE: FIXED,
      GIT_COMMITTER_NAME: 'T', GIT_COMMITTER_EMAIL: 't@example.invalid', GIT_COMMITTER_DATE: FIXED,
      ...this.fill(extra),
    };
  }

  /** Start a command here; `cwd` is relative to the project, `group` gives it a process group of its own. */
  start(command, { cwd = '.', env, group = false } = {}) {
    return spawn(command[0], command.slice(1), { cwd: join(this.root, cwd), env: this.env(env), detached: group });
  }

  /** Run a command to its end. One that hangs is stopped after a while, with everything it started. */
  exec(command, { stdin = '', ...options } = {}) {
    return new Promise((done) => {
      const child = this.start(command, { ...options, group: true });
      const out = { stdout: '', stderr: '' };
      const limit = setTimeout(() => process.kill(-child.pid, 'SIGKILL'), LIMIT);
      const end = (status) => (clearTimeout(limit), done({ status, ...out }));
      for (const name of ['stdout', 'stderr']) child[name].setEncoding('utf8').on('data', (chunk) => (out[name] += chunk));
      child.on('error', (e) => end(`cannot start: ${e.message}`));
      child.on('close', (code, signal) => end(code ?? signal));
      child.stdin.on('error', () => {});
      child.stdin.end(this.fill(stdin));
    });
  }

  path(name) {
    return join(this.root, this.fill(name));
  }

  /** Write files; `null` removes one, `{ link }` makes a symlink, `{ dir: true }` a folder. */
  write(files) {
    for (const [name, content] of Object.entries(files)) {
      const path = this.path(name);
      if (content === null) {
        rmSync(path, { recursive: true, force: true });
        continue;
      }
      mkdirSync(dirname(path), { recursive: true });
      if (typeof content === 'string') writeFileSync(path, this.fill(content));
      else if (Buffer.isBuffer(content)) writeFileSync(path, content);
      else if (content.dir) mkdirSync(path, { recursive: true });
      else if (content.link) symlinkSync(this.fill(content.link), path);
      else writeFileSync(path, `${JSON.stringify(content, null, 2)}\n`);
    }
  }

  /** Change every file below a folder of this side with a function. */
  edit(folder, change) {
    for (const path of walk(join(this.dir, folder))) writeFileSync(path, change(readFileSync(path, 'utf8'), path));
  }

  age(name, minutes) {
    const at = new Date(Date.now() - minutes * 60_000);
    utimesSync(this.path(name), at, at);
  }

  mode(name, bits) {
    chmodSync(this.path(name), bits);
  }

  /** Every file of this side with its normalized content; files whose names became equal share one entry. */
  tree() {
    const files = {};
    for (const top of ['project', 'home', 'tmp']) {
      for (const path of walk(join(this.dir, top))) {
        const name = normalize(relative(this.dir, path), this);
        if (name.includes('/.git/')) continue;
        const stat = statSync(path, { throwIfNoEntry: false });
        const mode = stat ? (stat.mode & 0o777).toString(8) : 'broken link';
        const seen = stat?.isFile() ? `${mode}\n${normalize(readFileSync(path, 'utf8'), this)}` : mode;
        (files[name] ??= []).push(seen);
      }
    }
    return Object.fromEntries(Object.entries(files).map(([name, all]) => [name, all.sort().join('\n')]));
  }
}

function walk(path) {
  if (!existsSync(path)) return [];
  if (!statSync(path).isDirectory()) return [path];
  const names = readdirSync(path, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1));
  const found = names.flatMap((e) => (e.isDirectory() ? walk(join(path, e.name)) : [join(path, e.name)]));
  return found.length ? found : [path];
}
