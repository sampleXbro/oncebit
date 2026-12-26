// hooks.yaml in `init --lessons`: which entries are ours, what is repaired, many YAML styles, broken files.
// The files are compared by meaning; the notes in them are checked with grep.
import { PROJECT, has, init } from '../steps.mjs';

const HOOKS = '.agentsmesh/hooks.yaml';
const NPX = 'npx --no --offline agentsmesh lessons hook';
const OLD = 'agentsmesh lessons hook';

/** Set lessons up with this hooks.yaml. */
const wire = (yaml) => ({ ...init(), files: { [HOOKS]: yaml }, expect: has('Wired the lessons recall hook into .agentsmesh/hooks.yaml') });
/** The notes in hooks.yaml. Ours keeps the line ends of the user, AgentsMesh writes the file again without `\r`. */
const notes = (...texts) => ({ sh: `grep -o '# .*' ${HOOKS} | tr -d '\\r'`, expect: has(...texts) });
const skipped = (yaml, reason) => ({
  ...init(), files: { [HOOKS]: yaml },
  expect: has(`⚠   Skipped the lessons recall hook: .agentsmesh/hooks.yaml ${reason}. Fix this, then re-run 'oncebit init --lessons'.`),
});
const [INVALID, NO_MAP] = ['is not valid YAML', 'does not hold a map of events'];

/**
 * The commands in hooks.yaml with their exact names; the comparison itself treats the names of both programs as equal.
 * Ours is `oncebit agentsmesh lessons hook`, because AgentsMesh finds a recall hook by its own words (a decision).
 */
const names = (own, ...texts) => ({
  sh: `case $($PROGRAM --version) in agentsmesh*) own='${OLD}';; *) own='oncebit ${OLD}';; esac
    grep -oE 'command: .*' ${HOOKS} | sed -e "s/^command: ['\\"]*$own['\\"]*$/own/" -e 's/agentsmesh/[&]/' -e 's/oncebit/[&]/'`,
  expect: (out) => {
    has(...texts)(out);
    if (out.match(/^own$/gm).length !== own) throw new Error(`not ${own} own entries:\n${out}`);
  },
});

