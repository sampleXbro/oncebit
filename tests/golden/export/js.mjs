// Writes js.json: what Node.js answers for the primitives in src/js.
import { createHash } from 'node:crypto';
import { cases as count, save } from './host.mjs';

let seed = 20260101;
const rand = (n) => ((seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff), (seed >>> 8) % n);
const pick = (list) => list[rand(list.length)];
const text = (alphabet, max) => Array.from({ length: rand(max + 1) }, () => pick(alphabet)).join('');
const attempt = (run) => { try { return run() ?? null; } catch (e) { return `! ${e.message}`; } };

const numbers = [0, -0, 1, -1, 0.1, 0.25, 0.35, 1.005, 2.5, -2.5, 12.5, 45.25, 99.95, 1e21, 1e20, 123456789012345680000, 1e-6, 1e-7, 1.5e-9, 5e-324, 1.7976931348623157e308, 0.000001234, 4294967296, 1 / 3, 0.49999999999999994, -0.4, -0.05, 1e300];
for (let i = 0; i < count; i++) numbers.push((rand(2_000_000) - 1_000_000) / pick([1, 3, 7, 8, 10, 16, 1000, 1e9]) * pick([1, 1, 1, 1e-8, 1e15]));

const json = ['', ' ', '{', '[', '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a":1,}', '[1,', '[1,]', '{"a" 1}', '{a:1}', '"abc', '"a\nb"', '"\\x"', '"\\é"', '"\\ł and more text behind it"', '"\\😀"', '"\\u12G4"', '"\\', '01', '-', '1.', '1e+', '.5', 'tru', 'tr1', 'tr"', 'truex', 'undefined', 'NaN', 'Infinity', '[object Object]', '{} x', '<<<<<<< HEAD\n{\n', '{\n  "v": 2,\n<<<<<<< HEAD\n  "a": 1\n}', '{\r\n"a": 1\r\n x}', '\uFEFF{}', '{"é😀": x, "aaaaaaaaaaaaaaaaaaaaaaaaaaa": 1}', '{"b":1,"10":2,"a":3,"2":4,"02":5,"4294967294":6,"4294967295":7,"b":8}', '"\\ud83d\\ude00 \\u00e9 \\u2028 \\u007f\\u0001"', '[1e400, -0, 1.0, 1E5, 123456789012345678901234567890]', '{"a":[{"b":{}},[]],"c":"\\/"}'];
const seedText = '{"id": [1, -2.5e3, true, null], "text": "a\\nb \\u0041é😀", "x": {"y": "z"}}';
for (let i = 0; i < count * 4; i++) {
  let s = [...seedText];
  for (let n = 0; n <= rand(3); n++) {
    const at = rand(s.length + 1);
    const how = rand(3);
    if (how === 0) s.splice(at, 1 + rand(3));
    else if (how === 1) s.splice(at, 0, pick([...'{}[],:"\\ 01-.eEtfnu\n\r\t😀x']));
    else s = s.slice(0, at);
  }
  json.push(s.join(''));
}

const alphabet = ['a', 'b', '1', '2', '8', '(', '(', ')', ')', '[', ']', '{', '}', '*', '+', '?', '|', '^', '$', '.', '-', ',', '\\', '\\', ':', '=', '!', '<', '>', '(?:', '(?=', '(?<=', '(?!', '(?<n>', '(?<m>', '\\k<n>', '\\1', '\\2', '\\b', '\\d', '\\w', '\\c', 'x', 'u', '\\x4', '\\u00', 'i', 's', '(?i:', '(?-', '{2}', '{1,2}', '{3,1}', '{,', '\\p{L}', '0', '_', 'z', '😀', 'k', '\\0', '\\07', '\\8', '\\n'];
const patterns = ['(?<=a)*', '(?=a)*', '^*', '\\b+', '{2}x', 'a{2,1}', '[b-a]', '[\\d-a]', '(', ')', '[', '\\', 'a**', '(?<n>a)\\k<n>', '\\k<n>', '(?<n>a)\\k', '(?<n>a)\\k<m>', '(?<n>a)(?<n>b)', '(?<n>a)|(?<n>b)', '(?:(?<n>a)|b)(?<n>c)', '(?<1a>x)', '(?<a', '(?', '(?i-s:a)', '(?-:a)', '(?ii:a)', '(?i--s:a)', '(?i)a', 'a{99999999999}', '(?<\\u0061>x)', '(?<a\\u{62}>x)', '(?<a b>x)', '(?<a\\u12>x)', '[z-\\x41]', '[a-\\b]', '(*a)', '[😀-😁]', '(?<n>a)[\\k]', '(?<é$_9>x)'];
for (let i = 0; i < count * 6; i++) patterns.push(text(alphabet, 9));
const syntax = patterns.map((p) => { try { new RegExp(p); return [p, null]; } catch (e) { return [p, e.message.replace(/^Invalid regular expression: \/[\s\S]*\/[a-z]*: /, '')]; } });

