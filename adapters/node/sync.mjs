import { sync } from './cache.mjs';

try {
  if (process.argv.length > 3) throw new Error('Usage: node sync.mjs [repository-root]');
  const stats = sync(process.argv[2] ?? process.cwd());
  for (const text of stats.warnings ?? []) console.error('oncebit: ' + text);
  console.log(JSON.stringify(stats));
} catch (error) {
  console.error('oncebit: ' + error.message);
  process.exitCode = 2;
}
