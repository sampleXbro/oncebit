// A cloned project is not trusted: links that lead out of it, and a graph made to print too much.
import { CONFIG, GRAPH, both, edit, failed, gives, graph, lessons } from '../steps.mjs';

const LESSONS = '.oncebit';
const LOGS = ['recall-log.jsonl', 'capture-log.jsonl', 'outcome-log.jsonl'];
const rule = { a: ['Rule A.', 'one', { files: ['src/**'] }] };

const outside = { sh: 'cat ../outside/*; ls ../outside', expect: (stdout) => { if (stdout !== 'mine: []\nfile\n') throw new Error(stdout); } };

const twins = (count, row) => graph(Object.fromEntries(Array.from({ length: count }, (_, i) => [`twin-${String(i).padStart(2, '0')}`, row(i)])));

export default [
  {
    name: 'a log that is a link gets no records',
    files: { [GRAPH]: graph(rule), [CONFIG]: { telemetry: true }, '../outside/file': 'mine: []\n', ...Object.fromEntries(LOGS.map((log) => [`${LESSONS}/${log}`, { link: '../../outside/file' }])) },
    steps: [
      gives(edit('src/a.ts', { session_id: 's1' }), ['a']), failed({ command: 'npm test' }, 'boom'),
      lessons('query', '--file', 'src/a.ts'), lessons('add', 'Rule B.', '--topic', 'one', '--file', 'src/b.ts'), outside, ...both('stats'),
      { files: { [`${LESSONS}/${LOGS[0]}`]: null, [`./${LESSONS}/${LOGS[0]}`]: { link: 'nowhere' } } },
      lessons('query', '--file', 'src/a.ts'), { sh: `ls ${LESSONS}` },
    ],
  },
  {
    name: 'twenty twins are named, and the number of the rest',
    steps: [21, 22, 30].flatMap((count) => [
      { files: { [GRAPH]: twins(count, () => ['The same rule.', 'one', { files: ['src/**'] }]) } }, ...both('validate'),
    ]),
  },
];
