// Files for `.agentsmesh/hooks.yaml`: hand-made ones and random ones. OWN is the program that sets the hook up,
// OLD and SHORT are others whose entries have to be replaced. In random files `u1`, `u2`, … mark lines that must
// stay as they are, and `c1`, `c2`, … comments that must stay.
const NPX = 'npx --no --offline agentsmesh lessons hook';
const OWN = 'OWN lessons hook';
const OLD = 'OLD lessons hook';
const SHORT = 'SHORT lessons hook';
const TOOLS = 'Edit|Write|NotebookEdit|Bash|PowerShell';
const LEGACY = 'Edit|Write|Bash';
const entry = (command, matcher = '"*"') => `  - matcher: ${matcher}\n    type: command\n    command: ${command}\n`;
const all = (command) => `PreToolUse:\n${entry(command, TOOLS)}UserPromptSubmit:\n${entry(command)}PostToolUseFailure:\n${entry(command)}SessionStart:\n${entry(command)}`;
const user = '  - matcher: Bash\n    command: ./a.sh\n';

/** What happens to the entries. */
const entries = [
  '', '\n\n', '# note', '# note\n', '# note\n\n', '\ufeff', '\ufeff# note\n', '  # note\n', '# note\r\n', '# note\r\n# more', 'Stop:\n  - command: ./s.sh\n', all(OWN), all(OLD), all(SHORT), all(NPX), `# top\n${all(OWN)}# end`, `Stop: []\n${all(OWN)}`,
  `PreToolUse:\n${user}`, `PreToolUse:\n${user}${entry(OWN, TOOLS)}`, `PreToolUse:\n${entry(OLD, LEGACY)}${user}`, `PreToolUse:\n${entry(OWN, LEGACY)}`, `PreToolUse:\n${entry(OWN, '"*"')}`, `PreToolUse:\n${entry(OWN, 'Edit|Write # only files')}`,
  `UserPromptSubmit:\n${entry(OWN, LEGACY)}`, `SessionStart:\n${entry(OWN, 'startup')}`, `SessionStart:\n${entry(OWN, '""')}`, `SessionStart:\n${entry(OWN, 'null')}`, `SessionStart:\n${entry(OWN, '~ # any')}`, `SessionStart:\n${entry(OWN, '')}`, `SessionStart:\n${entry(OWN, '5')}`, `SessionStart:\n${entry(OWN, '[a]')}`,
  `PreToolUse:\n${entry(OLD, LEGACY)}${entry(NPX, LEGACY)}`, `PreToolUse:\n${entry(OWN, TOOLS)}${user}${entry(OWN, TOOLS)}${user}${entry(OLD)}`, `PreToolUse:\n${user}  - command: ${NPX}\n    timeout: 5\n${entry(OWN)}${user}`,
  `PostToolUse:\n${entry(OLD, LEGACY)}`, `PostToolUse:\n${user}${entry(OLD, LEGACY)}`, `PostToolUse:\n${entry(OLD, LEGACY)}${user}`, `PostToolUse:\n${entry(OLD)}${entry(OWN)}Stop:\n${user}`, `Stop:\n${user}PostToolUse:\n${entry(OLD)}`, `PostToolUse:\n${user}`, 'PostToolUse:\n', 'PostToolUse: []\n', `PostToolUse: ${OWN}\n`, `PostToolUse:\n  command: ${OWN}\n`, `# a\nPostToolUse: # b\n  # c\n${entry(OWN)}  # d\n${entry(OLD)}    # e\n# f\nStop: []\n`,
  `SessionStart:\n  - command: ${OLD}\n`, `SessionStart:\n  - command: ${OLD}`, `SessionStart:\n  - command: ${OLD} # why\n    # inside\n  # after\n`, `SessionStart:\n  - type: prompt\n    command: ${OLD}\n    timeout: 3\n`, `SessionStart:\n  - command: ${OLD}\n    type:\n    matcher:\n`, `SessionStart:\n  - command: ${OLD}\n    type: { a: b } # c\n`, `SessionStart:\n  - type:\n      a: b\n      c: d\n    command: ${OLD}\n`, `SessionStart:\n  - type:\n      command\n    command:\n      ${OLD}\n`, `SessionStart:\n- type:\n  - a\n  command: ${OLD}\n`, `SessionStart:\n  - command: ${OLD}\n    type:\n      # c\n      - a\n      - b\n    note: x\n`,
  `SessionStart:\n  - command: "${OLD}"\n    type: 'prompt'\n    matcher: 'a'\n`, `SessionStart:\n  - command: '  ${OLD} '\n`, `SessionStart:\n  - command: "\\u0020${OLD}\\n"\n    type: "\\x63ommand"\n`, 'SessionStart:\n  - command: >\n      OLD\n      lessons hook\n    type: command\n', `SessionStart:\n  - command: |\n      ${OLD}\n`, `SessionStart:\n  - command: |-\n      ${OLD}\n\n    # c\n    note: |+\n      keep\n\n`, `SessionStart:\n  - command: |+\n      ${OWN}\n\n\n`, 'SessionStart:\n  - command: OLD\n      lessons\n      hook\n    x: 1\n', `SessionStart:\n  - command: ${OLD}\n    note: |+\n      keep\n\n\nStop: []\n`, `SessionStart:\n  - command: ${OLD}\n    note: >-\n      a\n      # b\n    # c\n`, `SessionStart:\n  - "command": "${OLD}"\n    "x": 1\n`,
  // Commands that only look like one of the setup.
  ...[' npx  agentsmesh lessons hook', 'npx agentsmesh@latest lessons hook', 'npx --package=x agentsmesh lessons hook', 'npx - agentsmesh lessons hook', 'npx agentsmesh -y lessons hook', 'npx --é agentsmesh lessons hook', 'npm agentsmesh lessons hook', 'agentsmesh  lessons hook', 'agentsmesh lessons hooks', 'agentsmesh lessons hook --debug', 'xagentsmesh lessons hook', 'sh -c "agentsmesh lessons hook"', 'npx x agentsmesh lessons hook', 'pnpm exec agentsmesh lessons hook', 'agentsmesh lessons query'].map((command) => `PreToolUse:\n  - command: '${command}'\n`),
  ...['npx agentsmesh lessons hook', 'npx -y agentsmesh lessons hook', 'npx --yes -q --a_b agentsmesh lessons hook', 'npx -- agentsmesh lessons hook', '\ufeffnpx -y agentsmesh lessons hook\u00a0', `npx ${'--a '.repeat(60)}agentsmesh lessons hook`].map((command) => `PreToolUse:\n  - command: '${command}'\n`),
  `PreToolUse:\n  - ${OLD}\n  - null\n  - [${OLD}]\n  - command: 5\n  - command:\n      - ${OLD}\n  - {}\n  -\n`, `PreToolUse:\n  - hooks:\n      - command: ${OLD}\nhooks:\n  PreToolUse:\n    - command: ${OLD}\npretooluse:\n  - command: ${OLD}\n`,
  // Events without a list.
  'PreToolUse:\nStop:\n', 'PreToolUse: # why\nStop:\n  # c\n', 'PreToolUse: ~\nUserPromptSubmit: null # c\nPostToolUseFailure: []\nSessionStart: [ ] # none\n', 'PreToolUse:', 'PreToolUse: ', 'PreToolUse: ~', 'PreToolUse: []', 'PreToolUse:\n  # - matcher: x\n  #   command: y\n\n# c\nStop: []\n', 'PreToolUse:\n\n  ~\nStop: 1\n',
  `PreToolUse: ${OLD}\nUserPromptSubmit:\n  command: ./mine.sh\n  # c\nPostToolUseFailure: 7 # d\nSessionStart: { command: ${OLD} }\n`, 'PreToolUse: |\n  text\n\nStop: []\n', 'PreToolUse: >+\n  text\n\nStop: []\n', 'PreToolUse: a\n  b\n  c\nStop: []\n', 'PreToolUse: "a\n  b" # c\nStop: []\n', 'PreToolUse:\n  a:\n    - b\n    # c\n    - d: |\n        e\nStop: []\n',
];

