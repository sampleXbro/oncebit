// What the merge driver makes of three versions of the graph. Each row shows one case: base, ours, theirs.
import { three, union } from '../merges.mjs';

const E = (...evidence) => ({ evidence });
const rule = (text, more) => ['x f-a', { rule: text, ...more }];
const by = (id, more) => ['x f-a', { status: 'superseded', supersededBy: id, ...more }];

const changed = three(
  {
    same: ['x f-a', 'x f-a', 'x f-a'],
    'one-edits': ['x f-a', ['x new f-a f-o', { rationale: 'Because.', scope: 'always', createdAt: '2025-12-01', ...E('e9') }], 'x f-a'],
    lists: [['x y f-a f-b f-c', E('e1')], ['x f-b f-c f-o f-o f-both', E('e1', 'o2')], ['y f-t f-a f-c f-both', E('t2', 'e1')]],
    'none-left': ['x f-a f-b', 'x f-a', 'x f-b'],
    'both-drop': [['x f-a f-b', E('e1', 'e2')], ['x f-a', E('e2')], ['x f-a', E('e2', 'e3')]],
    dates: [['x f-a', { createdAt: '2026-01-05' }], ['x f-a', { createdAt: '2026-01-03' }], ['x f-a', { createdAt: '2026-01-04T00:00:00Z' }]],
    date: [['x f-a', { createdAt: '2026-01-05' }], ['x f-a', { createdAt: '2026-01-05', rationale: 'Because.' }], ['x f-a', { createdAt: '2026-01-09' }]],
    'why-gone': [['x f-a', { rationale: 'Old.' }], 'x f-a', ['x f-a', { rationale: 'Old.', ...E('t1') }]],
    'why-new': [['x f-a', { rationale: 'Old.' }], ['x f-a', { rationale: 'New.' }], ['x f-a', { rationale: 'Old.', ...E('t1') }]],
    'why-both': ['x f-a', ['x f-a', { rationale: 'A reason.' }], ['x f-a', { rationale: 'B reason.' }]],
    'why-or-none': [['x f-a', { rationale: 'Old.' }], 'x f-a', ['x f-a', { rationale: 'New.' }]],
    'scope-on': ['x f-a', ['x f-a', { scope: 'always' }], ['x f-a', E('t1')]],
    'scope-off': [['x f-a', { scope: 'always' }], 'x f-a', ['x f-a', { scope: 'always', ...E('t1') }]],
    words: ['x f-a', ['x f-a', { rule: 'New words.' }], ['x f-a', E('t1')]],
    'back-ours': ['back k-back', null, 'back k-back'],
    'back-theirs': ['x f-a', 'x f-a', null],
    gone: ['x f-a', null, null],
    'new-ours': [null, 'only-ours k-ours', null],
    'new-both': [null, ['x f-a f-o', { createdAt: '2026-01-07' }], ['y f-a f-t', { createdAt: '2026-01-08' }]],
    'new-same': [null, 'x f-a', 'x f-a'],
    'new-user': [null, null, 'drop-or-use f-drop-or-use'],
  },
  {
    topics: {
      drop: ['Unused.', null, 'Unused.'], 'drop-both': ['Unused.', null, null], 'drop-or-edit': ['Before.', null, 'After.'], 'drop-or-use': ['Before.', null, 'Before.'],
      one: ['Before.', 'After.', 'Before.'], two: ['Before.', 'After, ours.', 'After, theirs.'], equal: ['Before.', 'After.', 'After.'],
      lonely: [null, 'No lesson yet.', null],
    },
    triggers: {
      'f-drop': ['drop', null, 'drop'], 'f-drop-or-edit': ['before', null, 'after'], 'f-drop-or-use': ['use', null, 'use'],
      'f-one': ['before-one', 'after-one', 'before-one'], 'f-two': ['before-two', 'ours-two', 'theirs-two'], 'f-lonely': [null, null, 'lonely'],
    },
  },
);

/** Two branches can give one id to two rules: both stay, the smaller record gets a new id. */
const sameId = three({
  fresh: [null, rule('Use tabs.'), rule('Use spaces.')],
  dated: [null, rule('Z comes last.', { createdAt: '2026-01-01' }), rule('A comes first.', { createdAt: '2026-01-02' })],
  split: [rule('Test.'), rule('Test all.'), rule('Test some.', { triggers: ['f-a', 'f-s'] })],
  'one-side': [rule('Check.'), rule('Check all.'), rule('Check.', E('t1'))],
  spaced: [rule('Run all tests.'), rule('Run  all\tTESTS. '), rule('Run some tests.')],
  spaces: [null, rule(' Use  TABS here.'), rule('use tabs\nhere.')],
  'odd-spaces': [null, rule('Use\u00a0odd\ufeffspaces.'), rule('Use odd spaces.')], 'no-space': [null, rule('Use\u0085this.'), rule('Use this.')],
  greek: [null, rule('ΟΔΟΣ İ'), rule('οδος i̇')],
  taken: [null, rule('Take one.'), rule('Take two.')], 'taken-2': [null, null, rule('Taken already.')], 'taken-3': [rule('Deleted by both.'), null, null],
  twin: [null, rule('Twin A.'), rule('Twin B.')], 'twin-2': [null, rule('Twin C.'), rule('Twin D.')],
  'old-ours': [rule('Old.'), by('fresh'), rule('Old.')], 'old-theirs': [rule('Older.'), rule('Older.'), by('fresh', { rule: 'Older.' })],
}, { triggers: { 'f-s': [null, null, 's'] } });

