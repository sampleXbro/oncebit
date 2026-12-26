// `lessons resolve` when only the conflict markers in the file are left.
import { holds, repository, exits, three } from '../merges.mjs';
import { GRAPH, both, lessons } from '../steps.mjs';

const sh = (command, expect = exits(0)) => ({ sh: command, expect });
const resolve = (...texts) => ({ ...lessons('resolve'), expect: exits(0, ...texts) });
const shown = (lessonIds, more = {}) => sh(`cat ${GRAPH}`, holds({ lessons: lessonIds, ...more }));
const staged = (style) => sh(`git checkout -q --conflict=${style} -- ${GRAPH} && git add ${GRAPH} && git status --short && grep -c '^<<<<<<<\\|^|||||||\\|^>>>>>>>' ${GRAPH}`);
const text = (graph) => `${JSON.stringify(graph, null, 2)}\n`;
/** Resolve this content of the file. */
const of = (content, expect, ...args) => ({ ...lessons('resolve', ...args), files: { [GRAPH]: content }, expect });

const sides = three({
  both: ['x f-a', 'x f-a', 'x f-a'], left: [null, 'x f-a k-left', null], right: [null, null, 'x f-a k-right'],
}, { topics: { dropped: ['Unused.', null, 'Unused.'] } });
const [base, ours, theirs] = sides.map(text);
const twins = three({ 'say-a': [null, ['x f-a', { rule: 'Say it.' }], null], 'say-b': [null, null, ['x f-b', { rule: 'say it.' }]] }).map(text);

/** One conflict block around whole versions; labels as Git writes them. */
const block = (a, b, ancestor, [open, middle, close] = ['HEAD', 'base', 'other']) =>
  `<<<<<<< ${open}\n${a}${ancestor === undefined ? '' : `||||||| ${middle}\n${ancestor}`}=======\n${b}>>>>>>> ${close}\n`;
/** Two blocks: only the date of the first lesson and the version differ, and only the first block has a base. */
const twoBlocks = text(sides[0])
  .replace('    "both": {\n', () => `    "both": {\n${block('      "rationale": "Ours.",\n', '      "rationale": "Theirs.",\n', '')}`)
  .replace('  "version": 2,\n', () => block('  "version": 1,\n', '  "version": 2,\n'));

export default [
  {
    name: 'staged and committed markers in each of the styles of Git',
    steps: [
      repository(sides), sh('git merge other', exits(1, 'CONFLICT')),
      ...['merge', 'diff3', 'zdiff3'].flatMap((style) => [
        staged(style), resolve('from the conflict markers in the file: 3 lessons (1 only on this branch, 1 only on the incoming branch)', 'then finish the merge'),
      ]),
      shown('both left right'),
      staged('merge'), { ...lessons('resolve', '--json'), expect: exits(0, '"source":"markers"', '"baseKnown":false') }, shown('both left right'), staged('diff3'),
      sh('git commit -qm markers'),
      { ...lessons('resolve', '--json'), expect: exits(0, '"baseKnown":true', '"nextStep":"none"') }, shown('both left right', { topics: 'x' }),
      sh('git checkout -q main -- .'), resolve('and commit the fix.'), ...both('resolve').map((step) => ({ ...step, expect: exits(1, 'Nothing to resolve') })),
    ],
  },
  {
    name: 'markers outside a repository, in odd forms',
    steps: [
      of(block(ours, theirs), exits(0, 'git config merge.conflictStyle diff3')), shown('both left right', { topics: 'dropped x' }),
      of(block(ours, theirs, base), exits(0, '3 lessons')), shown('both left right', { topics: 'x' }),
      of(block(ours, theirs, base).replaceAll('\n', '\r\n'), exits(0, '3 lessons')),
      of(block(ours, theirs, base, ['', '', '']).replace(/ $/gm, '').trimEnd(), exits(0, '3 lessons')),
      of(twoBlocks, exits(0, '"baseKnown":false'), '--json'), shown('both', { version: 2, 'both.rationale': 'Theirs.' }),
      of(block(ours, theirs, `${base.slice(0, 99)}\n`), exits(0, 'git config merge.conflictStyle diff3')),
      { ...of(block(ours, theirs, base), exits(0, '3 lessons')), cwd: '.agentsmesh/lessons', env: { PATH: '{side}/bin:/bin' } },
    ],
  },
  {
    name: 'markers that cannot be used',
    steps: [
      ...[`<<<<<<< a\n${ours}`, `${ours}>>>>>>> b\n`, `<<<<<<< a\n${ours}>>>>>>> b\n`, `<<<<<<< a\n${ours}=======\n${theirs}`, `\ufeff${block(ours, theirs)}`]
        .map((odd) => of(odd, exits(1, 'has conflict markers, but they are incomplete'))),
      of(block(block(ours, ours), theirs), exits(1, 'on this branch is not a valid', 'its conflict markers hold both sides')),
      of(block(ours, `${theirs.slice(0, 200)}\n`, base), exits(1, 'on the incoming branch'), '--json'),
      of(block(ours.replace('"version": 2', '"version": 7'), theirs), exits(1, 'schema version 7, newer')),
      of(block(twins[1], twins[2], twins[0]), exits(1, 'gives errors (DUPLICATE_RULE)')), ...both('validate'),
      ...[`<<<<<<<< a\n${ours}`, `<<<<<<<a\n${ours}`, ours.slice(0, 99), ours, '', null].map((odd) => of(odd, exits(1, 'Nothing to resolve'))),
    ],
  },
];
