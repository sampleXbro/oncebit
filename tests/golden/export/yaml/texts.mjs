// YAML texts made by hand: all types and styles, all messages, limits and odd forms.
const long = 'x'.repeat(70);
const list = (count, line) => Array.from({ length: count }, (_, i) => line(i)).join('');

const types = [
  '~\nnull\n', '[null, Null, NULL, nULL, ~, "~", , ]', '[~, null, Null, NULL, nULL, "null", \'\', ""]', '[true, True, TRUE, tRue, false, False, FALSE, yes, no, on, off]',
  '[0, -0, +0, 1, -1, +12, 007, 1_000, 12345678901234567890, 9007199254740993, 1a, -, +]',
  '[0o17, 0o, 0o8, -0o7, 0x1F, 0xff, 0x, 0xg, +0x1, 0X1F, 0o777777777777777777777777, 0xffffffffffffffffffff, 0x20000000000001, 0x20000000000003, 0x1ffffffffffffff8]',
  '[1.5, .5, 5., -.5, +1.25, ., 1.2.3, 1.10, 1e3, 1E-3, 1.e2, .5e1, 1e, e1, 1e+, -1.5E+10, 1e400, 1e-400, 12e03, 0.1, 1.7976931348623157e308]',
  '[.inf, .Inf, .INF, -.inf, +.inf, .iNf, .nan, .NaN, .NAN, -.nan, .Nan, inf, nan]', '[2026-01-01, 12:30, 1:2, 0.0, -0.0, 0e5]',
  '!!str 1', '!!str', '!!int 12', '!!int "12"', '!!int x', '!!float 1.5', '!!float 3', '!!float .nan', '!!bool true', '!!bool "TRUE"', '!!bool yes', '!!null null', '!!null x', '!!null', '!!int 0x10',
  '! 12', '! ""', '!foo 12', '!<!foo> 12', '!<tag:yaml.org,2002:int> 12', '!<> 12', '!!map x', '!!seq x', '!!set x', '!!omap x', '!!foo x', '!!map {a: 1}', '!!seq [1]', '!!seq {a: 1}', '!!set [a]', '!!omap {a: 1}',
  '!!binary [a]', '!!timestamp {a: 1}', '!t {a: 1}', '! [1]', '!!str [1]', '!!i%6et 12', '!%C3%A9 1', '%TAG !e! tag:yaml.org,2002:\n---\n!e!int 12', '%TAG !! tag:mine,\n---\n!!int 12', '%TAG ! tag:yaml.org,2002:\n---\n!int 12',
  '%TAG !e! tag:x,\n%TAG !e! tag:yaml.org,2002:\n---\n!e!int 12',
];

const flowText = [
  'plain', 'a b  c', 'a\nb', 'a\n\nb', 'a  \n  \t\n\n  b  \nc', 'a # c', 'a#b', 'a:b', 'http://x.y/z?a=b#c', 'a\rb', 'a\r\nb\r\n\r\nc', '-a', '?a', ':a', '- ', '-', '?', ':', '--- a', '---a', '....', '... a', 'é😀', '\u00a0a\u00a0', 'a\u0085b', '\u2028',
  "''", "'a'", "'it''s'", "''''", "'a\n b'", "'a\n\n b'", "' a  \n  \n b '", "'\n'", "'\n\n'", "'a \r\n b'", "'\\n'", "'a' # c", "'it''", "'a\tb'",
  '""', '"a"', '"\\0\\a\\b\\t\\n\\v\\f\\r\\e\\"\\/\\\\\\N\\_\\L\\P\\ \\\t"', '"\\x41\\u00e9\\u20AC\\U0001F600\\ud83d\\ude00\\U0000d83d\\ude00\\uffff"', '"a\n b"', '"a\n\n\n b"', '"a  \n\t b"', '" a "', '"a \\\n   b"', '"a\\\r\n\t b"', '"a\\\n\n b"',
  '"\n"', '"\n\n"', '"a\r\n\r\n b"', '"a \r b"', '"\t"', '"a\\\\"', '"a\\""', '"a \\n \n b"', '"a\\ \n b"',
  '- "a\n  b"\n- \'c\n\n  d\'\n- e\n  f\n', 'a: "b\n  c" # d\n', '"a b": 1\n\'c d\' : 2\n"e":f\n', '"e": f\n"g":\n  h\n',
];

