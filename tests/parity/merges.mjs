// Steps for merges of the lessons graph: three versions of it, the driver run on them, and checks.
import { isDeepStrictEqual } from 'node:util';

const PATTERNS = {
  f: (name) => ({ kind: 'file_glob', pattern: `${name}/**` }),
  c: (name) => ({ kind: 'command_pattern', pattern: `^${name}` }),
  k: (name) => ({ kind: 'keyword', pattern: name }),
};
const isTrigger = (word) => /^[fck]-/.test(word);
const node = (id, name) => PATTERNS[id[0]](name);
const only = (table, change) => Object.fromEntries(Object.entries(table).filter(([, v]) => v !== null).map(([k, v]) => [k, change(v, k)]));

/**
 * A graph. A lesson is `id: 'word word'` or `id: ['word word', { other fields }]`: its topics and triggers. A
 * trigger names its kind and pattern: `f-src` is the file pattern `src/**`, `c-make` the command `^make`,
 * `k-tabs` a keyword. `topics` and `triggers` add or replace a summary or the name in a pattern.
 */
export function version(lessons, { topics = {}, triggers = {}, ...more } = {}) {
  const made = { version: 2, lessons: {}, topics: {}, triggers: {} };
  for (const [id, row] of Object.entries(lessons)) {
    if (row === null) continue;
    const [words, fields] = Array.isArray(row) ? row : [row, {}];
    const all = words.split(' ').filter(Boolean);
    const [own, about] = [all.filter(isTrigger), all.filter((word) => !isTrigger(word))];
    for (const word of about) made.topics[word] = { summary: `About ${word}.` };
    for (const word of own) made.triggers[word] = node(word, word.slice(2));
    made.lessons[id] = { rule: `Rule of ${id}.`, topics: about, triggers: own, evidence: [], status: 'active', createdAt: '2026-01-01', ...fields };
  }
  Object.assign(made.topics, only(topics, (summary) => ({ summary })));
  Object.assign(made.triggers, only(triggers, (name, id) => node(id, name)));
  return { ...made, ...more };
}

/** The versions base, ours and theirs from tables with one column for each; `null`: not there. */
export function three(lessons, { topics = {}, triggers = {}, ...more } = {}) {
  const column = (table, i) => Object.fromEntries(Object.entries(table).map(([k, v]) => [k, v === null ? null : v[i]]));
  return [0, 1, 2].map((i) => version(column(lessons, i), { topics: column(topics, i), triggers: column(triggers, i), ...column(more, i) }));
}

/** What a step printed or wrote does not show what the scenario is about. */
export function wrong(what, seen) {
  throw new Error(`${what}\n${typeof seen === 'string' ? seen.slice(0, 3000) : JSON.stringify(seen, null, 1)}`);
}

/** An `expect` that wants this exit code and all these texts. */
export const exits = (code, ...texts) => (stdout, status, stderr) => {
  const said = `${stdout}${stderr}`;
  if (status !== code) wrong(`exit ${status}, not ${code}`, said);
  for (const text of texts) if (!said.includes(text)) wrong(`no ${JSON.stringify(text)}`, said);
};

/**
 * Run lessons commands one after the other. Both outputs name the command, its exit code follows; `codes` are
 * the wanted exit codes as one text. `before` and `after` are shell commands around each.
 */
export const each = (commands, { codes, texts = [], more = '', before = 'true', after = 'true', ...step }) => ({
  sh: `say() { echo "== $1"; echo "== $1" >&2; }\n${commands
    .map((command) => `say '${command}'; ${before}; $PROGRAM lessons ${command} ${more}; echo "exit $?"; ${after}`)
    .join('\n')}`,
  expect: (stdout, status, stderr) => {
    const seen = [...stdout.matchAll(/^exit (\d+)$/gm)].map((m) => m[1]).join('');
    if (seen !== codes) wrong(`exit codes ${seen}, not ${codes}`, `${stdout}${stderr}`);
    exits(0, ...texts)(stdout, status, stderr);
  },
  ...step,
});

/**
 * An `expect` for a printed graph. `wanted` holds the ids of `lessons`, `topics` or `triggers` as one text, or
 * single values: `id.field` of a lesson, `topics.id` or `triggers.id` (`undefined`: not there).
 */
export const holds = (wanted) => (stdout, status, stderr) => {
  if (status !== 0) wrong(`exit ${status}`, `${stdout}${stderr}`);
  const made = JSON.parse(stdout.slice(stdout.indexOf('{')));
  for (const [path, value] of Object.entries(wanted)) {
    const [first, field] = path.split('.');
    const table = first === 'topics' || first === 'triggers' ? made[first] : made.lessons[first];
    const found = field !== undefined ? table?.[field] : first === 'version' ? made.version : Object.keys(made[first]).join(' ');
    const seen = Array.isArray(found) ? found.join(' ') : found;
    if (!isDeepStrictEqual(seen, value)) wrong(`${path} is ${JSON.stringify(seen)}, not ${JSON.stringify(value)}`, made);
  }
};

const DRIVER = '$PROGRAM lessons merge-driver base.json ours.json theirs.json';

/** Run the driver on three versions: graphs, texts, or `null` for a missing file. */
export const drive = ([base, ours, theirs], expect, command = DRIVER) => ({
  files: { 'base.json': base, 'ours.json': ours, 'theirs.json': theirs }, sh: command, expect,
});

/** Merge in both directions: the result must not depend on which side is ours. */
export const union = ([base, ours, theirs], wanted) =>
  [[base, ours, theirs], [base, theirs, ours]].map((sides) => drive(sides, holds(wanted), `${DRIVER} && cat ours.json`));

export const ATTRIBUTE = '.agentsmesh/lessons/lessons.json merge=agentsmesh-lessons\n';
/** Git starts the program whose turn it is as the merge driver of this clone. */
export const SET_DRIVER = `git config merge.agentsmesh-lessons.driver '$PROGRAM lessons merge-driver %O %A %B'`;

/**
 * A repository where `main` (checked out) and `other` hold two versions of the graph over a common one. A
 * version is a graph, a text or `null` for no file; `driver` is a command that sets the driver up; `top` is the
 * folder of the repository when the project is only a part of it.
 */
export const repository = ([base, ours, theirs], { driver = 'true', files = {}, top = '.', ...step } = {}) => {
  const at = (name) => `${step.cwd ?? '.'}/${name}`;
  return {
    files: { [at('base.json')]: base, [at('ours.json')]: ours, [at('theirs.json')]: theirs, ...files },
    sh: `G=.agentsmesh/lessons/lessons.json
      put() { rm -f $G; [ ! -e $1.json ] || mv $1.json $G; git add -A . && git commit -q --allow-empty -m $1; }
      git init -q -b main ${top} && ${driver} && mkdir -p .agentsmesh/lessons && printf 'base.json\\nours.json\\ntheirs.json\\n' > ${top}/.git/info/exclude &&
      put base && git checkout -q -b other && put theirs && git checkout -q main && mkdir -p .agentsmesh/lessons && put ours && git status --short`,
    expect: exits(0),
    ...step,
  };
};
