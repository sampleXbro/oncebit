// lessons_add: new and known topics, aliases, lists, warnings, refusals, where the lesson goes, calls at once.
import { CONFIG, GRAPH, call, graph, has, lessons, mcp, told } from '../steps.mjs';

const REPO = { '.git': { dir: true }, 'src/a.ts': '', 'src/b.ts': '', 'docs/readme.md': '' };
const STORE = { [GRAPH]: graph({ base: ['Keep the build green.', 'build', { files: ['src/*.ts'], keywords: ['pipeline'] }] }) };
/** The same with a topic and a trigger nobody uses. */
const UNUSED = structuredClone(STORE[GRAPH]);
UNUSED.topics.gone = { summary: 'Nobody.' };
UNUSED.triggers['t-orphan'] = { kind: 'file_glob', pattern: 'src/x.ts' };
const add = (rule, more) => call('add', { rule, topic: 'build', ...more });

/** Every tool once. */
const EVERY = [
  call('add', { rule: 'R.', topic: 't', new_topic: true, topic_summary: 'S.', trigger_file: 'src/x.ts' }),
  call('query', { file: 'src/x.ts', always: true }),
  call('topics'), call('show', { topic: 't' }), call('deprecate', { id: 't-r' }), call('deprecate', { id: 'nope' }),
  call('query', { file: 'src/x.ts' }),
];
const NOWHERE = told(
  '"code":"NO_PROJECT"', 'lessons_deprecate: no place to save lessons here', '{"lessons":[],"totalMatches":0}', '{"topics":[]}', 'lessons_show: unknown topic',
);
const SAVED = told('"isNewLesson":true,"isNewTopic":true', '"rule":"R."', '{"id":"t-r","status":"deprecated","supersededBy":null}');