const blockText = [
  '|\n a\n b\n', '>\n a\n b\n', '|\n  a\n   b\n\n  c\n', '>\n  a\n  b\n\n  c\n   d\n\n   e\n  f\n', '>\n a\n\n\n b\n', '>\n a\n  b\n c\n', '>\n a\n \tb\n c\n', '>\n\n a\n', '|\n\n\n a\n', '>\n a\n\n  b\n\n c\n', '>\n a\n  \n b\n',
  '|-\n a\n\n', '|+\n a\n\n', '|\n a\n\n', '>-\n a\n b\n\n', '>+\n a\n b\n\n', '|+\n\n', '|+\n', '|\n\n', '|', '>', '|+', '|-', '|+\n\n\n\n', '|\n a', '|-\n a', '|+\n a', '|+\n a\n  \n', '|+\n a\n   \n\n', '|-\n   \n', '|\n   \n  a\n',
  '|2\n  a\n   b\n', '|2\n   a\n  b\n', '|1-\n  a\n', '|-1\n  a\n', '>2+\n   a\n   b\n\n', '|9\n         a\n', '|2\n    \n  a\n', '| # c\n a\n', '|   \n a\n', '|\r\n a\r\n b\r\n\r\n', '>\r\n a\r\n b\r\n\r\n c\r\n', '|+\r\n a\r\n\r\n',
  'a: |\n b\nc: d\n', 'a: |\n  b\n\nc: d\n', 'a: |\n\n  b\n c\n', 'a: |2\n   b\n  c\nd: e\n', '- |\n a\n- >\n b\n c\n- |2\n   d\n', '- a: |\n   b\n  c: >-\n   d\n', '- - |1\n    a\n', 'a:\n  - |\n   b\n  - c\n', 'a: |\n  b\n # c\nd: e\n', 'a: |\n  b\n   # c\nd: e\n',
  'a: |\n  ---\n  ...\n', '--- |\na\nb\n', '--- |\na\n---\n', '--- >\na\n...\n', 'a: |\n  \tb\n', 'a: >\n  b\n  \tc\n  d\n', '? |\n a\n: b\n', '? >-\n a\n b\n: |-\n c\n', '&a |\n b\n', '!!str |\n 1\n', '!!int |\n 1\n', '!foo >\n a\n', 'a: | \n', 'a: |\nb: c\n', 'a: |\n   \nb: c\n',
];

