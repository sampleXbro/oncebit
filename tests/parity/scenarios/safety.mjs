// Files that must stay safe: links, read-only files and folders, modes, text forms, leftovers and a very large graph.
import { store } from '../legacy.mjs';
import { each, exits, holds, version } from '../merges.mjs';
import { CONFIG, GRAPH, edit, gives, lessons, silent } from '../steps.mjs';

const HOME = '.agentsmesh/lessons';
const graph = version({ both: 'x f-a f-b', left: 'x f-a k-left', old: ['x k-old', { status: 'deprecated' }] }, { topics: { unused: 'No lesson.' } });
const run = (args, expect, extra) => ({ ...lessons(...args), expect, ...extra });
const add = (rule, expect, extra) => run(['add', rule, '--topic', 'x', '--trigger-file', 'src/x.ts'], expect, extra);
const shown = (wanted, path = GRAPH) => ({ sh: `cat ${path}`, expect: holds(wanted) });
const READS = ['query --file a/x', 'topics', 'show both', 'journal', 'stats', 'validate', 'prune'];
const WRITES = ['add New. --topic x --trigger-kw new', 'deprecate both', 'merge left both', 'untrigger both f-b', 'strip-markers', 'prune --apply', 'import-md --force'];
const legacy = store({ t: ['- Rule.'] });
const text = (value) => `${JSON.stringify(value, null, 2)}\n`;
const block = `<<<<<<< a\n${text(graph)}=======\n${text(graph)}>>>>>>> b\n`;
const away = (files) => Object.fromEntries(Object.entries(files).map(([name, content]) => [name.replace(HOME, '../home/elsewhere'), content]));
const large = version(Object.fromEntries(Array.from({ length: 2500 }, (_, i) => [
  `part-${i}`,
  [`x${i % 40} f-p${i % 90} k-word${i % 300}`, {
    rule: `Check number ${i} of part ${i % 70} before the ${['build', 'release', 'merge'][i % 3]}.`, createdAt: `2026-0${1 + (i % 9)}-1${i % 10}`,
  }],
])));
/** Valid JSON as no writer of ours makes it: a byte-order mark, a field twice, escapes, other line ends. */
const odd = `\ufeff${text({ ...graph, version: 1 })
  .replace('"version": 1', '"version": 9, "version": 1.0')
  .replace('Rule of left.', 'Rule \\u006ff l\\u00e9ft\\/.')
  .replaceAll('\n', '\r\n')}`;
const leftovers = [
  'lessons.json.123.tmp', 'config.json.7.tmp', '.lessons.lock.a-b_c.stale/holder.json', 'folder.1.tmp/x', // ours
  'lessons.json.12a.tmp', 'notes.tmp', '1.tmp', 'x.stale', '.lessons.lock.a b.stale',
];