/** How a file is written. */
const styles = [
  `PreToolUse:\n- matcher: Bash\n  command: ./a.sh\n- command: ${OLD}\nSessionStart:\n- command: ${NPX}\n  timeout: 1\n- command: ./b.sh\n# end\n`,
  `  PreToolUse:\n      -   matcher: Bash\n          command: ./a.sh\n      -   command: ${OLD}\n  Stop:\n  - command: ./b.sh\n`,
  `"PreToolUse":\n  - "matcher": "Bash"\n    'command': './a.sh'\n'SessionStart' :\n  - {"command": "${OLD}"}\n  - { command: './b.sh', }\n`,
  `PreToolUse:\n  -\n    command: ./a.sh\n  -\n    command: ${OLD}\n  - # c\n    command: ./b.sh\nUserPromptSubmit:\n  -\n\n    # c\n    command: ${OLD}\n  -\n`,
  `PreToolUse: [{ matcher: Bash, command: ./a.sh }]\nUserPromptSubmit: [ {command: "${OLD}"}, {command: ./b.sh}, {command: ${NPX}} ]\nPostToolUse: [{command: ${OLD}}]\nSessionStart: [\n  { command: ./c.sh }, # c\n  { command: ./d.sh } # d\n]\n`,
  `PostToolUse: [{command: ${OLD}}, {command: ./a.sh}, {command: ${OLD}},]\nPreToolUse: [ ./x, {command: ${OLD}, }, {command: ${OLD}} , ]\nStop: [{command: ./b.sh}] # c\n`,
  '{}', '{}\n', ' {} \n', '--- {} # c\n', '# note\n{}\n', '{ }\n...\n', '{\n  # c\n}\n', '{ PreToolUse: [ { matcher: Bash, command: "./a.sh" }, ], Stop: [] }\n', '{PreToolUse: , Stop}\n', '{PreToolUse}\n', '{PreToolUse: [], UserPromptSubmit: null, SessionStart: ~ , PostToolUseFailure: {a: b}}\n', '{"PreToolUse":[{"command":"./a.sh"}]}', '{"PreToolUse":[],"Stop":[]}\n', `{PostToolUse: [{command: ${OLD}}]}\n`, `{PostToolUse: [{command: ${OLD}}], Stop: []}\n`, `{Stop: [], PostToolUse: [{command: ${OLD}}], }\n`, `{Stop: [], # c\n PostToolUse: [{command: ${OLD}}]}\n`,
  `${JSON.stringify({ PreToolUse: [{ matcher: 'Bash', command: 'echo "hi" \\ there', timeout: 3 }], Stop: [{ command: './s.sh' }] }, null, 2)}\n`,
  JSON.stringify({ PreToolUse: [{ command: './a.sh' }, { command: OLD, timeout: 3 }, { command: OWN }], UserPromptSubmit: [], PostToolUse: [{ command: OLD }, { command: './b.sh' }], SessionStart: [{ command: OWN }, { command: NPX }] }, null, 4),
  '# top\n\n# second\nPreToolUse: # on the key\n  # before the entry\n  - matcher: Bash # shell only\n    # inside\n    command: ./a.sh\n\n    timeout: 5\n    # deep\n  # after the entry\n\n# last\nStop:\n  - command: ./b.sh\n\n# end\n',
  `PreToolUse:\r\n  - matcher: Bash # note\r\n    command: ./a.sh\r\n  - command: ${OLD}\r\nStop:\r\n  - command: ./b.sh\r\nUserPromptSubmit:\r\nSessionStart: []\r\n`, `PreToolUse:\r\n  - command: ${OLD}`, '\ufeffPreToolUse:\n  - command: ./a.sh', '# note\n\ufeffPreToolUse:\n  - command: ./a.sh\n', `\ufeffSessionStart:\n  - command: ${OLD}\n`,
  '%YAML 1.2\n---\n# inside\nPreToolUse:\n  - command: ./a.sh\n...\n', '---\nStop:\n  - command: ./a.sh\n  # c\n... # end\n# after\n', '--- # c\nPreToolUse:\n...', '--- !!map\nStop: []\n', '--- &x\nStop: []\n', '!!map {}\n',
  `? PreToolUse\n: - command: ./a.sh\n  - command: ${OLD}\n? SessionStart\n: !!seq\n  - !!map { command: !!str ./b.sh, n: 0x1F, o: 0o17, f: 1e3, d: 2026-01-01, y: yes, t: true, z: ~ }\n3: three\ntrue: yes\nnull: none\n`, `? PostToolUse\n: - command: ${OLD}\n? Stop\n`, '? PreToolUse\n? Stop\n', `? PreToolUse # c\n  # d\n\n${all(OWN).replace(/[^]*?(?=User)/, '')}`, `? PreToolUse\n: ~\n? SessionStart\n:\n  - command: ${OLD}\n    ? type\n    : prompt\n`,
  `base: &base\n  matcher: Bash\n  command: ./a.sh\nPreToolUse:\n  - *base\n  - <<: *base\n    timeout: 4\n  - &own { command: ${OLD} }\nStop: &list\n  - command: ./s.sh\nSubagentStop: *list\n`,
  `PreToolUse: &pre\n  - &own\n    command: &c ${OLD}\n    matcher: &m ${LEGACY}\nStop: *pre\nNotification:\n  - *own\n  - command: *c\n    matcher: *m\n`, `UserPromptSubmit:\n  - command: &c ${OLD}\nSessionStart:\n  - command: *c\n`, `SessionStart: &s []\nStop: *s\n`, 'PreToolUse: &x\nStop: []\n', `PreToolUse:\n  - !!map\n    command: !!str ${OLD}\n    type: !!str prompt\n  - !!map {command: ./a.sh}\n`,
];