const collections = [
  'a: 1\n', 'a: 1\nb: 2\n', 'a:\n  b: 1\n', 'a:\n b:\n  c: 1\n d: 2\n', 'a :\t1\n', 'a:\nb:\n', 'a:\n\nb: 1\n', 'a:\n- 1\n- 2\nb: 3\n', 'a:\n  - 1\n  - 2\nb: 3\n', '- 1\n- 2\n', '- a: 1\n  b: 2\n- c: 3\n', '-   a: 1\n    b: 2\n', '-\ta: 1\n', '- - 1\n  - 2\n- - 3\n',
  '-\n  a: 1\n-\n  - 2\n', '- \n- a\n-\n', '- a\n # c\n- b\n', '# c\n- a # d\n# e\n\n- b\n', 'a: 1 # c\n# d\nb: 2\n  # e\n', 'a:\n  # c\n  b: 1\n # d\n  c: 2\n', 'a: # c\n  - 1\n  # d\n  - 2\n', '  a: 1\n  b: 2\n', '\n\n  - a\n  - b\n\n',
  '? a\n: b\n', '? a\n', '? a\n? b\n: c\n', '?\n: b\n', ': b\n', '? a: 1\n: b\n', '? - a\n: b\n', '? [a]\n: b\n', '? a\n:\n  - b\n', '? a\n: - b\n  - c\n', '? a\n: b: c\n  d: e\n', '? a # c\n# d\n: b\n', '? ? a\n: b\n', 'a: 1\n? b\n: 2\nc: 3\n', '? a\nb: 1\n', '? "a\n  b"\n: 1\n', '? a\n  b\n: 1\n',
  '{}', '[]', '{a: 1, b: 2}', '{a, b: , c:}', '{"a":1, \'b\':2, c: 3}', '{a: {b: [1, {c: d}]}, e: []}', '[1, [2, 3], {a: b}]', '[a: 1, b: 2]', '[a: , b]', '[? a : 1, ? b, ?]', '{? a : 1, ? b, ?}', '[a, b, ]', '{a: 1, }', '{\n  a: 1,\n  b: [\n    2,\n    3\n  ]\n}\n', '[\n# c\na, # d\nb\n# e\n]\n', '[a\n b, c]',
  '{a\n b: c}', '{a:\n b}', '{a\n : b}', '[ "a" , \'b\' ]', '["a":1]', '["a" : 1, [b]: 2]', '{a: b:c, d:e: f}', '[a:b, a:]', '{:a: b}', '[:a]', '{a::b}', '[-a, - ]', 'a: [1,\n  2]\nb: {c: d,\n  e: f}\n', 'a: [\n]\n', 'a: {\n}\nb: 1\n', '- [a,\n  b]\n- {c: d}\n', '[a, b]: c\n', '{a: b}: c\n', '[a]: b\n? c\n',
  '{1: a, "1": b}', '{1: a, 1.0: b}', '{0: a, -0.5: b}', '1: a\n0x2: b\n.inf: c\n-.inf: d\n.nan: e\ntrue: f\nnull: g\n1.50: h\n', '{.nan: 1, .nan: 2}', '{~: 1, "": 2}', '{true: 1, "true": 2}', '2: b\n1: a\nz: c\n0: d\n', '{__proto__: 1, constructor: 2, toString: 3}', '{"a": 1, b: 2, "b ": 3}',
  '{a: *x}: 1\n', '<<: {a: 1}\nb: 2\n', '<<: 1\n', '"a\\nb": 1\n', `a: ${long}\n${long}: b\n`, `{"${long}${long}": 1}`, `? ${'k'.repeat(1100)}\n: v\n`, `[? ${'k'.repeat(1100)} : v]`, `${'é'.repeat(1000)}: v\n`, `${'k'.repeat(1024)}: v\n`, `[${'k'.repeat(1024)}: v]\n`,
];