export default [
  {
    name: 'the first lesson, a known rule again, aliases and lists',
    files: REPO,
    steps: [
      mcp([
        call('topics'), call('add', { rule: 'Run the linter first.', topic: 'lint', trigger_files: 'src/a.ts' }),
        call('add', { rule: 'Run the linter first.', topic: 'lint', new_topic: true, trigger_files: 'src/a.ts' }),
        call('add', { rule: 'Run the linter first.', topic: 'Bad Topic!', new_topic: true, topic_summary: 'S.', trigger_files: 'src/a.ts' }),
        call('add', {
          rule: 'Run the linter first.', topic: 'lint', new_topic: true, topic_summary: 'About lint.', trigger_files: 'src/a.ts',
          evidence: ' commit:1 , x,,x', rationale: 'It is fast.',
        }),
        call('add', { rule: 'Run the linter first.', topic: 'lint', trigger_files: 'src/a.ts' }),
        call('add', {
          rule: 'run  the LINTER first', topic: 'lint', new_topic: true, topic_summary: 'Other words.', trigger_file: ['src/b.ts', ''],
          evidence: ['y,z', ''], rationale: 'Other.',
        }),
        call('add', {
          rule: 'Two triggers.', topic: 'lint', trigger_files: ['src/a.ts', 'src/b.ts', 'src/a.ts'], trigger_commands: ['\\blint\\b'],
          trigger_keywords: ['style guide'],
        }),
        call('add', { rule: 'By alias.', topic: 'lint', trigger_file: 'src/b.ts', trigger_cmd: 'npm (run )?lint', trigger_kw: ['eslint'] }),
        call('add', {
          rule: 'Real names win.', topic: 'lint', trigger_files: 'src/a.ts', trigger_file: 'src/b.ts', trigger_commands: [], trigger_cmd: 'x',
          trigger_keywords: 'real', trigger_kw: 'alias',
        }),
        call('add', { rule: 'Commas stay.', topic: 'lint', trigger_files: 'src/{a,b}.ts', trigger_keywords: 'one, two' }),
        call('add', { rule: 'Speak simply.', topic: 'lint', scope: 'always' }),
        call('add', { rule: 'Speak simply.', topic: 'lint', trigger_kw: 'speech' }),
        call('add', { rule: 'Ünïcode “rule” ✓\nwith lines', topic: 'lint', trigger_kw: 'ünïcode' }),
        call('add', { rule: 'x'.repeat(2000), topic: 'lint', trigger_kw: 'xx' }),
        call('query', { file: 'src/b.ts', keyword: 'speech', always: true }), call('show', { topic: 'lint' }),
      ], {
        expect: told(
          '{"topics":[]}', '"code":"UNKNOWN_TOPIC"', '"code":"INVALID_TOPIC_ID"',
          '"isNewLesson":true,"isNewTopic":true', '"isNewLesson":false',
        ),
      }),
      lessons('journal'), lessons('validate'),
    ],
  },
  {
    name: 'warnings and refusals',
    files: { ...REPO, ...STORE, link: { link: 'docs' } },
    steps: [
      mcp([
        add('Pending.', { trigger_file: 'src/new.ts' }), add('Broad.', { trigger_file: 'src/**' }),
        add('Only a keyword.', { trigger_kw: 'pipeline' }), add('Keep the build always green.', { trigger_kw: 'greener' }),
        add('Dead and live.', { trigger_cmd: '(unclosed', trigger_kw: 'fine' }),
        add('Many.', { trigger_kw: Array.from({ length: 9 }, (_, i) => `word${i}`) }), add('Generic.', { trigger_kw: ['ab', 'test', 'code'] }),
        add('Long keyword.', { trigger_kw: 'one two three four five six seven' }), add('Small words.', { trigger_kw: 'bake the bread' }),
        add('No trigger.'), add('Blank triggers.', { trigger_files: '', trigger_cmd: [], trigger_kw: ['', ''] }), add('   ', { trigger_kw: 'a' }),
        add('x'.repeat(2001), { trigger_kw: 'a' }),
        add('Stop words.', { trigger_kw: 'the of and' }), add('Dead.', { trigger_cmd: '(unclosed' }), add('Look behind.', { trigger_cmd: '(?<=a)b' }),
        add('Wide.', { trigger_cmd: '.*' }), add('Wide.', { trigger_cmd: ['git', '\\bok-command\\b'] }),
        add('Catch all.', { trigger_file: '**/*' }), add('Catch all.', { trigger_files: ['src/a.ts', '**'] }),
        add('Outside.', { trigger_file: '../x.ts' }), add('Outside.', { trigger_file: '/etc/hosts' }),
        add('Absolute.', { trigger_file: '{root}/src/a.ts' }),
        add('Root.', { trigger_file: '.' }), add('Folder.', { trigger_file: 'src' }), add('Unclosed.', { trigger_file: 'src/[a-' }),
        add('Unsafe.', { trigger_file: '{a,b}'.repeat(20) }), add('Negated.', { trigger_file: '!src/**' }),
        add('Through a link.', { trigger_file: 'link/readme.md' }),
        add('Always with a dead one.', { scope: 'always', trigger_cmd: '(unclosed' }),
        call('add', { rule: 'R.', topic: '-x', new_topic: true, topic_summary: 'S', trigger_kw: 'abc' }),
        call('add', { rule: 'R.', topic: 'fresh', new_topic: true, topic_summary: ' ', trigger_kw: 'abc' }),
      ], {
        expect: told(
          'PENDING_GLOB', 'NEAR_DUPLICATE_LESSON', '"code":"NO_TRIGGER"', '"code":"UNRECALLABLE_LESSON"', '"code":"EMPTY_RULE"',
          '"code":"OVERSIZED_RULE"', '"code":"BROAD_COMMAND_PATTERN"', '"code":"CATCH_ALL_GLOB"', '"code":"UNSAFE_GLOB_PATTERN"',
        ),
      }),
      lessons('show', 'build', '--json'),
    ],
  },
  {
    name: 'where a lesson goes: nearest lessons, nearest project, repository, home folder, nowhere',
    place: false,
    files: { 'packages/app/src/a.ts': '', 'packages/app/agentsmesh.yaml': 'version: 1\n', 'lib/b.ts': '' },
    steps: [
      { ...mcp(EVERY, { cwd: 'lib' }), expect: NOWHERE },
      { ...mcp(EVERY, { env: { HOME: '{root}' } }), files: { ...REPO, ...STORE, 'agentsmesh.yaml': 'version: 1\n' }, expect: NOWHERE },
      { ...mcp(EVERY, { cwd: 'packages/app/src', env: { HOME: '{root}' } }), expect: SAVED },
      { ...mcp(EVERY, { cwd: 'packages/app/src' }), files: { 'packages/app/.agentsmesh': null }, expect: SAVED },
      { ...mcp(EVERY, { cwd: 'lib' }), files: { [GRAPH]: null, 'agentsmesh.yaml': null, '.agentsmesh/lessons/notes.md': '' }, expect: SAVED },
      { sh: 'find . -name lessons.json | sort; cat .gitignore packages/app/.gitignore', expect: has('./.agentsmesh/lessons/lessons.json\n.agentsmesh/lessons/recall-log.jsonl\n') },
    ],
  },
  {
    name: 'many calls at once, another writer, pruning, the capture log',
    files: { ...REPO, [CONFIG]: { autoPrune: true, telemetry: true }, [GRAPH]: UNUSED },
    steps: [
      mcp([
        add('Prune now.', { trigger_file: 'src/a.ts' }),
        {
          atOnce: [
            add('Compile twice daily', { trigger_kw: 'one' }), add('Name branches well', { trigger_kw: 'two' }),
            add('Never skip reviews', { trigger_kw: 'three' }), add('Pin all versions', { trigger_kw: 'four' }),
            call('query', { keyword: 'one two three four' }), call('topics'), add('', { trigger_kw: 'five' }),
          ],
        },
        add('Refused.'), add('No topic.', { topic: 'nope', trigger_kw: 'six' }),
        // Who comes first is not known here, and the log would show it.
        { step: { files: { [CONFIG]: { autoPrune: true } } } },
        {
          atOnce: [
            add('Read logs first', { trigger_kw: 'seven' }), add('Write small commits', { trigger_kw: 'eight' }),
            add('Close old branches', { trigger_kw: 'nine' }),
            { step: lessons('add', 'Added next door', '--topic', 'build', '--keyword', 'neighbour') },
          ],
        },
        call('query', { keyword: 'seven eight nine neighbour', no_dedup: true }),
      ], { expect: told('"autoPruned":{', '"id":"build-pin-all-versions"', '"totalMatches":4') }),
      lessons('validate'), lessons('stats'),
    ],
  },
];