const retired = three({
  'keep-a': ['x f-a', 'x f-a', 'x f-a'], 'keep-b': ['x f-b', 'x f-b', 'x f-b'],
  'both-retire': ['x f-a', ['x f-a', { status: 'deprecated' }], by('keep-a')],
  'two-targets': ['x f-a', by('keep-a'), by('keep-b')],
  'new-target': [by('keep-a'), by('keep-b'), by('keep-a', E('t1'))],
  revived: [['x f-a', { status: 'deprecated' }], 'x f-a', ['x f-a', { status: 'deprecated', ...E('t1') }]],
  'revived-merge': [by('keep-a'), 'x f-a', by('keep-a', E('t1'))],
  'retired-edit': ['x f-a', ['x f-a', { status: 'deprecated' }], ['x f-a f-more', E('t1')]],
  folded: [['x f-a', E('e1')], by('keep-a', E('e1')), ['x more f-a k-folded', E('e1', 't2')]],
  'folded-new': [null, by('keep-b'), 'x f-a k-new'],
  history: ['x f-a', ['x f-a', { status: 'deprecated', supersededBy: 'keep-a' }], 'x f-a k-history'],
  'to-nobody': ['x f-a', by('nobody'), 'x f-a k-nobody'],
  first: ['x f-a', by('middle'), 'x f-a k-first'], middle: ['x f-a', by('last'), 'x f-a k-middle'], last: ['x f-a', 'x f-a', 'x f-a'],
});

/** Two different values without a base: the larger JSON text wins, compared in UTF-16 units. */
const pairs = {
  quote: ['Say "yes".', 'Say Xes.'], shorter: ['Do it', 'Do it now'], longer: ['Done', 'Do'], newline: ['a\nb', 'aZb'], wide: ['\uff5e tilde', '\u{1f600} face'],
  accent: ['\u00e9', 'z'], low: ['a', 'B'],
};
const why = (text) => ['x f-a', { rationale: text }];
const ties = three(Object.fromEntries(Object.entries(pairs).map(([id, [wins, loses]]) => [id, [null, why(wins), why(loses)]])));

export default [
  {
    name: 'lessons, topics and triggers that a side added, changed or deleted',
    steps: union(changed, {
      version: 2,
      lessons: 'back-ours back-theirs both-drop date dates lists new-both new-ours new-same new-user none-left one-edits same scope-off scope-on why-both why-gone why-new why-or-none words',
      topics: 'back drop-or-edit drop-or-use equal lonely new one only-ours two x y',
      triggers: 'f-a f-b f-both f-c f-drop-or-edit f-drop-or-use f-lonely f-o f-one f-t f-two k-back k-ours',
      'lists.triggers': 'f-c f-o f-both f-t', 'lists.topics': 'x y', 'lists.evidence': 'e1 o2 t2', 'none-left.triggers': '', 'both-drop.triggers': 'f-a',
      'both-drop.evidence': 'e2 e3', 'one-edits.scope': 'always', 'dates.createdAt': '2026-01-03', 'date.createdAt': '2026-01-09',
      'date.rationale': 'Because.', 'why-gone.rationale': 'Old.', 'why-new.rationale': 'New.', 'why-both.rationale': 'B reason.',
      'why-or-none.rationale': 'New.', 'scope-on.scope': 'always', 'scope-off.scope': undefined, 'words.rule': 'New words.', 'words.evidence': 't1',
      'new-both.triggers': 'f-a f-o f-t', 'new-both.topics': 'x y', 'new-both.createdAt': '2026-01-07', 'topics.two': { summary: 'After, theirs.' },
      'triggers.f-two': { kind: 'file_glob', pattern: 'theirs-two/**' },
    }),
  },
  {
    name: 'one id for two rules',
    steps: union(sameId, {
      lessons: 'dated dated-2 fresh fresh-2 greek no-space no-space-2 odd-spaces old-ours old-theirs one-side spaced spaces split split-2 taken taken-2 taken-4 twin twin-2 twin-2-2 twin-3',
      'fresh.rule': 'Use tabs.', 'fresh-2.rule': 'Use spaces.', 'dated.rule': 'A comes first.', 'split.rule': 'Test some.', 'one-side.rule': 'Check all.',
      'one-side.evidence': 't1', 'spaced.rule': 'Run some tests.', 'spaces.rule': 'use tabs\nhere.', 'taken-4.rule': 'Take one.', 'twin-3.rule': 'Twin A.',
      'twin-2-2.rule': 'Twin C.', 'old-ours.supersededBy': 'fresh', 'old-theirs.supersededBy': 'fresh-2',
    }),
  },
  {
    name: 'retired, merged and revived lessons',
    steps: union(retired, {
      'both-retire.supersededBy': 'keep-a', 'two-targets.supersededBy': 'keep-b', 'new-target.supersededBy': 'keep-b', 'new-target.evidence': 't1',
      'revived.status': 'active', 'revived-merge.status': 'active', 'revived-merge.supersededBy': undefined, 'retired-edit.status': 'deprecated',
      'retired-edit.triggers': 'f-a f-more', 'folded.status': 'superseded', 'keep-a.triggers': 'f-a k-folded', 'keep-a.topics': 'x more',
      'keep-a.evidence': 't2', 'keep-b.triggers': 'f-b f-a k-new', 'history.supersededBy': 'keep-a', 'middle.triggers': 'f-a k-middle k-first',
      'last.triggers': 'f-a k-middle',
    }),
  },
  {
    name: 'ties are settled by the JSON text',
    steps: union(ties, Object.fromEntries(Object.entries(pairs).map(([id, [wins]]) => [`${id}.rationale`, wins]))),
  },
];