const anchors = [
  '&a 1', '&a', '- &a 1\n- *a\n', '- &a [1, {b: c}]\n- *a\n- *a\n', 'a: &x\n  b: 1\nc: *x\n', '- &a 1\n- &a 2\n- *a\n', '- &a\n- *a\n', '&a a: 1\nb: *a\n', '&m\na: 1\n', '- &a !!str 1\n- !!str &b 2\n- *a\n- *b\n', '{a: &x 1, b: *x , c: *x}', '[&x a, *x ]', '? &x a\n: 1\n*x : 2\n', '{&x a: 1, *x : 2}', '{*x : 1, a: &x 2}',
  '- &a a\n- &b [*a, *a]\n- &c [*b, *b]\n- *c\n', `- &a x\n${list(98, () => '- *a\n')}`, `- &a x\n${list(99, () => '- *a\n')}`, `- &a x\n${list(100, () => '- *a\n')}`, `- &a [x]\n${list(100, () => '- *a\n')}`, `- &a []\n${list(150, () => '- *a\n')}`, `- &a {}\n${list(150, () => '- *a\n')}`, `- &a {b: }\n${list(100, () => '- *a\n')}`,
  `- &a x\n- &b [${'*a,'.repeat(9)}]\n- &c [${'*b,'.repeat(9)}]\n- &d [${'*c,'.repeat(9)}]\n- [${'*d,'.repeat(9)}]\n`, `- &a x\n- &b [${'*a,'.repeat(9)}]\n- [${'*b,'.repeat(9)}]\n`, `- &a x\n- &b [${'*a,'.repeat(9)}]\n- [${'*b,'.repeat(10)}]\n`,
  '*a', '- *a\n- &a 1\n', '[*a, &a 1]', 'a: *b\n', '&a b: *c\n', '- &a: 1\n', '- &a:b 1\n- *a:b\n', '- &a-b_é 1\n- *a-b_é\n', '&a [1]', '--- &a\nb: 1\n', '--- !!map\na: 1\n', '--- !!map # c\na: 1\n', '- !!map\n  a: 1\n', '- &x\n  - a\n', '- &x !!seq\n  - a\n',
];

const documents = [
  '', ' ', '\n', '# c', '# c\n', '\t\n', '\t# c\n', '---', '---\n', '---\n---\n', '--- # c\n', '---\n# c\n', '...', '...\n', 'a\n...\n', 'a\n... # c\n', 'a\n...\n# c\n', 'a\n---\n', 'a\n---\nb\n', 'a\n--- b', '--- a\n--- b\n', '---\na: 1\n...\n---\nb: 2\n', '---\n\n---\na\n', '\ufeff', '\ufeffa: 1\n', '\ufeff- a\n', '\ufeff  - a\n', '\ufeff---\n- a\n', '\ufeff# c\na: 1\n', 'a\ufeffb', 'a: 1\n\ufeffb: 2\n',
  '%YAML 1.2\n---\na: 1\n', '%YAML 1.3\n---\na\n', '%YAML 1.2 # c\n---\na\n', '%YAML 1.2\t \n--- a\n', '%FOO bar\n---\na\n', '%YAML 1.2\n%TAG ! x\n# c\n\n---\na\n', '%YAML 1.2\n', '%YAML 1.2\na\n', '%YAML\n---\n', '%YAML 1.2 1.2\n---\n', '%YAML 2\n---\n', '%YAML x\n---\n', '%TAG !\n---\n', '%TAG ! a b\n---\n', 'a\n...\n%YAML 1.2\n---\nb\n', 'a\n...\n%YAML 1.2\n', 'a\n...\n%YAML x\n', 'a\n...\n%YAML x\n---\nb\n', 'a\n%YAML 1.2\n', 'a: 1\n%b: 2\n',
  'a: 1\r\nb:\r\n  - c\r\n  - "d\r\n    e"\r\n', 'a: 1\rb: 2\r', '- a\n-\r\n- b', 'a: 1\n\t\nb: 2\n', 'a: 1\n  \t\nb: 2\n', 'a:\t\n  b: 1\n', 'a: \tb\n', 'a:\n  b:\t1\t\n', '-\t1\n', '- \t- 1\n', '{\ta: 1,\n\tb: 2 }\n', 'a: {\n\tb: 1\n  }\n', '--- \t{a: 1}\n', '\t{a: 1}\n', '\t[a]\n',
];

