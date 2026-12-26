// The first use of an old store imports it; the hook, `resolve` and the merge driver leave it alone.
import { FIXTURE, INDEX, store, topicFile } from '../legacy.mjs';
import { each, holds, exits, version } from '../merges.mjs';
import { GRAPH, both, edit, lessons } from '../steps.mjs';

const HOME = '.agentsmesh/lessons';
const run = (args, expect, extra) => ({ ...lessons(...args), expect, ...extra });
const shown = (wanted) => ({ sh: `cat ${GRAPH}`, expect: holds(wanted) });
const aside = (files) => Object.fromEntries(Object.entries(files).map(([name, content]) => [name.replace('.agentsmesh', 'old'), content]));
const fresh = { before: 'rm -rf .agentsmesh; cp -R old .agentsmesh', after: 'ls .agentsmesh/lessons' };
const READS = [
  'query --file src/alpha/x.ts', 'query --file src/alpha/x.ts --json', 'topics', 'journal', 'show beta-rules', 'stats', 'validate', 'prune', 'strip-markers --dry-run',
];
const WRITES = [
  'add New. --topic beta-rules --trigger-kw new', 'deprecate beta-rules-rule-1', 'merge beta-rules-rule-2 beta-rules-rule-1',
  'untrigger beta-rules-rule-1 t-kw-bffa803c', 'strip-markers', 'prune --apply', 'show nope',
];
const NEVER = ['resolve', 'merge-driver a b c', 'hook </dev/null'];
const broken = store({ t: ['- Rule.'] }, { [topicFile('t')]: null, '.agentsmesh/lessons/journal.md': 'x\n' });
const legacy = store({ t: ['- Rule one.', { files: ['src/**'] }] });

export default [
  {
    name: 'reading imports it',
    files: aside(FIXTURE),
    steps: [each(READS, { ...fresh, codes: '000000000', texts: ['lessons.json was auto-migrated from index.yaml', '"autoMigrated":true', 'journal.md'] })],
  },
  { name: 'changing imports it first', files: aside(FIXTURE), steps: [each([...WRITES, ...NEVER], { ...fresh, codes: '0000001110' })] },
  {
    name: 'an old store that cannot be imported',
    files: broken,
    steps: [
      each(['query --file src/x', 'query --always --json', 'topics', 'add New. --topic t --trigger-kw new', 'validate', 'stats --json', 'prune', 'strip-markers', 'show t'], {
        codes: '001111111', texts: ['recall returned no lessons: the legacy lessons store', 'Legacy topic file is missing'],
      }),
      edit('src/x'), { files: { [INDEX]: '- not\n- an index\n' } },
      ...both('query', '--file', 'src/x').map((step) => ({ ...step, expect: exits(0, 'could not be migrated') })), run(['topics'], exits(1)),
      { files: { [INDEX]: null } }, run(['query', '--file', 'src/x'], exits(0)),
    ],
  },
  {
    name: 'from a subfolder, at home, by several at once and next to a graph',
    files: { ...legacy, 'src/deep/x.ts': '' },
    steps: [
      run(['query', '--file', 'x.ts'], exits(0, 'no matches'), { cwd: 'src/deep' }), { files: { 'agentsmesh.yaml': 'version: 1\n' } },
      run(['query', '--file', 'x.ts'], exits(0, 'Rule one', 'auto-migrated'), { cwd: 'src/deep' }), shown({ lessons: 't-rule-1', 't-rule-1.createdAt': '<today>' }),
      { files: { ...legacy, [GRAPH]: null, 'agentsmesh.yaml': null }, sh: 'git init -q' }, run(['topics'], exits(0, 't'), { cwd: 'src' }),
      { files: { ...legacy, [GRAPH]: null, '.git': null } }, run(['topics'], exits(0), { env: { HOME: '{root}' } }),
      {
        files: { ...legacy, [GRAPH]: null },
        together: [['lessons', 'topics'], ['lessons', 'query', '--file', 'src/a'], ['lessons', 'journal'], ['lessons', 'show', 't'], ['lessons', 'strip-markers']],
        // Which one does the import and says so is up to the machine, and with it the order of the outputs.
        view: (text) => text.replace(/.*was auto-migrated from[^\n]*\n(?: .*\n)*/, '').split('\n').filter(Boolean).sort().join('\n'),
      },
      { files: { ...legacy, [GRAPH]: version({ mine: 'x f-a' }) } }, run(['query', '--file', 'src/a'], exits(0, 'no matches')), lessons('validate'),
      run(['import-md', '--merge'], exits(0, 'lessons=1 triggers=1')), { files: legacy }, run(['import-md', '--merge'], exits(0, 'lessons=0 triggers=0')),
    ],
  },
];
