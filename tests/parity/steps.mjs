// Short names for the steps scenarios are made of.

/** Run the program with these arguments; the last one may be an options object. */
export function cli(...args) {
  const options = typeof args.at(-1) === 'object' ? args.pop() : {};
  return { run: args, ...options };
}

export const lessons = (...args) => cli('lessons', ...args);

/** Run a lessons command twice: once for people, once with `--json`. */
export const both = (...args) => [lessons(...args), lessons(...args, '--json')];

export const git = (...args) => ({ git: args });

/** Send one hook payload: an object, or the raw text or bytes. */
export const hook = (payload, options = {}) => ({
  run: ['lessons', 'hook', ...(options.args ?? [])],
  stdin: typeof payload === 'string' || Buffer.isBuffer(payload) ? payload : JSON.stringify(payload),
  ...options,
});

/** A Claude Code payload for one tool call in session `s1`. */
export const tool = (event, name, input, extra = {}, options = {}) =>
  hook({ hook_event_name: event, tool_name: name, tool_input: input, session_id: 's1', ...extra }, options);

export const edit = (file, extra, options) => tool('PreToolUse', 'Edit', { file_path: file }, extra, options);

export const bash = (command, extra, options) => tool('PreToolUse', 'Bash', { command }, extra, options);

/** A failed tool call: a command, or an edit of a file. */
export const failed = (input, error, extra = {}, options = {}) =>
  tool('PostToolUseFailure', input.command === undefined ? 'Edit' : 'Bash', input, { error, ...extra }, options);

export const prompt = (text, extra = {}, options = {}) =>
  hook({ hook_event_name: 'UserPromptSubmit', prompt: text, session_id: 's1', ...extra }, options);

export const start = (source, extra = {}, options = {}) =>
  hook({ hook_event_name: 'SessionStart', source, session_id: 's1', ...extra }, options);

/** Capture a lesson for a new topic. */
export const learn = (rule, topic, ...triggers) =>
  lessons('add', rule, '--topic', topic, '--new-topic', '--topic-summary', `About ${topic}.`, ...triggers);

/** An `expect` that wants all these texts in what the host printed. */
export const has = (...texts) => (stdout, status, stderr = '') => {
  const said = `${stdout}${stderr}`;
  const missing = texts.find((text) => !said.includes(text));
  if (missing !== undefined) throw new Error(`no ${JSON.stringify(missing)}; exit ${status}\n${said.slice(0, 3000)}`);
};

/** An AgentsMesh project: here `init --lessons` adds the lessons part only, without it the host makes a full project. */
export const PROJECT = { 'agentsmesh.yaml': 'version: 1\ntargets: [claude-code]\n', 'package.json': '{}' };

/**
 * Set lessons up in the project. The hint for teammates without the program and the last words about the next steps
 * are our own (a decision), so the view hides them. The host gives the hint only next to a package.json, ours always.
 */
export const init = (...args) => ({
  view: (text) => text.replace(/Lessons recall hooks call [^\n"]*/, '<team hint>').replace(/^\S*✓ \S*Lessons (?:subsystem|are) ready [^]*/m, '<next steps>'),
  ...cli('init', '--lessons', ...args),
});

/** A step with one more check: `wrong` tells what is wrong with the output, or nothing. */
const also = (step, wrong) => ({
  ...step,
  expect: (stdout, status, stderr) => {
    step.expect?.(stdout, status, stderr);
    const reason = wrong(stdout, status);
    if (reason) throw new Error(`${reason}; exit ${status}\n${stdout.slice(0, 3000)}`);
  },
});

/** A step that must print all these texts. */
export const says = (step, ...texts) => also(step, (stdout, status) => has(...texts)(stdout, status));

/** A step that must print none of these texts. */
export const lacks = (step, ...texts) =>
  also(step, (stdout) => {
    const extra = texts.find((text) => stdout.includes(text));
    return extra === undefined ? '' : `unwanted ${JSON.stringify(extra)}`;
  });

/** A step that must succeed and print nothing. */
export const silent = (step) => also(step, (stdout, status) => (stdout || status ? 'not silent' : ''));

/** A hook step that must inject exactly these lessons, in this order, and print all these texts. */
export const gives = (step, ids, ...texts) =>
  also(says(step, ...texts), (stdout) => {
    const given = [...stdout.matchAll(/- \[([^\]]+)\] /g)].map((match) => match[1]);
    return given.join() === ids.join() ? '' : `gives [${given}], not [${ids}]`;
  });

/** By decisions the MCP server has its own name and version, and tools only, while AgentsMesh offers resources too. */
const hideServer = (text) =>
  text
    .replace(/"name":(\s*)"(?:agentsmesh|oncebit)-mcp",\s*"version":\s*"[^"]*"/g, '"name":$1"<server>"')
    .replace(/("tools":\s*\{\}),\s*"resources":\s*\{\}/g, '$1');

/** Talk to the MCP server (see mcp.mjs). */
export const mcp = (requests, options = {}) => ({ mcp: requests, view: hideServer, ...options });

/** Send this text to the MCP server at once and close its input. */
export const stream = (text, options = {}) => ({ ...cli('mcp', { stdin: text }), view: hideServer, ...options });

/** Call a lessons tool in an `mcp` step; without `args` the call has no arguments at all. */
export const call = (name, args) => ({ tool: `lessons_${name}`, args });

/** The answers in the output of an `mcp` step, the greeting first; of a tool call only what the tool said. */
export const answers = (stdout) =>
  stdout.split(/\n(?=\{)/).map((text) => {
    const answer = JSON.parse(text);
    const said = answer.result?.content?.[0]?.text;
    return said === undefined ? answer : JSON.parse(said);
  });

/** An `expect` for `mcp` steps: the tools must have answered with all these texts, written here without backslashes. */
export const told = (...texts) => (stdout, status, stderr) => has(...texts)(stdout.replace(/\\+"/g, '"'), status, stderr);

export const GRAPH = '.agentsmesh/lessons/lessons.json';
export const CONFIG = '.agentsmesh/lessons/config.json';

/**
 * A graph from short rows: `id: [rule, topic, { files, commands, keywords }, more fields]`.
 * Trigger ids are readable, topics are made as needed.
 */
export function graph(rows, extra = {}) {
  const made = { version: 2, topics: {}, triggers: {}, lessons: {} };
  const kinds = { files: ['f', 'file_glob'], commands: ['c', 'command_pattern'], keywords: ['k', 'keyword'] };
  for (const [id, [rule, topic, triggers = {}, more = {}]] of Object.entries(rows)) {
    made.topics[topic] ??= { summary: `About ${topic}.` };
    const ids = [];
    for (const [kind, patterns] of Object.entries(triggers)) {
      for (const pattern of patterns) {
        const known = Object.entries(made.triggers).find(([, t]) => t.pattern === pattern && t.kind === kinds[kind][1]);
        const trigger = known?.[0] ?? `t-${kinds[kind][0]}-${Object.keys(made.triggers).length}`;
        made.triggers[trigger] = { kind: kinds[kind][1], pattern };
        ids.push(trigger);
      }
    }
    made.lessons[id] = {
      rule, topics: [topic], triggers: ids, evidence: [], status: 'active', createdAt: '2026-01-01', ...more,
    };
  }
  return { ...made, ...extra };
}

/** A view: only our program tells the new path of a renamed file (a decision). */
export const withoutNewName = (text) => text.replaceAll(/ Git shows that the file is now \\?".*?\\?"\./g, '');
