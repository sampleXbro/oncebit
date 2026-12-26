// Settings files with and without the hooks feature, and the git files of a project.

/** agentsmesh.yaml and agentsmesh.local.yaml. */
export const features = [
  [null, null], ['', null], ['# none\n', null], ['version: 1\n', null], ['features:\n  - rules\n  - mcp\n', null], ['features: [rules, hooks]\n', null], ['features: []\n', null], ['features:\n', null], ['features: rules\n', null], ['features: {hooks: true}\n', null],
  ['features: [rules, "hooks", 1, null]\n', null], ['features: [Hooks, "hooks "]\n', null], ['features: [[hooks]]\n', null], ['- hooks\n', null], ['hooks\n', null], ['features: [unclosed\n', null], ['a: 1\na: 2\nfeatures: [x]\n', null], ['features: &f [rules]\nx: *f\n', null], ['f: &f [rules]\nfeatures: *f\n', null], ['f: *f\nfeatures: [x]\n', null],
  ['\ufefffeatures: [rules]\n', null], ['features: [rules]\r\n', null], ['%YAML 1.2\n---\nfeatures: [rules]\n...\n', null],
  ['features: [rules, hooks]\n', 'features:\n  - rules\n'], ['features: [rules]\n', 'features: [hooks]\n'], ['features: [rules]\n', 'features: []\n'], ['features: [rules]\n', 'features:\n'], ['features: [rules]\n', 'features: hooks\n'], ['features: [rules]\n', 'targets: [cursor]\n'], ['features: [rules]\n', 'features: [unclosed\n'],
  ['features: [rules]\n', '- hooks\n'], ['features: [rules]\n', ''], ['version: 1\n', 'features: [rules]\n'], ['', 'features: [rules]\n'], [null, 'features: [rules]\n'], ['features: [unclosed\n', 'features: [rules]\n'], ['features: hooks\n', 'features: [rules]\n'],
];

const LOG = '.agentsmesh/lessons/recall-log.jsonl';
const GRAPH = 'lessons.json merge=x';

/** The text of .gitignore and the lines to add. */
export const ignores = [
  ...[null, '', '\n', 'dist', 'dist\n', '\ufeffdist\r\n*.log\r', 'a\rb\r\nc', `${LOG}\n`, `  ${LOG}\t\r\n`, `# ${LOG}\n`, `!${LOG}\n`, `/${LOG}\n`, `${LOG}/\n`, `${LOG} # c\n`, '.agentsmesh\n', '.agentsmesh/', '.agentsmesh/**', '.agentsmesh/**/\n', '.agentsmesh/*\n', '/.agentsmesh/\n', 'agentsmesh\n', '.agents\n', '.agentsmesh/lessons\n', '.agentsmesh/lessons/**\n', '*.jsonl\n', '**\n'].map((text) => [text, [LOG]]),
  ['', [LOG, LOG, 'x/']], ['x\n', ['x/', 'x', 'x/y/', '/x', '/x/y', 'x//y', '//x', '', '/', ' x', 'x ']], ['/\n/x\n//\n', ['/x/y', '/y', '//y', '/x']], ['a/b\n', ['a/b/', 'a/b/c/d', 'a/bc', 'a']], ['a//\n', ['a//b', 'a/b']], ['a', []], ['a\n\n\n', ['b\nc', 'd']], ['a\n', ['é/b', 'É/b']],
];
/** The same for .gitattributes. */
export const attributes = [
  ...[null, '', '\n', '*.png binary', '*.png binary\n', '\ufeff*.png binary\r\n', `${GRAPH}\n`, `  ${GRAPH}\t\r\n`, `# ${GRAPH}\n`, `${GRAPH} -text\n`, `/${GRAPH}\n`, 'lessons.json\n'].map((text) => [text, [GRAPH]]),
  ['a\n', [' a ', 'a', '\ta', 'b ', 'a/b', '']], ['a/**\n', ['a/b']], ['a', []], ['# a\n', ['# a']],
];

const names = ['a', 'b', '.x', 'a b', 'é', '*', '**', ''];
/** Random lines and random entries that share names with them. */
export function gitFiles({ int, pick }) {
  const path = () => Array.from({ length: 1 + int(4) }, () => pick(names)).join('/') + pick(['', '', '/', '/**']);
  const line = () => pick(['', '', '', ' ', '\t', '#', '!', '/', '\u00a0']) + path() + pick(['', '', '', ' ', '\r']);
  const text = () => pick(['', '', '', '\ufeff']) + Array.from({ length: int(6) }, line).join('\n') + pick(['', '\n', '\n', '\n\n', '\r\n']);
  return () => [int(12) === 0 ? null : text(), Array.from({ length: 1 + int(4) }, path)];
}
