// A release as GitHub serves it, on this computer: a folder and a web server for it.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { basename, dirname, join } from 'node:path';

export const UNIX_TARGETS = [
  'aarch64-apple-darwin', 'x86_64-apple-darwin', 'aarch64-unknown-linux-musl', 'x86_64-unknown-linux-musl',
];

export const sum = file => createHash('sha256').update(readFileSync(file)).digest('hex');

export function tempDir(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit install ')));
  t.after(() => rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  return dir;
}

/** Archives with a small script as the program: it prints its version, and its system for `--target`. */
export function packFakes(dir, version, program = target => `#!/bin/sh\n[ "$1" = --target ] && echo ${target} || echo ${version}\n`) {
  return UNIX_TARGETS.map(target => {
    const name = `oncebit-${version}-${target}`;
    mkdirSync(join(dir, name), { recursive: true });
    writeFileSync(join(dir, name, 'oncebit'), program(target), { mode: 0o755 });
    const file = join(dir, `${name}.tar.gz`);
    const done = spawnSync('tar', ['-czf', file, '-C', dir, name], { encoding: 'utf8' });
    if (done.status !== 0) throw new Error(done.stderr);
    return file;
  });
}

/** Puts files below `download/vVERSION`, and below `latest/download` for the newest version. */
export function publish(root, version, files, { latest = true, sums } = {}) {
  const lines = sums ?? files.map(file => `${sum(file)}  ${basename(file)}\n`).join('');
  for (const place of [`download/v${version}`, ...(latest ? ['latest/download'] : [])]) {
    mkdirSync(join(root, place), { recursive: true });
    for (const file of files) cpSync(file, join(root, place, basename(file)));
    writeFileSync(join(root, place, 'SHA256SUMS'), lines);
  }
}

export async function serve(t, root) {
  const asked = [];
  const server = createServer((request, response) => {
    asked.push(request.url);
    try {
      response.end(readFileSync(join(root, decodeURIComponent(request.url))));
    } catch {
      response.writeHead(404).end('Not Found');
    }
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  t.after(() => server.closeAllConnections?.() ?? server.close());
  t.after(() => server.close());
  return { url: `http://127.0.0.1:${server.address().port}`, asked };
}

export const root = dirname(dirname(import.meta.dirname));