export default [
  {
    name: 'entries: own ones stay, old, doubled and misplaced ones are repaired',
    files: PROJECT,
    steps: [
      wire('PreToolUse:\n  - matcher: Bash\n    command: ./a.sh\n  - command: ./b.sh\nPostToolUse:\n  - matcher: Edit\n    command: ./c.sh\nversion: 1\n'),
      // No matcher, matchers a user chose, a wrong type, other keys.
      wire(`PreToolUse:\n  - command: ${NPX}\n    timeout: 5\nSessionStart:\n  - type: prompt\n    command: ${OLD}\n    matcher: startup\nUserPromptSubmit:\n  - matcher: Edit|Write|Bash\n    command: ${OLD}\nPostToolUseFailure:\n  - matcher: ""\n    command: ${OLD}\n`),
      // The matcher of the first version, an empty matcher, the event of an older version.
      wire(`PreToolUse:\n  - matcher: Edit|Write|Bash\n    type: command\n    command: ${OLD}\nUserPromptSubmit:\n  - matcher: null\n    command: npx ${OLD}\nPostToolUse:\n  - matcher: Edit\n    command: ${OLD}\n`),
      // Doubled entries around own ones.
      wire(`PreToolUse:\n  - command: ./first.sh\n  - matcher: Write\n    command: npx ${OLD}\n    note: keep\n  - command: ${OLD}\n    timeout: 9\n  - command: ./last.sh\n  - command: ${NPX}\nPostToolUse:\n  - command: ./keep.sh\n  - command: ${NPX}\n  - command: ${OLD}\nSessionStart: []\n`),
      // Ways to start the hook that a user wrote; only the first and the last one are ours.
      wire(`PreToolUse:\n  - command: "  npx -y ${OLD}  "\n  - command: ${OLD} --debug\n  - command: npx agentsmesh@latest lessons hook\n  - command: npx agentsmesh  lessons hook\n  - command: npx --package=x ${OLD}\n  - command: sh -c "${OLD}"\n  - command: cd x && ${OLD}\n  - command: npx --yes -q ${OLD}\n`),
      wire(`PreToolUse:\n  - matcher: Bash\n    hooks:\n      - type: command\n        command: ${OLD}\nhooks:\n  PreToolUse:\n    - command: ${OLD}\npretooluse:\n  - command: ${OLD} --debug\nSessionStart :\n  - command: ./s.sh\n`),
      wire(`PreToolUse:\n  - ${OLD}\n  - null\n  - [${OLD}]\n  - command: 5\n  - command:\n      - ${OLD}\n  - {}\n`),
      wire(`PreToolUse:\nUserPromptSubmit: ${OLD}\nPostToolUseFailure:\n  command: ./mine.sh\nSessionStart: 7\nPostToolUse:\n  command: ${OLD}\n`),
    ],
  },
  {
    name: 'which program an entry starts',
    // The check needs to know which program wrote the file.
    turns: false,
    files: PROJECT,
    steps: [
      wire(`PreToolUse:\n  - command: ${NPX}\n  - command: ${OLD}\nSessionStart:\n  - command: ./start.sh\n`), names(4, 'command: ./start.sh'),
      wire(`PreToolUse:\n  - command: ${OLD} --debug\n  - command: pnpm exec ${OLD}\n  - command: npx agentsmesh@latest lessons hook\nPostToolUse:\n  - command: ${OLD}\n`),
      names(4, 'command: [agentsmesh] lessons hook --debug', 'command: pnpm exec [agentsmesh] lessons hook', 'command: npx [agentsmesh]@latest lessons hook'),
      // The hint quotes the entry, so the name of AgentsMesh is right here.
      { ...wire(`Stop:\n  - command: " npx ${OLD} "\n`), ignore: ['name'], expect: has('⚠   Lessons recall hooks run `npx oncebit lessons hook`, but this project now calls `oncebit lessons hook`; re-run') },
      { ...init('--json'), ignore: ['name'], expect: has('"recallHook":{"status":"current"}', '"recallHookTeamHint":"Lessons recall hooks run `npx oncebit lessons hook`, but') },
      { sh: `sed 's/agentsmesh/[&]/' ${HOOKS} | grep -c 'npx \\[agentsmesh\\] lessons hook'`, expect: has('1') },
      // The older form of each program's own entry (a decision for ours) becomes the current one.
      { sh: `case $($PROGRAM --version) in agentsmesh*) old='${NPX}';; *) old='oncebit lessons hook';; esac
          printf 'PreToolUse:\\n  - command: %s\\nStop:\\n  - command: ./stop.sh\\n' "$old" > ${HOOKS}
          $PROGRAM init --lessons 2>&1 | grep Wired`, expect: has('Wired the lessons recall hook into .agentsmesh/hooks.yaml') },
      names(4, 'command: ./stop.sh'),
      // The words for teammates without the program differ by a decision; the other steps hide them.
      { sh: `case $($PROGRAM --version) in
          agentsmesh*) who="a global agentsmesh: teammates without a global install will not get lesson recall; add agentsmesh as a devDependency and re-run 'agentsmesh init --lessons'.";;
          *) who='oncebit from PATH: teammates without it will not get lesson recall.';; esac
          $PROGRAM init --lessons 2>&1 | grep -cxF "⚠   Lessons recall hooks call $who"`, expect: has('1') },
    ],
  },
  {
    name: 'YAML styles, notes, line ends, empty files',
    files: PROJECT,
    steps: [
      wire('# top\n\n# second\nPreToolUse: # on the key\n  # before the entry\n  - matcher: Bash # shell only\n    # inside\n    command: ./a.sh\n\n    timeout: 5\n  # after the entry\n\n# last\n'),
      notes('# top', '# second', '# on the key', '# before the entry', '# shell only', '# inside', '# after the entry', '# last'),
      wire('{ PreToolUse: [ { matcher: Bash, command: "./a.sh" }, ], Stop: [] }\n'),
      wire({ PreToolUse: [{ matcher: 'Bash', command: 'echo "hi" \\ there', timeout: 3 }], Stop: [{ command: './s.sh' }] }),
      wire(`"PreToolUse":\n- {command: ./a.sh,matcher: Bash}\n- {command: "a: b", x: "#no", y: a#b, z: "- d"}\n- "matcher": 'it''s'\n  'command': "tab\\t\\u00e9 \\x41 \\\n    joined" # real note\n- command: '${OLD}'\nUserPromptSubmit: [{ matcher: Edit, command: ${OLD} }, { command: ./b.sh }]\nStop: [ {command: echo a#b "c"} ] # end\n`),
      notes('# real note', '# end'),
      wire(`PreToolUse:\n    -   matcher: "*"\n        command: >-\n            one\n            two\n\n            three\n    -   command: |\n          first\n            second\n    -   command: |+\n          keep\n\n    -   command: >\n          agentsmesh\n          lessons hook\nStop:\n-\n  command: ${'word '.repeat(40)}end\nSessionStart:\n  - command: |\n      npx ${OLD}\n`),
      wire(`base: &base\n  matcher: Bash\n  command: ./a.sh\nPreToolUse:\n  - *base\n  - <<: *base\n    timeout: 4\n  - &own { command: npx ${OLD} }\nStop: &list\n  - command: ./s.sh\nSubagentStop: *list\n`),
      wire('PreToolUse:\r\n  - matcher: Bash # note\r\n    command: ./a.sh\r\nStop:\r\n  - command: ./b.sh\r\n'), notes('# note'),
      wire('\ufeffPreToolUse:\n  - command: ./a.sh'), wire('%YAML 1.2\n---\n# inside\nPreToolUse:\n  - command: ./a.sh\n...\n'), notes('# inside'),
      wire(''), wire('# only a note\n\n# another\n'), notes('# only a note', '# another'), wire('{}\n'),
      wire('? PreToolUse\n: !!seq\n  - !!map { command: !!str ./a.sh, n: 0x1F, o: 0o17, f: 1e3, d: 2026-01-01, y: yes, t: true, z: ~ }\n3: three\ntrue: yes\nnull: none\n'),
    ],
  },
  {
    name: 'files that hold no map of events stay as they are',
    files: PROJECT,
    steps: [
      ...['PreToolUse: [\n', 'PreToolUse:\n\t- command: x\n', 'a: 1\na: 2\n', 'a: 1\n---\nb: 2\n', 'PreToolUse:\n  - command: x\n matcher: y\n', 'a: b: c\n'].map((yaml) => skipped(yaml, INVALID)),
      ...['- PreToolUse\n', 'just words\n', '---\n'].map((yaml) => skipped(yaml, NO_MAP)),
      { ...init('--json'), files: { [HOOKS]: 'a: "open\n' }, expect: has(`"recallHook":{"status":"skipped","reason":".agentsmesh/hooks.yaml ${INVALID}"}`, '"recallHookInjected":false', '"recallHookTeamHint":null') },
      { ...init('--json'), files: { [HOOKS]: 'null # nothing\n' }, expect: has(`"reason":".agentsmesh/hooks.yaml ${NO_MAP}"`) },
      { ...init(), files: { [HOOKS]: 'a: *nowhere\n' }, expect: has('✗ Unresolved alias (the anchor must be set before the alias): nowhere') },
    ],
  },
];
