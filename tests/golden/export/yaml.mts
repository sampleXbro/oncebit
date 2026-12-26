// Writes yaml.json: what the `yaml` package of AgentsMesh reads from many texts.
import { cases, random, save } from './host.mjs';
import { yamlDocs } from './yaml/docs.mjs';
import { YAML } from './yaml/package.mjs';
import { refused, texts } from './yaml/texts.mjs';

/** JSON text that also tells apart what JSON cannot: -0, NaN and the infinities. */
const show = (v: unknown): string => {
  if (typeof v === 'number') return Object.is(v, -0) ? '-0' : String(v);
  if (Array.isArray(v)) return `[${v.map(show).join(',')}]`;
  if (v === null || typeof v !== 'object') return JSON.stringify(v);
  return `{${Object.entries(v).map(([key, item]) => `${JSON.stringify(key)}:${show(item)}`).join(',')}}`;
};

/** Whether a text uses something that the Rust reader refuses on purpose. */
const isRefused = (text: string, value: unknown): boolean => {
  const doc = YAML.parseDocument(text, { logLevel: 'error' });
  let found = doc.directives.yaml.version === '1.1';
  YAML.visit(doc, {
    Pair: (_: unknown, { key }: { key: unknown }) => {
      const node = YAML.isAlias(key) ? key.resolve(doc) : key;
      found ||= YAML.isCollection(node);
    },
    Scalar: (_: unknown, node: { tag?: string }) => {
      found ||= /^tag:yaml\.org,2002:(binary|merge|timestamp)$/.test(node.tag ?? '');
    },
    Map: (_: unknown, node: { tag?: string }) => { found ||= node.tag === 'tag:yaml.org,2002:set'; },
    Seq: (_: unknown, node: { tag?: string }) => { found ||= /^tag:yaml\.org,2002:(omap|pairs)$/.test(node.tag ?? ''); },
  });
  if (found) return true;
  try {
    return !show(value).isWellFormed() || /\\ud[89a-f]/i.test(show(value).replaceAll('\\\\', ''));
  } catch {
    return true; // a value that contains itself
  }
};

/** [text, value], [text, null, message], or [text] for a text that is refused on purpose. */
const read = (text: string): (string | null)[] => {
  try {
    const value = YAML.parse(text, { logLevel: 'error' });
    return isRefused(text, value) ? [text] : [text, show(value)];
  } catch (error) {
    return [text, null, (error as Error).message];
  }
};
/**
 * The same without the lines of text in the message: the package shows too many of them sometimes.
 * No message at all when it holds half of a character, or when an exception hides the first error.
 */
const readBriefly = (text: string): (string | null)[] => {
  const [, value, message] = read(text);
  if (message === undefined) return read(text);
  const isClear = message!.isWellFormed() && !/^Invalid code point \d+$/.test(message!);
  return [text, value!, isClear ? message!.split(':\n\n')[0]! : null];
};

const { whole, damaged, rows, loose } = yamlDocs(random(Number(process.env.SEED ?? 1)));
const kinds = [whole, whole, damaged, rows, loose];

save({
  texts: texts.map(read),
  refused: refused.map(read),
  random: Array.from({ length: cases }, (_, i) => readBriefly(kinds[i % kinds.length]!())),
});
