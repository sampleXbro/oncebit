// The lessons store of AgentsMesh before 0.23: a YAML index and one Markdown file per topic.
const HOME = '.agentsmesh/lessons';
export const INDEX = `${HOME}/index.yaml`;
export const topicFile = (topic) => `${HOME}/topics/${topic}.md`;

const list = (values) => (values.length ? values.map((v) => `\n        - ${JSON.stringify(v)}`).join('') : ' []');
export const cluster = (topic, { file = topicFile(topic), summary = `About ${topic}.`, files = [], commands = [], keywords = [] } = {}) =>
  `  - topic: ${topic}\n    file: ${file}\n    summary: ${summary}\n    triggers:\n      file_globs:${list(files)}\n      command_patterns:${list(commands)}\n      keywords:${list(keywords)}\n`;
export const index = (...clusters) => `version: 1\nclusters:\n${clusters.join('')}`;

/** A store from `topic: [text, cluster fields]`; a text without a heading is a list of rules. */
export const store = (topics, more = {}) => ({
  [INDEX]: index(...Object.entries(topics).map(([topic, [, fields]]) => cluster(topic, fields ?? { keywords: [topic] }))),
  ...Object.fromEntries(Object.entries(topics).map(([topic, [text]]) => [topicFile(topic), /^\ufeff?#{1,2}\s/m.test(text) ? text : `# Lessons: ${topic}\n\n## Rules\n\n${text}\n`])),
  ...more,
});

/** The store AgentsMesh itself tests with; its hash is that of the graph AgentsMesh expects for 2026-06-05. */
export const FIXTURE_HASH = '8f40a70a9e1f9ed9ca689f9d3cf5dce524c3c039';
export const FIXTURE = {
  [INDEX]: `version: 1
clusters:
  - topic: alpha-rules
    file: .agentsmesh/lessons/topics/alpha-rules.md
    summary: Alpha topic covers shared bullets across globs and commands.
    triggers:
      file_globs:
        - "src/alpha/**/*.ts"
        - "tests/alpha/**/*.test.ts"
      command_patterns:
        - "^pnpm test:alpha"
      keywords:
        - alpha
        - "alpha bug"

  - topic: beta-rules
    file: .agentsmesh/lessons/topics/beta-rules.md
    summary: Beta topic — shares one glob with alpha and adds a unique keyword.
    triggers:
      file_globs:
        - "src/alpha/**/*.ts"
        - "src/beta/**/*.ts"
      command_patterns: []
      keywords:
        - beta
`,
  [topicFile('alpha-rules')]: `# Lessons: alpha rules

## Rules (apply unconditionally)
1. Always check the alpha flag before reading the alpha buffer. (Evidence L7, L42)
2. Never call \`runAlpha\` from inside a \`withAlpha\` block — it deadlocks.
3. When the alpha config is absent, fall through to defaults rather than throwing. (Evidence: L88)
`,
  [topicFile('beta-rules')]: `# Lessons: beta rules

## Rules (apply unconditionally)

1. Beta routines must run after alpha completes. (Evidence L91)
2. Treat the beta cache as advisory — never authoritative.
`,
  [`${HOME}/journal.md`]: '# Lessons Learned\n\n- **Alpha flag read order**: check the flag first.\n',
};
