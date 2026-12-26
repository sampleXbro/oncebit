// The merge driver called on three files, as Git calls it: base, ours (also the result), theirs.
import { drive, holds, exits, three, union, version } from '../merges.mjs';
import { lessons } from '../steps.mjs';

const rule = (text, more) => ['x f-a', { rule: text, ...more }];
const by = (id) => ['x f-a', { status: 'superseded', supersededBy: id }];
const sides = three({ both: ['x f-a', 'x f-a', 'x f-a'], left: [null, 'x f-a k-left', null], right: [null, null, 'x f-a k-right'] });
const [base, ours, theirs] = sides;
const text = (graph) => `${JSON.stringify(graph, null, 2)}\n`;
const show = (command) => `${command} && cat ours.json`;
const DRIVER = '$PROGRAM lessons merge-driver base.json ours.json theirs.json';
const numbers = Object.fromEntries(['b', '10', '9', '4294967295', '4294967294', '01', '-1', 'a'].map((id) => [id, 'x f-a']));

/** Errors that only the combination has; `old-a` and `old-b` are a problem that one side had before. */
const clash = three({
  'say-a': [null, rule('Say it once.'), null], 'say-b': [null, null, rule('say  it ONCE.')],
  kept: ['x f-a', 'x f-a', ['x f-a', { status: 'deprecated' }]], folded: ['x f-a', by('kept'), 'x f-a'],
  'round-a': ['x f-a', by('round-b'), 'x f-a'], 'round-b': ['x f-a', 'x f-a', by('round-a')],
  'old-a': [rule('Old twins.'), rule('Old twins.'), null], 'old-b': [rule('Old twins.'), rule('Old twins.'), null],
}, { triggers: { 'k-one': [null, 'pattern', null], 'k-two': [null, null, 'pattern'] } });
const grown = three({ a: [null, rule('Twins.'), null], b: [null, rule('Twins.'), null], c: [null, null, rule('Twins.')] });

const CUT = text(ours).slice(0, 300);
const ODD = { version: 2, lessons: { odd: { rule: '', topics: [], triggers: ['T'], evidence: [], status: 'gone', createdAt: 'today', extra: 1 } }, topics: {}, triggers: {}, more: true };

export default [
  {
    name: 'versions, text forms and empty files',
    steps: [
      ...union([base, { ...ours, version: 1 }, { ...theirs, version: 1 }], { version: 1, lessons: 'both left right' }),
      ...union([base, { ...ours, version: 1 }, theirs], { version: 2 }),
      drive([base, `\ufeff${text(ours).replaceAll('\n', '\r\n')}`, JSON.stringify(theirs)], holds({ lessons: 'both left right' }), show(DRIVER)),
      drive([base, version(numbers), theirs], holds({ lessons: '9 10 4294967294 -1 01 4294967295 a b both right' }), show(DRIVER)),
      drive(['', ours, theirs], exits(0)), drive([' \r\n', ours, theirs], exits(0)), drive([null, ours, theirs], exits(0)),
      // Both sides corrected half of a Unicode pair that the ancestor has.
      drive([text(base).replace(/"rule": "/, '$&\\ud83d '), ours, theirs], holds({ lessons: 'both left right' }), show(DRIVER)),
      drive([base, base, base], holds({ lessons: 'both' }), show(DRIVER)), drive([base, version({}), version({})], holds({ lessons: '', triggers: '' }), show(DRIVER)),
      drive(sides, exits(0, '"merged":true'), `${DRIVER} --json`),
    ],
  },
  {
    name: 'paths and arguments',
    files: { 'a folder/base.json': base, 'a folder/ours.json': ours, 'a folder/theirs.json': theirs, 'real.json': ours },
    steps: [
      ...[[], ['base.json'], ['base.json', 'ours.json'], ['base.json', 'ours.json', '--json']]
        .map((args) => ({ ...lessons('merge-driver', ...args), expect: exits(1, 'expected base, ours and theirs paths') })),
      { sh: '$PROGRAM lessons merge-driver base.json "../a folder/ours.json" "$PWD/theirs.json" 7 .agentsmesh/lessons/lessons.json --unknown', cwd: 'a folder', expect: exits(0) },
      { ...drive([base, { link: 'real.json' }, theirs], holds({ lessons: 'both left right' }), show(DRIVER)), mode: { 'real.json': 0o600 } },
      { files: { 'locked.json': ours }, mode: { 'locked.json': 0o444 }, run: ['lessons', 'merge-driver', 'base.json', 'locked.json', 'theirs.json'], expect: exits(1, 'EACCES') },
      ...['.', 'none/ours.json'].map((path) => ({ ...lessons('merge-driver', 'base.json', path, 'theirs.json'), expect: exits(1) })),
    ],
  },
  {
    name: 'errors that only the combination has',
    steps: [
      drive(clash, exits(1, 'introduces', 'DUPLICATE_RULE', 'INACTIVE_SUPERSEDER', 'SUPERSEDE_CYCLE', 'DUPLICATE_TRIGGER', 'Nothing was discarded')),
      { sh: `cat ours.json; ${DRIVER} --json`, expect: exits(0, 'say-a', 'say-b', '"merged":true') },
      drive(clash, exits(1, '"merged":true', 'DUPLICATE_RULE'), `${DRIVER} --json`),
      drive([base, clash[1], base], exits(0)), drive(grown, exits(1, 'duplicates rule text of: b, c')),
    ],
  },
  {
    name: 'a side that cannot be read is merged line by line',
    steps: [
      drive([base, CUT, theirs], exits(1, 'on this branch is not a valid', 'as a line merge', 'Resolve the conflict markers by hand')),
      drive([base, ours, CUT], exits(1, 'on the incoming branch is not a valid')),
      drive([base, CUT, ODD], exits(1, 'on this branch'), `${DRIVER} --json`), drive([base, ours, ODD], exits(1, 'lessons.odd.')),
      drive([base, ours, { ...theirs, version: 3 }], exits(1, 'schema version 3, newer')),
      drive([base, { ...ours, version: 2.5 }, theirs], exits(1, 'schema version 2.5')), drive([base, ours, { ...theirs, version: '3' }], exits(1)),
      drive([base, `<<<<<<< one\n${text(ours)}=======\n${text(theirs)}>>>>>>> two\n`, theirs], exits(1, "Unexpected token '<'")),
      drive([base, '', theirs], exits(1, 'Unexpected end of JSON input')), drive([base, null, theirs], exits(1, 'Unexpected end of JSON input')),
      drive([base, ours, null], exits(1)), drive([null, CUT, CUT], exits(1)),
      ...['null', '[]', '"text"', '{"version":2}'].map((odd) => drive([base, ours, odd], exits(1))),
      drive([text(base), text(base).replaceAll('\n', '\r\n'), CUT], exits(1)), drive([CUT, CUT, `${CUT}more\n`], exits(1)),
      { ...drive([base, CUT, theirs], exits(1, 'as a line merge')), env: { PATH: '{side}/bin:/bin' } },
    ],
  },
  {
    name: 'a base that cannot be read counts as empty',
    steps: [
      ...union([CUT, ours, theirs], { lessons: 'both left right' }), drive([ODD, ours, theirs], exits(0, 'The common ancestor', 'treated as empty', 'lessons.odd.')),
      drive([{ ...base, version: 3 }, ours, theirs], exits(0, 'schema version 3')), drive([CUT, ...clash.slice(1)], exits(1, 'The common ancestor', 'introduces')),
      drive([CUT, ours, theirs], exits(0, '"merged":true'), `${DRIVER} --json`),
    ],
  },
];
