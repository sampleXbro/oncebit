// Makes random YAML texts: well-formed ones in many styles, damaged ones, and loose pieces.
const words = ['a', 'b', 'c', 'key', 'b c', 'x-y', 'a:b', 'a#b', '-x', '?y', ':z', 'http://x.y/z?q=1', 'é', '😀 z', '<<', 'yes', 'a, b', 'x}', "it's"];
const typed = ['1', '-1', '+12', '007', '-0', '0x1F', '0o17', '0o8', '0x', '1.5', '.5', '5.', '1e3', '-1.5E-7', '1e', '1.10', '12e03', '1_000', '9007199254740993',
  '0x1ffffffffffffff8', 'true', 'False', 'TRUE', 'tRue', 'null', 'Null', '~', '.inf', '-.INF', '+.inf', '.nan', '+.nan', '1.2.3', '2026-01-01', '12:30'];
const escapes = ['\\n', '\\t', '\\"', '\\\\', '\\/', '\\ ', '\\x41', '\\u00e9', '\\U0001F600', '\\ud83d\\ude00', '\\N', '\\_', '\\L', '\\P', '\\e', '\\0', '\\a', '\\v'];
const badScalars = ['@at', '`tick', '%p', ', x', '| x', '"open', "'open", '"\\q"', '"\\x4"', '"\\ud83d"', '"\\U00110000"', 'a: b', '*none', '& x', '!', '] x', '} x', '"a" b'];
const tokens = ['a', 'b', '1', ' ', ' ', '  ', '\n', '\n', '\n  ', '\n ', ': ', ':', '- ', '-', '? ', '?', '[', ']', '{', '}', ',', ', ', '#', ' # c', "'", '"', '\\', '|', '>', '|-', '>+', '|2',
  '&x ', '*x', '!!str ', '!!int ', '!!null ', '! ', '!t ', '!<!u> ', '%', '@', '`', '---', '...', '\n---\n', '\n...\n', '\t', '\r\n', '\r', 'null', '~', 'true', '.5', '0x1F', '\\n', '\\x41', '<<', 'é', '😀', '\ufeff'];

/** Breaks a text in a few places. */
export const damage = ({ int, pick }, whole) => {
  let doc = whole;
  for (let n = 1 + int(3); n > 0; n--) {
    const at = int(doc.length + 1);
    const lines = doc.split('\n');
    const row = int(lines.length);
    const edit = int(7);
    if (edit < 2) doc = doc.slice(0, at) + pick(tokens) + doc.slice(at + int(2));
    else if (edit === 2) doc = doc.slice(0, at) + doc.slice(at + 1 + int(3));
    else {
      if (edit === 3) lines.splice(row, 1);
      else if (edit === 4) lines.splice(row, 0, lines[int(lines.length)]);
      else if (edit === 5) lines[row] = ` ${lines[row]}`;
      else lines[row] = lines[row].replace(/^ /, '');
      doc = lines.join('\n');
    }
  }
  return doc.toWellFormed();
};

