// Every command on a graph that is conflicted, damaged or newer, and in the middle of a merge.
import { each, holds, repository, exits, three, version } from '../merges.mjs';
import { GRAPH, both, lessons } from '../steps.mjs';

const COMMANDS = [
  'query --file a/x', 'query --keyword left --ids', 'add New. --topic x --trigger-kw new', 'add New.', 'topics', 'journal', 'show both', 'show nope', 'show', 'stats',
  'validate', 'prune', 'prune --apply', 'deprecate both', 'merge left both', 'untrigger both f-a', 'strip-markers', 'strip-markers --dry-run', 'import-md',
  'import-md --force', 'resolve',
];
const SOME = [
  'query --file a/x', 'add New. --topic x --trigger-kw new', 'journal', 'show nope', 'prune --apply', 'merge left both', 'strip-markers',
  'import-md --force', 'validate', 'resolve',
];
const on = (content, commands, codes, texts, more) => each(commands, { codes, texts, more, files: { [GRAPH]: content } });

const sides = three({ both: ['x f-a', 'x f-a', 'x f-a'], left: [null, 'x f-a k-left', null], right: [null, null, 'x f-a k-right'] });
const [, ours, theirs] = sides;
const text = (graph) => `${JSON.stringify(graph, null, 2)}\n`;
const MARKED = `<<<<<<< HEAD\n${text(ours)}=======\n${text(theirs)}>>>>>>> other\n`;
const ODD = { ...ours, lessons: { ...ours.lessons, a: { rule: '' }, 'B!': 1 }, more: 1 };
const more = (table) => Object.fromEntries(Object.entries(table).map(([id, fields]) => [id, { ...fields, more: 1 }]));
const UNKNOWN = { ...sides[0], topics: more(sides[0].topics), triggers: more(sides[0].triggers), lessons: more(sides[0].lessons), more: 1 };
/** Only recall never fails; wrong usage is reported before the graph is read. */
const codes = '001211112111111111110';
const some = (content, ...texts) => on(content, SOME, '0111111111', texts);
const program = (content, ...texts) => on(content, ['query --file a/x', 'validate', 'show both', 'prune'], '0111', texts, '--json');

/** A repository in a merge that its driver gave up: the file is still ours. */
const NO_DRIVER = { driver: 'git config merge.x.driver false', files: { '.gitattributes': `${GRAPH} merge=x\n` } };
const unmerged = (versions) => [{ files: { '.git': null, '.agentsmesh': null } }, repository(versions, NO_DRIVER), { sh: 'git merge other', expect: exits(1, 'CONFLICT') }];
const check = (content, code, ...texts) => ({ ...lessons('validate'), ...(content && { files: { [GRAPH]: content } }), expect: exits(code, ...texts) });
const UNMERGED = [1, 'git still has', 'BEFORE'];
const edits = three({ both: ['x f-a', ['x f-a', { evidence: ['o1'] }], ['x f-a k-more', { evidence: ['t1'] }]] });
const twins = three({ both: ['x f-a', 'x f-a', 'x f-a'], same: [null, ['x f-a', { rule: 'Use tabs.' }], ['x f-a', { rule: 'Use spaces.' }]] });
const tabsAs = (id) => version({ both: 'x f-a', same: ['x f-a', { rule: 'Use spaces.' }], [id]: ['x f-a', { rule: 'Use tabs.' }] });

export default [
  { name: 'conflict markers', steps: [on(MARKED, COMMANDS, codes, ['recall returned no lessons', 'has unresolved git merge conflict markers'])] },
  { name: 'conflict markers, for programs', steps: [on(MARKED, COMMANDS, codes, ['MERGE_CONFLICT', '"warning"'], '--json')] },
  { name: 'a newer version', steps: [some({ ...ours, version: 3 }, 'is version 3, newer than'), program({ version: 12 }, 'NEWER_GRAPH_VERSION')] },
  {
    name: 'fields that do not fit',
    steps: [
      some(ODD, 'does not match the lessons schema', 'and 5 more'), program([], 'SCHEMA_INVALID', 'top level'),
      on(UNKNOWN, ['validate', 'strip-markers'], '11', ['Unrecognized key: "more"', 'and 1 more']),
    ],
  },
  { name: 'a damaged file', steps: [some(text(ours).slice(0, -20), 'could not be parsed'), program('null', 'SCHEMA_INVALID')] },
  {
    name: 'a readable file while Git is in a merge',
    steps: [
      ...unmerged(sides),
      on(ours, ['query --file a/x --ids', 'topics', 'journal', 'show left', 'show right', 'stats', 'prune', 'validate'], '00001001', ['git still has']),
      lessons('add', 'Ours again.', '--topic', 'x', '--trigger-file', 'b/**'), lessons('deprecate', 'left'), lessons('validate'),
      { ...lessons('resolve'), expect: exits(0, '3 lessons (1 only') }, ...both('validate'),
      // What was written into the file during the merge is not in any stage, so it is gone.
      { sh: `cat ${GRAPH}`, expect: holds({ lessons: 'both left right', 'left.status': 'active' }) },
      { files: { [GRAPH]: theirs } }, lessons('validate'), { files: { [GRAPH]: version({ right: 'x f-a', both: 'x f-a', left: 'x f-c' }) } }, lessons('validate'),
      { files: { [GRAPH]: null } }, lessons('validate'), { sh: 'git merge --abort' }, lessons('validate'),
    ],
  },
  {
    name: 'when a file counts as merged',
    steps: [
      // No lesson is missing here, so only a graph equal to ours shows that nothing was merged.
      ...unmerged(edits), check(null, ...UNMERGED), check(JSON.stringify(edits[1]), ...UNMERGED), check(edits[2], 0),
      check(version({ both: ['x f-a', { rule: 'By hand.' }] }), 0), { ...lessons('resolve'), expect: exits(0, 'already resolved') },
      // One id for two rules: the merge has `same` and `same-2`, and both ids must be there, with whatever rule.
      ...unmerged(twins), check(null, ...UNMERGED), check(tabsAs('other'), ...UNMERGED), check(tabsAs('same-2'), 0), check(twins[1], ...UNMERGED),
      { ...lessons('resolve'), expect: exits(0, '3 lessons (1 only on this branch, 1 only') },
      // Only the text of the other side is new, not its graph.
      ...unmerged([sides[0], ours, JSON.stringify(sides[0])]), check(null, 0), ...unmerged([sides[0], ours, JSON.stringify(ours)]), check(null, 0),
    ],
  },
];
