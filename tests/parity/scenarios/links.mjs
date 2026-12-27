// A cloned project is not trusted: links that lead out of it, and a graph made to print too much.
import { CONFIG, GRAPH, PROJECT, both, edit, failed, gives, graph, has, init, lessons } from '../steps.mjs';

const LESSONS = '.agentsmesh/lessons';
const OWN = '.oncebit';
const FILES = ['.agentsmesh/rules/_root.md', '.agentsmesh/skills/lessons/SKILL.md', '.agentsmesh/hooks.yaml', '.gitignore', '.gitattributes'];
const LOGS = ['recall-log.jsonl', 'capture-log.jsonl', 'outcome-log.jsonl'];
const rule = { a: ['Rule A.', 'one', { files: ['src/**'] }] };

/** A step that must stop with exit code 1 and print these texts, but nothing from the file outside. */
const refused = (step, ...texts) => ({
  ...step,
  expect: (stdout, status, stderr) => {
    has(...texts)(stdout, status, stderr);
    if (status !== 1 || `${stdout}${stderr}`.includes('secret')) throw new Error(`exit ${status}\n${stdout}${stderr}`);
  },
});
/** Set up again in a project where one path is a link. */
const setup = (path, link) =>
  refused({ ...init(), files: { '.agentsmesh': null, '.gitignore': null, '.gitattributes': null, [`./${path}`]: { link } } }, 'A link leads');
const outside = { sh: 'cat ../outside/*; ls ../outside', expect: (stdout) => { if (stdout !== 'mine: []\nfile\n') throw new Error(stdout); } };
/** Run a command on an old store after a change of the files. */
const old = (args, text, files) => refused({ ...lessons(...args), files }, text);

const twins = (count, row) => graph(Object.fromEntries(Array.from({ length: count }, (_, i) => [`twin-${String(i).padStart(2, '0')}`, row(i)])));

export default [
  {
    name: 'a log that is a link gets no records',
    files: { [GRAPH]: graph(rule), [CONFIG]: { telemetry: true }, '../outside/file': 'mine: []\n', ...Object.fromEntries(LOGS.map((log) => [`${LESSONS}/${log}`, { link: '../../../outside/file' }])) },
    steps: [
      gives(edit('src/a.ts', { session_id: 's1' }), ['a']), failed({ command: 'npm test' }, 'boom'),
      lessons('query', '--file', 'src/a.ts'), lessons('add', 'Rule B.', '--topic', 'one', '--file', 'src/b.ts'), outside, ...both('stats'),
      { files: { [`${LESSONS}/${LOGS[0]}`]: null, [`./${LESSONS}/${LOGS[0]}`]: { link: 'nowhere' } } },
      lessons('query', '--file', 'src/a.ts'), { sh: `ls ${LESSONS}` },
    ],
  },
  {
    name: 'setup writes nothing through a link out of the checkout',
    files: { ...PROJECT, '../outside/file': 'mine: []\n' },
    steps: [
      ...FILES.flatMap((file) => {
        const up = '../'.repeat(file.split('/').length);
        return [setup(file, `${up}outside/file`), outside, setup(file, `${up}outside/new`), outside];
      }),
      setup('.agentsmesh/rules', '../../outside'), outside,
    ],
  },
  {
    name: 'an old index behind a link is not read',
    files: { '../outside/index.yaml': 'password: [secret\n' },
    steps: [
      ...[['import-md'], ['import-md', '--merge'], ['topics']].flatMap((args) => [
        old(args, 'is a link to a file outside', { [LESSONS]: null, [`./${LESSONS}/index.yaml`]: { link: '../../../outside/index.yaml' } }),
        old(args, 'outside the project', { [LESSONS]: null, [`./${LESSONS}`]: { link: '../../outside' } }),
        old(args, 'outside .agentsmesh/lessons/', { [`${OWN}/config.json`]: {} }),
        { files: { [OWN]: null }, sh: 'ls ../outside', expect: has('index.yaml') },
      ]),
    ],
  },
  {
    name: 'twenty twins are named, and the number of the rest',
    steps: [21, 22, 30].flatMap((count) => [
      { files: { [GRAPH]: twins(count, () => ['The same rule.', 'one', { files: ['src/**'] }]) } }, ...both('validate'),
    ]),
  },
];