const faults = [
  '\ta: 1\n', 'a:\n\tb: 1\n', 'a:\n\t- b\n', '- a\n\t- b\n', '- \n\t- b\n', '\t- a\n', '\ta\n', 'a: 1\n b: 2\n', 'a: 1\n  b: 2\n', '  a: 1\n b: 2\n', '- a\n  - b\n', ' - a\n- b\n', '- a\n- b\n - c\n', '- a\nb: 1\n', 'a: 1\n- b\n', 'a:\n  - b\n c: 1\n', '- a: 1\n c: 2\n', '- a: 1\n   c: 2\n', 'a\nb: 1\n', 'a: b: c\n', 'a: b: c: d\n', 'a: - b\n', 'a: "b" c\n', 'a: "b" "c"\n', "'a' b\n", '"a"b: 1\n', '[a] b\n', '[a] [b]\n', '{a: 1} b: 2\n', 'a: [b] c\n', 'a: [b]c\n',
  '"a', "'a", '"', "'", 'a: "b\nc: d\n', 'a: "b\nc"\n', "a:\n  'b\n c'\n", '"a\n---\nb"', '"\\q"', '"\\x4"', '"\\xg0"', '"\\u12"', '"\\U0011"', '"\\é"', '"\\', '"a\\"', 'a: "\\U00110000"\n', '- a: "\\UFFFFFFFF"\n', '["\\U00110000"]', '"\\U00110000"',
  '[a', '[a, b\n', '{a: 1', '{a: 1\n', '[', '{', '[[a]', 'a: [b\n', 'a: [b\nc: d\n', 'a: {b: c\n', 'a: [b}\n', '[a}', '{a]', ']', '}', 'a: ]\n', 'a ]\n', 'a: }\nb: 1\n', '[a, , b]', '[,]', '[, a]', '{, a}', '{a: 1,, b: 2}', '[a b: c d, "e" "f"]', '["a" "b"]', '["a" b]', '{"a" "b"}', '{"a" b}', '{a: "b" c: d}', '{a: b c: d}', '{a: 1 b}', '[a: b: c]', '{a: b: c}', '{"a":b, "c" :d}', '{a :b}', '["a" :b]',
  '[- a]', '[- a, b]', '[a: - b]', '{- a}', '{a: - b}', '[\n- a\n]', 'a: [\n- b\n]\n', '["a"\n: b]', '[a\n: b]', '[a\n b: c]', '["a\n b": c]', '[[a,\n b]: c]', '[ # c\n]', '[#c\n]', '[a#c\n]', '[a, #c\n b]', '[a,#c\n b]', '{a: 1}#c', '"a"#c', "a: 'b'#c\n", '- [a]#c\n', '|#c\n a\n', '*a#c', '- &a#c 1\n',
  '| a\n b\n', '|a\n b\n', '|0\n a\n', '|12\n a\n', '|+-\n a\n', '|1 2\n a\n', '|\n   \n  a\n', 'a: |\n   \n  b\n', 'a: |3\n  b\n', '|2\n a\n', '- |\n a\nb\n', 'a: |\nb\n', 'a: |\n  b\n c: d\n', '|\n  a\n b\n', '|\n  a\n\tb\n', '|\n  a\n \tb\n', 'a: |\n  b\n\t\nc: d\n', 'a: |\n  b\n \tc\n',
  '"a": 1\n"a": 2\n', 'a: 1\nb: 2\na: 3\n', '{a: 1, a: 2}', '{a: 1, "a": 2}', '1: a\n0x1: b\n', '{1: a, 1.0: b, +1: c}', '~: 1\nnull: 2\n', '? a\n? a\n', '{a, a}', 'a:\n  b: 1\n  b: 2\n', '{true: 1, True: 2}', '-0: a\n0: b\n', '.inf: a\n.INF: b\n',
  '"a\n b": 1\n', 'a\n b: 1\n', '[a,\n b]: 1\n', '&a\na: 1\nb: 2\n', '&a\n&b a: 1\n', '&a &b 1', '!a !b 1', '&a !b &c 1', '&', '- &\n', '& a', '- *\n', '* a', '[*]', '&a *b', '!a *b', '- &a 1\n- &b *a\n', '&a- b', '&a,b', '[&a,b]', '&a[b]', '!!str[a]', '&a"b"', "!a'b'", '&a - b\n', '!!seq - b\n', 'a: &a - b\n', 'a: &x\n- 1\n', '&a ? b\n', '? &a\n- b\n', 'a: &b c: d\n', '&a: b\n', '- !!seq\n- a\n',
  '!! a', '!e!a b', '!<a', '!<a b>', '!<!> a', '!<!!> a', '!<', '!%zz a', '!%C3 a', '!%C3%28 a', '!!str%FF a', '!a{b}', '!a,b', '[!a,b]', '!a!',
  '@a', '`a', '%a', ',a', 'a: @b\n', '- `b`\n', 'a: %b\n', '- ,\n', '{%a: 1}', '{a: @b}', '[|a]', '[> b]', '[a, |]', '{a: |\n b}', '[@a]', 'a: ,b\n', '"a" @b\n', '"a": 1\n@b: 2\n', '- "a"\n- %b\n',
  '- a\nb\n', 'a\n# c\nb\n', '"a"\nb\n', '[a]\nb\n', '"a"\n# c\n| x\n b\n', '"a"\n| x\n b\n', '[a]\n- b\n', '- a\n---b\n', 'a: b\n---\nc\n...\nd\n', 'a\n...b\n', 'a\n... b\n', '"a"\n... b\n', '"a"\n# c\n]\n', '"a"\n# c\n&x b\n', '"a"\n# c\n, b\n',
  '? a: b: c\n', '? - a\n - b\n', '- a: 1\n- b\n  c: 2\n', 'a:\n - b\n  - c\n', 'a:\n  b\n c\n', 'a:\n  b: 1\n   c: 2\n', '-a: 1\n- b: 2\n', '- - a\n - b\n', '? a\n b: 1\n', '? a\n:b\n', ': a\n: b\n', 'a: 1\n: 2\n: 3\n', '- ? a\n  : b\n- : c\n', '- a:\n  - b\n - c\n', 'a: &x &y b\n', '-\n- &a &b\n',
  `${'k'.repeat(1025)}: v\n`, `[${'k'.repeat(1025)}: v]\n`, `{${'k'.repeat(1025)}: v}\n`, `"${'k'.repeat(1100)}": v\n`, `${'é'.repeat(1025)}: v\n`,
  `a: "${long}\\q${long}"\n`, `${long}: "b" c${long}\n`, `${long}${long}: "b\n`, `a: ${long}\n b: ${long}: c\n`, `# ${long}${long}\n\tb: 1\n`, `é😀é😀: "é" x\n`, `"é😀${long}" b\n`, `a: 1\n${' '.repeat(75)}b: "c" d\n`, 'a: b\n\n\n  c: "d" e\n', `"${'x'.repeat(200)}" ${'y'.repeat(200)}\n`,
  // Each showed a small mistake in the parser that no other text shows.
  'b: {}:', ':\n[]1', ':\n\n~', '[*x :~', '? |\n1', '? []{', `- &a {x}\n${'- *a\n'.repeat(60)}`,
];

/** Values that the package gives and the Rust reader refuses. */
export const refused = [
  '{[a]: 1}', '{{a: 1}: 1}', '? - a\n: b\n', '? a: 1\n: b\n', '[a, b]: c\n', '- &a [1]\n- *a : 2\n', '- &a {b: 1}\n- {*a : 2}\n', '%YAML 1.1\n---\na: yes\n', '!!binary aGk=', '!!timestamp 2026-01-01', '!!merge <<', '!!set {a, b}', '!!set\n? a\n', '!!omap [a: 1]', '!!pairs [a: 1]', '- !!omap\n  - a: 1\n',
  '"\\ud83d"', '"\\ude00\\ud83d"', '"\\U0000d800"', '&a [*a]', '&a {b: *a}', '&a {*a : 1}', '- &a [&b [*a]]\n',
];

export const texts = [...types, ...flowText, ...blockText, ...collections, ...anchors, ...documents, ...faults];