/** Files that are refused, by both programs in the same way. */
const refused = [
  'PreToolUse: [\n', 'PreToolUse:\n\t- command: x\n', 'a: 1\na: 2\n', 'a: 1\n---\nb: 2\n', 'PreToolUse:\n  - command: x\n matcher: y\n', 'a: b: c\n', '- PreToolUse\n', 'just words\n', '---\n', 'null\n', '[]\n', '&a x\n', '7', '"x"\n', 'a: "open\n', 'PreToolUse:\n  - command: "\\q"\n', '... \n', 'a: *nowhere\n', `${all(OWN)}a: *nowhere\n`, 'a: &b\n  - *c\n- d\n', 'PreToolUse: &x ~\nStop: *x\n', `PreToolUse:\n  - command: ${OLD}\n  - &x { command: ${OLD} }\nStop: *x\n`,
];

export const hooksTexts = [...entries, ...styles, ...refused];

/** What a new file starts with. */
export const templates = [null, '', '# note', '# note\n', 'Stop:\n  - command: ./a.sh\n', '{}\n', all(OWN), `PreToolUse:\n${entry(OLD, LEGACY)}`, 'PreToolUse: [\n', '- a\n', '---\n', 'a: *b\n'];

const EVENTS = ['PreToolUse', 'UserPromptSubmit', 'PostToolUseFailure', 'SessionStart', 'PostToolUse', 'Stop', 'SubagentStop', 'Notification'];