export function yamlDocs(random) {
  const { int, pick, text } = random;
  const some = (n) => int(n) === 0;
  const pad = (n) => ' '.repeat(n);
  const quoted = (indent) => {
    const parts = Array.from({ length: 1 + int(4) }, () => pick(['a', 'b c', ' ', '  ', "''", '#', ': ', 'é', `\n${pad(indent + int(3))}`, ` \n\n${pad(indent)}`]));
    if (some(2)) return `'${parts.join('')}'`;
    const all = parts.map((part) => (some(2) ? pick(escapes) : part));
    return `"${all.join('')}${some(8) ? `\\\n${pad(indent)}x` : ''}"`;
  };
  const scalar = (indent) => {
    const kind = int(some(3) ? 12 : 10);
    if (kind < 5) return pick(words);
    if (kind < 8) return pick(typed);
    if (kind < 10) return quoted(indent);
    return kind < 11 ? `${pick(words)}\n${pad(indent + int(2))}${pick(words)}` : pick(some(3) ? badScalars : typed);
  };
  const props = () => (some(9) ? pick(['&x ', '&y ', '!!str ', '!!int ', '!t ', '! ', '&x !!str ', '!!map ', '!!seq ', '!!float ', '!!null ', '!!bool ', '!<tag:yaml.org,2002:str> ']) : '');
  const gap = (indent) => (some(4) ? pick([' ', '\n', ' # c\n', '\n\n']) + pad(some(12) ? int(3) : indent + int(3)) : '');
  const flow = (depth, indent) => {
    const isMap = some(2);
    const items = Array.from({ length: int(4) }, () => {
      const value = props() + (depth > 0 && some(3) ? flow(depth - 1, indent) : some(20) ? pick(['*x', '*y']) : scalar(indent).replace(/[\n,[\]{}]/g, '_'));
      const key = pick(['a', 'b', 'c', '1', '"q"', "'s'", '? a', '&x k', '']);
      const pair = `${key}${pick([': ', ': ', ':', ' : '])}${value}`;
      return `${gap(indent)}${isMap ? pick([pair, pair, pair, key]) : pick([value, value, value, pair])}${gap(indent)}`;
    });
    const body = items.join(',') + (some(5) && items.length > 0 ? ',' : '') + gap(indent);
    return isMap ? `{${body}}` : `[${body}]`;
  };
  const block = (indent) => {
    const header = pick(['|', '>', '|', '>']) + pick(['', '', '', '-', '+', '2', '2-', '+1', '-2']) + (some(30) ? '#c' : pick(['', '', '', ' ', ' # c']));
    const lines = Array.from({ length: int(6) }, () => pick(['', '', pad(indent), pad(indent + 1), pad(indent) + pick(words), pad(indent) + pick(words), pad(indent + 1 + int(2)) + 'deep', `${pad(indent)}\ttab`]));
    return `${header}\n${lines.join('\n')}`;
  };
  const comment = (indent) => (some(8) ? `${pad(some(2) ? indent : int(5))}# note${pick(['', ' x: 1'])}\n` : some(10) ? '\n' : '');
  const tail = () => pick(['', '', '', '', ' ', ' # c', '\t', '\t# c', ' #']);
  // The text of a value after its key or dash, always up to the end of its last line.
  const value = (depth, indent, afterKey) => {
    const kind = depth > 0 ? int(10) : 4 + int(6);
    if (kind < 4) {
      const lead = `${pick(['', '', '', ' &x', ' !!map', ' !!seq', ' # c'])}\n`;
      if (kind < 2) return lead + mapping(depth - 1, indent + 1 + int(3));
      return lead + list(depth - 1, afterKey && some(2) ? indent : indent + 1 + int(3));
    }
    if (kind === 4) return `${pick(['', '', ' ', ' # c'])}\n`;
    if (kind === 5) return ` ${props()}${flow(2, indent + 1)}${tail()}\n`;
    if (kind === 6) return ` ${props()}${block(indent + 1 + int(2))}\n`;
    return ` ${some(30) ? pick(['*x', '*y']) : props() + scalar(indent + 1)}${tail()}\n`;
  };
  const mapping = (depth, indent, first = pad(indent)) => {
    let out = '';
    const count = 1 + int(4);
    for (let i = 0; i < count; i++) {
      const mark = some(8) ? '' : i;
      const name = some(8) ? scalar(0).replace(/\n/g, ' ') : pick([`a${mark}`, `b${mark}`, `c d${mark}`, `1${mark}`, `"q${mark}"`, `'s${mark}'`]);
      const lead = i === 0 ? first : comment(indent) + pad(some(40) ? indent + 1 : indent);
      const space = pick(['', '', '', '', '', ' ']);
      if (some(15)) out += `${lead}? ${name}\n${some(3) ? '' : `${pad(indent)}:${value(depth, indent, true)}`}`;
      else out += `${lead}${props()}${name}${space}:${value(depth, indent, true)}`;
    }
    return out;
  };
  const list = (depth, indent, first = pad(indent)) => {
    let out = '';
    const count = 1 + int(4);
    for (let i = 0; i < count; i++) {
      const lead = `${i === 0 ? first : comment(indent) + pad(some(40) ? indent + 1 : indent)}-`;
      const step = 1 + int(3);
      if (depth > 0 && some(3)) out += mapping(depth - 1, indent + 1 + step, lead + pad(step));
      else if (depth > 0 && some(6)) out += list(depth - 1, indent + 1 + step, lead + pad(step));
      else out += lead + value(depth, indent, false);
    }
    return out;
  };
  const whole = () => {
    const kind = int(12);
    const body = kind < 6 ? mapping(1 + int(2), some(9) ? 2 : 0) : kind < 9 ? list(1 + int(2), 0) : kind < 10 ? `${flow(2, 0)}\n` : kind < 11 ? `${scalar(0)}\n` : `${block(int(3))}\n`;
    const head = pick(['', '', '', '', '', '', '# top\n', '\n', '---\n', '--- # c\n', '%YAML 1.2\n---\n', '%TAG ! tag:x,\n---\n', some(3) ? '--- ' : '', '  \n']);
    const end = pick(['', '', '', '', '', '', '...\n', '# end\n', some(3) ? '---\n' : '', '  \n', '\n\n']);
    const all = head + body + end;
    const cut = some(6) ? all.replace(/\n$/, '') : all;
    const lines = some(9) ? cut.replace(/\n/g, '\r\n') : cut;
    return some(40) ? `\ufeff${lines}` : lines;
  };
  const damaged = () => damage(random, whole());
  const rows = () =>
    Array.from({ length: 1 + int(6) }, () => pad(int(5)) + pick(['- ', '- - ', '? ', ': ', 'a: ', 'b: ', '"q": ', '- a: ', '', '', '# ', '&x ', '!!str ', '}', ']']) + pick(['', '', 'v', '1', '|', '>-', '[a,', '{b: ', '"x', "'y'", '*x', '# c', '- z', 'k: v', '&y', '[]', '\t'])).join('\n') + (some(3) ? '' : '\n');
  return { whole, damaged, rows, loose: () => text(tokens, 14) };
}
