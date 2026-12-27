// Old stores with odd rules, odd or hostile paths and a damaged index: nothing may get lost or leave the folder.
import { INDEX, cluster, index, store, topicFile } from '../legacy.mjs';
import { holds, exits } from '../merges.mjs';
import { GRAPH, lessons } from '../steps.mjs';

const HOME = '.agentsmesh/lessons';
/** Import this store, which replaces the one before it. */
const of = (files, expect, ...args) => ({ files: { '.agentsmesh': null, ...files }, ...lessons('import-md', '--migrated-at', '2026-06-05', ...args), expect });
const ok = (files, count) => of(files, exits(0, `lessons=${count} `));
const refused = (files, ...texts) => of(files, exits(1, ...texts));
const shown = (wanted) => ({ sh: `cat ${GRAPH}`, expect: holds(wanted) });
const rule = (wanted) => Object.fromEntries(Object.entries(wanted).map(([n, [text, evidence = '']]) => [
  [`t-rule-${n}.rule`, text],
  [`t-rule-${n}.evidence`, [`legacy:${topicFile('t')}#rule-${n}`, ...evidence.split(' ').filter(Boolean).map((e) => `legacy:${e}`)].join(' ')],
]).flat());

const items = `Some words before the first rule.
1. Numbered.
1) Same number again. (Evidence L1)(Evidence: L2, L3 and L44)
  - Two blanks before. (Evidence none)
\t*\tTabs around.   \n   + Three blanks before (Evidence)
    - Four blanks: part of the rule before.
wrapped line

not part of it
* * *
7. Wrapped (Evidence L5)
   over lines. (Evidence L6)  \n   \n10. Emoji 🧪, “quotes” and \`code\`\u00a0here.
### A smaller heading
- Still a rule.
####### Seven signs are text
##No blank is text
-No blank after the sign
- [ ] A task
-   
12345678901. Long number.
`;
const texts = {
  1: ['Numbered.'], 2: ['Same number again.', 'L1 L2 L3 L44'], 3: ['Two blanks before.'], 4: ['Tabs around.'],
  5: ['Three blanks before (Evidence) - Four blanks: part of the rule before. wrapped line'], 6: ['* *'],
  7: ['Wrapped (Evidence L5) over lines.', 'L6'], 8: ['Emoji 🧪, “quotes” and `code`\u00a0here.'],
  9: ['Still a rule. ####### Seven signs are text ##No blank is text -No blank after the sign'], 10: ['[ ] A task'], 11: [' '], 12: ['Long number.'],
};
const sections = (text) => store({ t: [text] });
const outside = [
  '/etc/hosts.md', '../secret.md', '.agentsmesh/lessons/../../secret.md', '.agentsmesh/rules/secret.md', 'C:/x.md', "'\\\\server\\share\\x.md'",
  '.agentsmesh/lessons.md', '.agentsmesh/lessons/topics/link.md', '.agentsmesh/lessons/linked/secret.md',
];
const secret = {
  ...Object.fromEntries(['../home/elsewhere/secret.md', 'secret.md', '.agentsmesh/rules/secret.md'].map((name) => [name, '## Rules\n- Leaked.\n'])),
  [`${HOME}/topics/link.md`]: { link: '{side}/home/elsewhere/secret.md' }, [`${HOME}/linked`]: { link: '{side}/home/elsewhere' },
};
const only = (text) => ({ [INDEX]: text, [topicFile('t')]: '## Rules\n- A rule.\n' });

