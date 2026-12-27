// Shared validation for serialized targets and CLI arguments.
import { realpathSync } from 'node:fs';
import { isAbsolute, relative as between, resolve } from 'node:path';

export function field(value, size) {
  if (typeof value !== 'string' || !value.trim() || /\p{Cc}/u.test(value) || Buffer.byteLength(value) > size)
    throw new Error('Invalid Oncebit field');
  return value;
}

export function relative(value) {
  const path = field(value, 4096).replaceAll('\\', '/').replace(/^(\.\/)+/, '');
  if (path.includes(':') || path.split('/').some(s => !s || s === '.' || s === '..'))
    throw new Error('Expected a repository-relative path');
  return path;
}

/** The folder of the rules, relative to the project. */
export function placeOf(folder = '.oncebit') {
  try {
    const place = relative(folder);
    if (!/^\.git(\/|$)/i.test(place)) return place;
  } catch { /* the same answer */ }
  throw new Error('Expected a folder inside the project for the rules, not ' + folder);
}

const real = path => {
  try { return realpathSync(path); } catch { return path; }
};

/** The path of a project file as links store it. `file` starts at `root` or is absolute. */
export function inside(root, file) {
  const path = resolve(root, field(file, 4096));
  // The other looks are for a root or a file reached through a link.
  for (const found of [between(root, path), between(real(root), real(path)), between(real(root), path)]) {
    if (found && !isAbsolute(found) && !/^\.\.([\\/]|$)/.test(found)) return relative(found);
  }
  throw new Error(`Expected a file of the project, but ${file} is outside the project`);
}