/** Random hooks files. */
export function hooksDocs({ int, pick }) {
  const some = (n) => int(n) === 0;
  const pad = (n) => ' '.repeat(n);
  let marks = 0;
  const mark = (letter) => `${letter}${(marks += 1)}`;
  const quoted = (text) => pick([text, text, text, `"${text}"`, `'${text}'`]);
  const note = (indent, letter = 'c') => (some(6) ? `${pad(indent)}# ${mark(letter)} note\n` : some(9) ? '\n' : '');
  const tail = (letter = 'c') => (some(6) ? ` # ${mark(letter)}` : some(20) ? '  ' : '');
  const managed = (indent) => {
    const command = pick([OWN, OLD, SHORT, NPX, 'npx agentsmesh lessons hook', 'npx -y agentsmesh lessons hook']);
    const [program, ...rest] = command.split(' lessons ');
    return pick([command, command, command, `"${command}"`, `'${command}'`, `" ${command} "`, `>-\n${pad(indent + 2)}${program}\n${pad(indent + 2)}lessons ${rest}`, `|\n${pad(indent + 2)}${command}`, `\n${pad(indent + 2)}${command}`]);
  };
  // The fields of an entry as [key, text], and whether it is ours.
  const fields = (isOurs, indent) => {
    const made = isOurs
      ? [['command', managed(indent)], ...(some(3) ? [] : [['matcher', pick([TOOLS, LEGACY, LEGACY, 'Edit', '"*"', "'*'", '~', '', 'null', '""'])]]), ...(some(3) ? [] : [['type', pick(['command', 'command', '"command"', 'prompt', '', '~'])]])]
      : [['command', quoted(`./${mark('u')}.sh --x`)], ...(some(2) ? [['matcher', pick(['Bash', 'Edit|Write', '"*"', "'Bash|Edit'"])]] : []), ...(some(2) ? [['type', 'command']] : [])];
    if (some(3)) made.push(['timeout', String(int(9))]);
    if (some(12)) made.push(['note', `|${pick(['', '-', '+'])}\n${pad(indent + 2)}text\n${pad(indent + 4)}more${pick(['', '\n', '\n\n'])}`]);
    if (some(12)) made.push(['env', `\n${pad(indent + 2)}A: 1\n${pad(indent + 2)}B: [x, y]`]);
    for (let i = made.length - 1; i > 0; i--) {
      const j = int(i + 1);
      [made[i], made[j]] = [made[j], made[i]];
    }
    return made;
  };
  const flowMap = (isOurs) => {
    const pairs = fields(isOurs, 0).filter(([, text]) => !text.includes('\n')).map(([key, text]) => `${quoted(key)}: ${text}`);
    if (!pairs.some((pair) => pair.includes('command'))) pairs.push(isOurs ? `command: ${OLD}` : `command: ./${mark('c')}.sh`);
    return `{${pick(['', ' '])}${pairs.join(', ')}${some(6) ? ',' : ''}${pick(['', ' '])}}`.replaceAll(/\bu(\d+)/g, 'c$1');
  };
  // One entry with its dash. Dropped ones have no marks, since they may go.
  const item = (indent, isOurs, isDropped) => {
    const letter = isOurs ? 'c' : 'u';
    const step = pick([1, 1, 1, 1, 3]);
    if (some(7)) return `${pad(indent)}- ${flowMap(isOurs)}${isDropped ? '' : tail(letter)}\n`;
    if (!isOurs && some(25)) return `${pad(indent)}- ${pick(['~', 'text', '[a, b]', '{}', ''])}\n`;
    const inner = indent + 1 + step;
    const lead = some(12) ? `${pad(indent)}-\n${pad(inner)}` : `${pad(indent)}-${pad(step)}`;
    return fields(isOurs, inner).map(([key, text], i) => {
      const above = i > 0 && !isDropped ? note(inner, letter) : '';
      const end = isDropped || /[\n|>]/.test(text) ? '' : tail(letter);
      return `${above}${i === 0 ? lead : pad(inner)}${quoted(key)}:${text === '' || text.startsWith('\n') ? '' : ' '}${text}${end}\n`;
    }).join('');
  };
  const plan = (event) => {
    const count = pick([1, 1, 2, 2, 3, 4]);
    const kinds = Array.from({ length: count }, () => some(2));
    const isRecall = EVENTS.indexOf(event) < 4;
    return kinds.map((isOurs, i) => [isOurs && event !== 'Stop', isOurs && (event === 'PostToolUse' || (isRecall && kinds.indexOf(true) < i))]);
  };
  const event = (name, base) => {
    const key = `${pad(base)}${quoted(name)}${some(12) ? ' ' : ''}:`;
    const end = name === 'PostToolUse' ? '' : tail();
    const kind = int(12);
    if (kind === 0) return `${key}${pick(['', ' ', ' ~', ' null'])}${tail()}\n${note(base + 2)}`;
    if (kind === 1) return `${key} ${pick(['[]', '[ ]'])}${tail()}\n`;
    if (kind === 2) {
      const items = plan(name).map(([isOurs]) => flowMap(isOurs));
      const [open, gap, close] = pick([['', ', ', ''], [' ', ' , ', ' '], [`\n${pad(base + 2)}`, `,\n${pad(base + 2)}`, `\n${pad(base)}`]]);
      return `${key} [${open}${items.join(gap)}${some(5) ? ',' : ''}${close}]${end}\n`;
    }
    const indent = base + pick([0, 2, 2, 2, 4]);
    const items = plan(name).map(([isOurs, isDropped]) => note(Math.max(indent, base + 1)) + item(indent, isOurs, isDropped));
    return `${key}${end}\n${items.join('')}${note(indent + 2)}`;
  };
  const names = () => EVENTS.filter(() => some(2)).sort(() => int(3) - 1);
  const flowFile = () => {
    const pairs = names().map((name) => `${quoted(name)}: ${some(6) ? pick(['[]', '~', '']) : `[${plan(name).map(([isOurs]) => flowMap(isOurs)).join(', ')}]`}`);
    return some(2) ? `{ ${pairs.join(', ')} }\n` : `{\n  ${pairs.join(',\n  ')}\n}\n`;
  };
  const jsonFile = () => {
    const entries = (name) => plan(name).map(([isOurs]) => ({ ...(some(2) ? { matcher: 'Bash' } : {}), command: isOurs ? pick([OWN, OLD, SHORT, NPX]) : `./${mark('c')}.sh`, ...(some(2) ? { type: 'command' } : {}) }));
    return JSON.stringify(Object.fromEntries(names().map((name) => [name, entries(name)])), null, pick([0, 2, 4]));
  };
  const blockFile = () => {
    const base = some(12) ? 2 : 0;
    const head = pick(['', '', '', '# c0 top\n', '# c0 top\n\n', '---\n', '%YAML 1.2\n---\n', base ? '' : '\ufeff']);
    const body = names().map((name) => note(base) + event(name, base)).join('');
    return head + body + pick(['', '', '', '\n', '# end\n', '...\n']);
  };
  return () => {
    marks = 0;
    const kind = int(8);
    const text = kind === 0 ? flowFile() : kind === 1 ? jsonFile() : blockFile();
    const cut = some(6) ? text.replace(/\n$/, '') : text;
    return some(8) ? cut.replaceAll('\n', '\r\n') : cut;
  };
}
