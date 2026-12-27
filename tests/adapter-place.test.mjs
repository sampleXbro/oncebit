// The snapshot of the rules in `.oncebit/`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { recall, sync } from '../adapters/node/index.mjs';

const binary = process.env.ONCEBIT_BIN ?? 'target/release/oncebit';
const graph = rule => JSON.stringify({
  version: 2, topics: { t: { summary: 'T.' } }, triggers: { f: { kind: 'file_glob', pattern: 'src/a.ts' } },
  lessons: { a: { rule, topics: ['t'], triggers: ['f'], evidence: [], status: 'active', createdAt: '2026-01-01' } },
});

test('sync and recall read the rules of the project, also after a change', async t => {
  const root = mkdtempSync(join(tmpdir(), 'oncebit-place-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, '.oncebit'));
  writeFileSync(join(root, '.oncebit/lessons.json'), graph('The first rule.'));
  const files = [{ file: 'src/a.ts' }];
  const rules = async () => {
    assert.equal(sync(root).active, 1);
    const synced = readFileSync(join(root, '.oncebit/cache/project.idx'), 'utf8');
    const [hit] = await recall({ binary, root, files });
    assert.ok(synced.includes(hit.rule));
    return hit.rule;
  };
  assert.equal(await rules(), 'The first rule.');
  writeFileSync(join(root, '.oncebit/lessons.json'), graph('The second rule.'));
  assert.equal(await rules(), 'The second rule.');
});