const runs = [];
const spaces = [' ', '\t', '\n', '\r\n', '\u00a0', '\u0085', '\ufeff', '\u2028', '\u200b'];
const probe = (source, flags, samples) => { for (const s of samples) runs.push([source, flags, s, [...s.matchAll(new RegExp(source, flags + 'g'))].map((m) => [...m].map((g) => g ?? null)), s.replace(new RegExp(source, flags + 'g'), '<$1|>')]); };
const words = (list, n = 12) => Array.from({ length: Math.max(4, count / 20) }, () => text(list, n));
probe('\\s+', '', words(['a', 'é', ...spaces]));
probe("'[^']*'|\"[^\"]*\"|`[^`]*`", '', words(["'", '"', '`', 'a', ' ', 'é']));
probe('\\S*[\\\\/]\\S*', '', words(['/', '\\', 'a', ' ', '.', '😀']));
probe('\\b[0-9a-f]{7,}\\b', '', words(['0', 'a', 'f', '1234567', ' ', 'g', '_', '-']));
probe('^\\s{0,3}(?:\\d+[.)]|[-*+])\\s+(.+?)\\s*$', '', words(['1.', '-', '* ', ' ', 'rule', 'x', '2)', '\t', '\n']));
probe('\\s*\\(Evidence:?\\s+([^)]+)\\)\\s*$', '', words(['(Evidence: ', '(Evidence ', 'L12', ')', ' ', 'a', '(']));
probe('^\\s*(?:"([^"]*)"|\'([^\']*)\'|(\\S+))', '', words(['"', "'", ' ', 'a', 'node', '\t']));
probe('\\s*\\bSee\\s+L\\d+(?:\\s*,\\s*L\\d+)*\\.?', '', words(['See ', 'L1', 'L23', ', ', ' ', '.', 'x', 'SeeL4']));
probe('^#{1,6}\\s', 'm', words(['#', '##', ' ', '\n', 'a', '\u2028']));
probe('^##\\s+(?:Rules|Lessons)\\b', 'i', words(['## ', 'rules', 'LESSONS', 'x', ' ', '##', '\n']));
for (const source of ['(a{0,3})b', '(a{1,3}?)(b?)', '((?:a|bc){0,2})c', '(a{2,4})a', '(b{0,2}?)c']) probe(source, '', words(['a', 'aa', 'b', 'c'], 8));
probe('([a-z0-9])([A-Z])', '', words(['a', 'B', '1', 'C', ' ']));
probe('^recalled[-\\u2010-\\u2015\\u2212]lessons', 'iu', ['recalled-lessons', 'RECALLED\u2011LESSONS x', 're\u017falled-lessons', 'recalled-le\u017f\u017fons', 'recalled_lessons']);
probe('\\s*[\\p{Cc}\\p{Zl}\\p{Zp}]+\\s*', 'u', words(['a', ...spaces, '\u0007', '\u2029']));
probe('^[\\s/\\uFF0F\\p{M}]*', 'u', words(['/', '\uff0f', ' ', '\u0301', 'a', '\u20dd'], 6));
probe('\\p{Cf}', 'u', words(['a', '\u200b', '\u00ad', '\u{e0061}', '\ufeff', '\u0301'], 6));

const pool = [...'aeuoncAEUOCN \u0301\u0308\u0327\u0323\u0302\u031b\u0345\u0316\u3099\u05b0\u05c1\u094d', ...'éÅﬁ²ｒ𝐫ⓡℌ㎈㏑①½ﷺ가각각한ガﾞが', '\u212b', '\u1e9b', '\u0958', '\u{1d15e}', '\u{2f800}', '\u{1109a}', '\u0f71', '\u0f72', '\u0f74', '\u0fb2', '\u0334', '\u20d2', '\u302a', '\ufdfa', '\u{1d1c0}'];
const unicode = Array.from({ length: count * 3 }, () => text(pool, 7)).map((s) => [s, s.normalize('NFC'), s.normalize('NFKD')]);

const strings = ['', 'abc', '😀a😀', 'é\u0301x', '\u{ffff}\u{10000}', ' \ufeff a \u0085 '].concat(words([...'ab ', '😀', 'é', '\uffee', '\u{10000}', 'Σ', 'İ', 'ß', 'ǅ', '\u0085', '\ufeff'], 8));
const texts = strings.map((s) => [s, s.length, s.slice(1, 3).toWellFormed(), s.slice(2).toWellFormed(), s.trim(), s.toLowerCase(), s.replace(/\s+/g, ' '), JSON.stringify(s)]);

const dates = ['2026-01-01', '2026-02-30', '2026-13-01', '2024-02-29T23:59:59.999Z', '2026-12-23T10:20:30Z', '2026-12-23T10:20:30.5Z', '2026-12-23T10:20:30.123456Z', '2026-12-23T10:20Z', '2026-12-23T24:00:00Z', '2026-12-23T25:00:00Z', '2026-12-23T10:20:30+02:00', '2026-12-23T10:20:30-05:30', '2026-12-23T10:20:30+0200', '2026-12-23T10:20:30.250-0530', '2026-12-23T10:20Z+02:00', '2026-12-23T10:20:30+24:00', '2026-12-23T10:20:30+02:60', '2026-12-23T10:20:30+2:00', '2026-12-23T10:20:30+', '1969-12-31T23:59:59.001Z', '0001-01-01T00:00:00Z', '', 'nope'].map((s) => { const t = Date.parse(s); return [s, Number.isNaN(t) ? null : t, Number.isNaN(t) ? null : new Date(t).toISOString()]; });

save({
  node: process.version,
  numbers: numbers.map((x) => [x, String(x), Math.abs(x) < 1e21 ? x.toFixed(1) : null, Math.abs(x) < 1e21 ? x.toFixed(2) : null, Math.round(x) + 0]),
  json: json.map((s) => [s, attempt(() => JSON.stringify(JSON.parse(s)).toWellFormed()), attempt(() => JSON.stringify(JSON.parse(s), null, 2).toWellFormed())]),
  syntax, runs, unicode, texts, dates,
  sorted: [strings, [...strings].sort()],
  sha1: ['', 'abc', 'command_pattern|\\bgit commit\\b', 'é😀'.repeat(20)].map((s) => [s, createHash('sha1').update(s).digest('hex')]),
});
