// Run from the repository root, after sync. Measures process startup through JSON output.
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';

const [binary, file, symbol, expected] = process.argv.slice(2);
if (!expected) throw new Error('Expected: BINARY FILE SYMBOL EXPECTED_LESSON_ID');
const times = [];
for (let i = -5; i < 60; i++) {
  const start = performance.now();
  const r = spawnSync(binary, ['index', 'query', '--project', '--file', file, '--symbol', symbol],
    { encoding: 'utf8', timeout: 5000 });
  const elapsed = performance.now() - start;
  assert.equal(r.status, 0, r.stderr);
  assert.equal(JSON.parse(r.stdout)[0]?.id, expected);
  if (i >= 0) times.push(elapsed);
}
times.sort((a, b) => a - b);
console.log({ runs: times.length, medianMs: (times[29] + times[30]) / 2, p95Ms: times[56] });