export default [
  {
    name: 'every form of a rule',
    steps: [
      ok(sections(items), 12), shown(rule(texts)), ok(sections(items.replaceAll('\n', '\r\n')), 12), shown(rule(texts)),
      ok(sections('# Title\n\nWords.\n\n## Lessons learned\n- One.\n\n# rules\n\n## RULES (all)\n- Two.\n\n## Notes\nNo list here.\n\n##\tRules\n- Three.'), 3),
      ok(sections('# Lessons: t\n\n## Rules\n'), 0), shown({ lessons: '', topics: 't', triggers: 't-kw-39277cd8' }),
      ok(sections('\ufeff# T\n## Rules\n- After a mark.'), 1), ok({ [INDEX]: 'version: 1\nclusters: []\n' }, 0),
    ],
  },
  {
    name: 'list items that would get lost stop the import',
    steps: [
      refused(sections('## Rules\n1. Kept.\n\n## Notes\n- A note.\n- Another note.'), 'line 5 is a list item outside', 'Nothing was changed'),
      refused(sections('- First line.\n## Rules\n- Rule.'), 'line 1 is'),
      refused(sections('# Rules\n1. Below a title.\n## Rules\n- Rule.'), 'line 2 is'), refused(sections('\ufeff## Rules\n- After a mark.'), 'line 2 is'),
      refused(sections('## Rulesets\n\n   7) Not a rules section.'), 'line 3 is'),
      { ...lessons('import-md', '--json'), expect: exits(1, 'list item outside') },
      { ...lessons('query', '--file', 'x'), expect: exits(0, 'could not be migrated', 'oncebit import') },
      { ...lessons('import-md', '--merge'), expect: exits(1, 'list item outside') },
      // A sign with only blanks after it is a rule of one blank; the usual capture path refuses it.
      ok(sections('- Rule.\n-   '), 2), of(sections('- Rule.\n-   '), exits(1), '--merge'),
    ],
  },
  {
    name: 'topic files that are missing or outside the folder',
    steps: [
      refused(only(index(cluster('t', { file: topicFile('gone'), keywords: ['t'] }))), 'Legacy topic file is missing: .agentsmesh/lessons/topics/gone.md'),
      ...outside.map((file) => refused({ ...only(index(cluster('t', { file, keywords: ['t'] }))), ...secret }, 'Legacy topic file path is outside')),
      { ...lessons('import-md', '--json'), expect: exits(1, '"error":"Legacy topic file path is outside') },
      ok(only(index(cluster('t', { file: './.agentsmesh/rules/../lessons//topics/./t.md', keywords: ['t'] }))), 1),
      ok(only(index(cluster('t', { file: "'.agentsmesh\\lessons\\topics\\t.md'", keywords: ['t'] }))), 1),
      refused({ ...only(index(cluster('t', { keywords: ['t'] }))), [topicFile('t')]: { dir: true } }),
      ok({ ...only(index(cluster('t', { file: `${HOME}/topics/link.md`, keywords: ['t'] }))), [`${HOME}/topics/link.md`]: { link: 't.md' } }, 1),
    ],
  },
  {
    name: 'an index that cannot be used',
    steps: [
      ...[
        '', 'just text', 'version: 2\nclusters: []\n', 'version: 1\n', 'version: "1"\nclusters: {}\n', 'version: 1\nclusters: [\n',
        'version: 1\nversion: 1\nclusters: []\n', 'a: *nowhere\n', '\tversion: 1\n',
      ].map((text) => refused(only(text))),
      refused(only(index(cluster('t')))), refused(only(index(cluster('Bad Topic', { file: 'notes.txt', summary: '""', keywords: ['t'] })))),
      refused(only(index(cluster('t', { keywords: ['t'] }).replace('"t"', '404')))),
      refused(only(index(cluster('t', { keywords: ['t'] }).replace(/ {6}command_patterns.*\n/, '')))), refused({ [INDEX]: { dir: true } }),
      ok(only(`${index(cluster('t', { keywords: ['t'] }))}    owner: me\nextra: 1\n`), 1),
    ],
  },
  {
    name: 'rules and patterns the graph refuses',
    steps: [
      refused(store({ a: ['- Same rule.'], b: ['- same  RULE.'] }), 'DUPLICATE_RULE', 'Nothing was written'),
      { ...lessons('import-md', '--merge'), expect: exits(0, 'lessons=1 ') }, refused(store({ a: ['- One.', { commands: ['(open'] }] }), 'INVALID_TRIGGER_PATTERN'),
      refused(store({ a: ['- One.', { commands: ['(?=x)y'] }], b: ['- Two.', { files: ['a[', 'src\\x'] }] }), 'UNSAFE_TRIGGER_PATTERN', 'BACKSLASH_GLOB_PATTERN'),
      { ...lessons('import-md', '--merge'), expect: exits(1) },
      ok(store({ a: [`- ${'Long. '.repeat(400)}`, { keywords: ['x', 'x', ''].slice(0, 2) }] }), 1), of(store({ a: [`- ${'Long. '.repeat(400)}`] }), exits(1), '--merge'),
      refused(store({ a: ['- One.', { keywords: [''] }] })),
      // The graph is made, but an old file cannot be deleted.
      { ...refused(store({ a: ['- One.'], b: ['- Two.'] }), 'ENOTEMPTY, Directory not empty: '), mode: { [`${HOME}/topics`]: 0o555 } },
      { mode: { [`${HOME}/topics`]: 0o755 } }, shown({ lessons: 'a-rule-1 b-rule-1' }),
      of({
        [INDEX]: index(cluster('a', { keywords: ['x'] }), cluster('a', { file: topicFile('b'), summary: 'Again.', keywords: ['x', 'y'] })),
        [topicFile('a')]: '## Rules\n- One.\n- Two.\n', [topicFile('b')]: '## Rules\n- Three.\n',
      }, exits(0, 'topics=1 lessons=2 triggers=2')),
      shown({ 'a-rule-1.rule': 'Three.', 'a-rule-2.rule': 'Two.', 'topics.a': { summary: 'Again.' } }),
    ],
  },
];
