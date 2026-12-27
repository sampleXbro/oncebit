// Writes init.json: the managed texts, root rules before and after a setup, setups of random projects, and what
// `init` prints. With TEXTS=ONCEBIT/src/lessons/init it also writes the managed texts to the files that the program
// reads: SKILL.md, rule.md and the older wordings of the rule, old-rule-0.md and so on.
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const host = resolve(process.argv[3] ?? process.cwd());
const { lessonsSkillFile } = await load('lessons/skill');
const { LESSONS_PROCEDURAL_RULE: rule } = await load('lessons/paths');
const { lessonsParagraphBlock, appendLessonsParagraph } = await load('targets/projection/lessons-paragraph');
const { LESSONS_CONTRACT_START: START, LESSONS_CONTRACT_END: END } = await load('targets/projection/managed-blocks');

/** The host does not export the older wordings of the rule, so they come from its source. */
const source = readFileSync(join(host, 'src/targets/projection/lessons-paragraph.ts'), 'utf8');
const oldRules: string[] = new Function(`return ${/ LEGACY_RAW_FORMS = (\[[^]*?\n\]);/.exec(source)![1]}`)();

const GRAPH = '.agentsmesh/lessons/lessons.json';
const block = lessonsParagraphBlock(GRAPH);
const texts = { skill: `${rename(lessonsSkillFile(GRAPH))}\n`, rule: rename(rule), oldRules };
if (process.env.TEXTS) {
  const files = { 'SKILL.md': texts.skill, 'rule.md': `${texts.rule}\n`, ...Object.fromEntries(oldRules.map((text, i) => [`old-rule-${i}.md`, `${i === 0 ? text.replaceAll('agentsmesh lessons', 'oncebit lessons') : text}\n`])) };
  for (const [name, text] of Object.entries(files)) writeFileSync(join(process.env.TEXTS, name), text);
}

/** Short names for the long texts, so that the golden file stays small. */
const names: [string, string][] = [['<block>', block], ['<rule>', rule], ...oldRules.map((text, i): [string, string] => [`<old ${i + 1}>`, text]), ['<start>', START], ['<end>', END]];
const long = (text: string) => names.reduce((all, [name, value]) => all.replaceAll(name, () => value), text);
const short = (text: string) => names.reduce((all, [name, value]) => all.replaceAll(value, () => name), text);

const { int, pick, text } = random(5);
const chance = (percent: number) => int(100) < percent;

// Pieces of a root rule. Front matter, marker lines and pasted rules in odd places and with odd line ends.
const FRONTS = ['---\nroot: true\n---', '---\nroot: true\n---\n', '--- \t\nroot: true\n---\t \n', '---\r\nroot: true\r\n---\r\n', '---\n---', '---\nopen: yes\n', '---\na: b --- c\n ---\n---x\n---\n', '---\nx: 1\n---\u2028', '---\rx: 1\r---\r', '----\n---\n', '\n---\nx: 1\n---\n', '\ufeff---\nx: 1\n---\n', '---\n\n---\r', '---\nx: 1\u2029---\n', '---\nx: 1\n---\u0085'];
const PIECES = ['<block>', '<rule>', '<old 1>', '<old 2>', '<old 3>', '<start>', '<end>', '<start>\nold words\n<end>', '<start><end>', 'Text.', '# Rules', '---', '$&', '$1', '日本', '😀', '<rule> ', ' <old 2>', '<rule>\n<rule>', '\n\n<rule>\n\n<rule>\n\n<rule>'];
const GAPS = ['', '\n', '\n\n', '\n\n\n', ' ', '\t', '\r\n', '\r\n\r\n', '\ufeff', '\u2028', '\u0085', '\u00a0', '\r'];
const page = () => `${chance(50) ? pick(FRONTS) : ''}${Array.from({ length: int(7) }, () => pick(GAPS) + pick(PIECES)).join('')}${pick(GAPS)}${pick(GAPS)}`;
const pages = [...FRONTS, ...PIECES, ...GAPS, ...FRONTS.flatMap((front) => [`${front}Text.\n`, `${front}\n\n<block>\n\nText.\n`])];
const rules = [...pages, ...Array.from({ length: cases * 2 }, page)].map((before) => [before, short(appendLessonsParagraph(long(before)))]);

save({ texts, rules });