export default [
  {
    name: 'a lessons folder that is a link',
    files: { ...away({ ...legacy, [GRAPH]: graph, [CONFIG]: { telemetry: true } }), [HOME]: { link: '{side}/home/elsewhere' } },
    steps: [
      each(READS, { codes: '0000000', texts: ['Rule of both.'] }),
      each(WRITES, { codes: '1111111', texts: ['resolves to <side>/home/elsewhere, outside the project', 'replace the link with a real folder'] }),
      run(['deprecate', 'both', '--json'], exits(1, '"code":"LESSONS_DIR_OUTSIDE_PROJECT"')),
      gives(edit('a/x'), ['both', 'left']), { files: { '../home/elsewhere/lessons.json': block } }, run(['resolve'], exits(1, 'outside the project')),
      run(['resolve', '--json'], exits(1, 'outside the project')), { files: { '../home/elsewhere/lessons.json': null } },
      run(['topics'], exits(1, 'outside the project')), run(['query', '--file', 'a/x'], exits(0, 'could not be migrated')),
      { files: { '.agentsmesh': null } }, { files: { '.agentsmesh': { link: '{side}/home/none' } } },
      run(['add', 'New.', '--topic', 'x', '--trigger-kw', 'new'], exits(1, 'a path that does not exist')), run(['query', '--file', 'a/x'], exits(0, 'no matches')),
      { files: { '.agentsmesh': null, shared: null } }, { files: { 'shared/lessons.json': graph, [HOME]: { link: '../shared' } } }, add('Inside is fine.', exits(0)),
      shown({ lessons: 'both left old x-inside-is-fine' }, 'shared/lessons.json'),
      { files: { '.agentsmesh': null, 'real.json': graph } }, { files: { [GRAPH]: { link: '../../real.json' } } }, add('Only the link is replaced.', exits(0)),
      shown({ lessons: 'both left old' }, 'real.json'), { sh: `test -L ${GRAPH}; echo $?`, expect: exits(0, '1') },
    ],
  },
  {
    name: 'read-only files, a read-only folder and file modes',
    files: { [GRAPH]: graph, 'src/x.ts': '', 'other.ts': '' },
    steps: [
      { ...each(WRITES.slice(0, 6), { codes: '111111', texts: ['is read-only, so nothing was saved. Make it writable (chmod u+w'] }), mode: { [GRAPH]: 0o444 } },
      run(['add', 'New.', '--topic', 'x', '--trigger-kw', 'new', '--json'], exits(1, 'read-only')), each(READS, { codes: '0000000' }),
      { ...add('Private stays private.', exits(0)), mode: { [GRAPH]: 0o600 } }, { ...run(['deprecate', 'left'], exits(0)), mode: { [GRAPH]: 0o664 } },
      each(['query --file a/x', 'topics', 'deprecate both'], { codes: '011', texts: ['EACCES'], before: `chmod 200 ${GRAPH}`, after: `chmod 664 ${GRAPH}` }),
      { ...add('A folder nobody may write.', exits(1, 'EACCES')), mode: { [GRAPH]: 0o644, [HOME]: 0o555 } },
      run(['query', '--file', 'a/x', '--session', 's1'], exits(0, 'Rule of both')), { mode: { [HOME]: 0o755 } }, { files: { '.agentsmesh': null } },
      { sh: 'umask 077; $PROGRAM lessons add "New here." --topic y --new-topic --topic-summary Y --trigger-file src/x.ts', expect: exits(0) },
      { files: { '.agentsmesh': null, '.agentsmesh/x': '' } }, { ...add('No folder.', exits(1)), mode: { '.agentsmesh': 0o555 } }, { mode: { '.agentsmesh': 0o755 } },
    ],
  },
  {
    name: 'text forms and leftovers of a crashed writer',
    files: { [GRAPH]: odd, 'src/x.ts': '' },
    steps: [
      run(['strip-markers'], exits(0, '0 lessons')), shown({ version: 2, 'left.rule': 'Rule of l\u00e9ft/.' }),
      { files: Object.fromEntries(leftovers.flatMap((name) => [[`${HOME}/old/${name}`, 'x'], [`${HOME}/${name}`, 'x']])) },
      { sh: `cd ${HOME} && touch -t 202601010000 *.tmp *.stale .*.stale old/* && ls -A . | wc -l`, expect: exits(0, '11') }, run(['query', '--file', 'a/x'], exits(0)),
      { sh: `ls -A ${HOME} | wc -l`, expect: exits(0, '11') },
      // Only a write removes them, and only the old ones that a writer of ours can have left.
      { ...run(['deprecate', 'left'], exits(0)), age: { [`${HOME}/config.json.7.tmp`]: 0 } },
      { sh: `cd ${HOME} && ls -A . | wc -l && ls -A old | wc -l && ls -A`, expect: exits(0, '8\n', '9\n', '.lessons.lock.a b.stale', 'x.stale', 'notes.tmp') },
    ],
  },
  {
    name: 'a very large graph, and a reader that stops early',
    files: { [GRAPH]: large, 'src/x.ts': '' },
    steps: [
      ...['p7/a.ts', 'p1/x'].map((file) => run(['query', '--file', file, '--keyword', 'word7 release', '--ids'], exits(0, 'part-'))),
      run(['query', '--file', 'p7/a.ts', '--all', '--json'], exits(0, '"totalMatches":28')), run(['journal'], exits(0, 'part-2499')), run(['validate'], exits(0)),
      run(['prune'], exits(0)),
      run(['add', 'Fits into the large one.', '--topic', 'x1', '--trigger-file', 'src/x.ts'], exits(0)), run(['show', 'x7'], exits(0, 'part-7')),
      silent(edit('nothing/here')),
      // AgentsMesh ends with the stack trace of Node; what counts is that the lesson is saved.
      { sh: `{ sleep 0.3; $PROGRAM lessons add "Saved for nobody to read." --topic x1 --trigger-file src/x.ts 2>/dev/null; } | true; grep -c nobody ${GRAPH}`, expect: exits(0, '2') },
      { sh: '$PROGRAM lessons journal 2>/dev/null | head -2', expect: exits(0, 'part-0') },
    ],
  },
];
