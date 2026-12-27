import { sync } from './cache.mjs';

try {
  const [root = process.cwd(), folder, ...rest] = process.argv.slice(2);
  if (rest.length) throw new Error('Usage: node sync.mjs [repository-root [folder-of-the-rules]]');
  const stats = sync(root, undefined, { folder });
  for (const text of stats.warnings ?? []) console.error('oncebit: ' + text);
  console.log(JSON.stringify(stats));
} catch (error) {
  console.error('oncebit: ' + error.message);
  process.exitCode = 2;
}
