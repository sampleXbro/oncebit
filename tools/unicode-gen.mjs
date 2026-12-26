// Writes src/js/unicode.txt: the decomposition, combining-class and category data the port needs.
import { writeFileSync } from 'node:fs';
const out = process.argv[2];
const isSur = (c) => c >= 0xd800 && c <= 0xdfff;
const hex = (n) => n.toString(16).toUpperCase();
const lines = [`# Unicode ${process.versions.unicode}, written by tools/unicode-gen.mjs`];
const ranges = (re) => {
  const r = []; let s = -1, p = -1;
  for (let c = 0; c <= 0x10ffff; c++) {
    if (isSur(c) || !re.test(String.fromCodePoint(c))) continue;
    if (c === p + 1) p = c; else { if (s >= 0) r.push([s, p]); s = p = c; }
  }
  if (s >= 0) r.push([s, p]);
  return r;
};
for (const cat of ['Cf', 'M']) lines.push(`${cat} ` + ranges(new RegExp(`^\\p{${cat}}$`, 'u')).map(([a, b]) => a === b ? hex(a) : `${hex(a)}-${hex(b)}`).join(' '));
// Raw (one level, as given by full NFD / NFKD) decompositions, Hangul left out.
const canon = [], compat = [];
for (let c = 0xa0; c <= 0x10ffff; c++) {
  if (isSur(c) || (c >= 0xac00 && c <= 0xd7a3)) continue;
  const s = String.fromCodePoint(c), d = s.normalize('NFD'), k = s.normalize('NFKD');
  if (d !== s) canon.push([c, d]);
  if (k !== d) compat.push([c, k]);
}
const enc = (list) => list.map(([c, d]) => `${hex(c)}=${[...d].map((x) => hex(x.codePointAt(0))).join('+')}`).join(' ');
lines.push('canon ' + enc(canon), 'compat ' + enc(compat));
// Primary composites: pairs that NFC joins.
const pairs = [];
for (const [c, d] of canon) {
  const s = String.fromCodePoint(c);
  if (s.normalize('NFC') !== s) continue; // composition exclusion or singleton
  const cps = [...d]; const last = cps.at(-1); const head = cps.slice(0, -1).join('').normalize('NFC');
  if ([...head].length !== 1) throw new Error('head ' + hex(c));
  pairs.push(`${hex(head.codePointAt(0))}+${hex(last.codePointAt(0))}=${hex(c)}`);
}
lines.push('compose ' + pairs.join(' '));
// Combining classes by probing: order of two marks after normalization gives only relative order,
// so take the classes from a sorted probe against known representatives.
const marks = []; for (const [a, b] of ranges(/^\p{M}$/u)) for (let c = a; c <= b; c++) marks.push(c);
const reps = [[1, 0x334], [6, 0x16ff0], [7, 0x93c], [8, 0x3099], [9, 0x94d], [10, 0x5b0], [11, 0x5b1], [12, 0x5b2], [13, 0x5b3], [14, 0x5b4], [15, 0x5b5], [16, 0x5b6], [17, 0x5b7], [18, 0x5b8], [19, 0x5b9], [20, 0x5bb], [21, 0x5bc], [22, 0x5bd], [23, 0x5bf], [24, 0x5c1], [25, 0x5c2], [26, 0xfb1e], [27, 0x64b], [28, 0x64c], [29, 0x64d], [30, 0x64e], [31, 0x64f], [32, 0x650], [33, 0x651], [34, 0x652], [35, 0x670], [36, 0x711], [84, 0xc55], [91, 0xc56], [103, 0xe38], [107, 0xe48], [118, 0xeb8], [122, 0xec8], [129, 0xf71], [130, 0xf72], [132, 0xf74], [202, 0x321], [214, 0x1dce], [216, 0x31b], [218, 0x302a], [220, 0x316], [222, 0x59a], [224, 0x302e], [226, 0x1d16d], [228, 0x5ae], [230, 0x300], [232, 0x315], [233, 0x35c], [234, 0x35d], [240, 0x345]];
const chr = String.fromCodePoint;
const swaps = (a, b) => { const s = 'q' + chr(a) + chr(b); const n = s.normalize('NFD'); const x = chr(a).normalize('NFD'), y = chr(b).normalize('NFD'); return n !== 'q' + x + y; }; // true when ccc(a) > ccc(b) > 0
const classes = new Map();
for (const m of marks) {
  const d = [...chr(m).normalize('NFD')]; if (d.length > 1 || d[0] !== chr(m)) continue; // decomposes: class comes from its parts
  if (!swaps(m, 0x334) && !swaps(0x345, m) && m !== 0x334 && m !== 0x345) {
    classes.set(m, 0); // It never moves.
    continue;
  }
  const cls = reps.find(([, r]) => r === m || (!swaps(m, r) && !swaps(r, m)));
  if (!cls) throw new Error('no class for ' + hex(m));
  classes.set(m, cls[0]);
}
const byClass = [];
let run = null;
for (const [m, cls] of classes) { if (cls === 0) { run = null; continue; } if (run && run.cls === cls && run.end === m - 1) run.end = m; else byClass.push((run = { cls, start: m, end: m })); }
lines.push('ccc ' + byClass.map((r) => `${r.start === r.end ? hex(r.start) : `${hex(r.start)}-${hex(r.end)}`}:${r.cls}`).join(' '));
writeFileSync(out, lines.join('\n') + '\n');
console.log(lines.map((l) => l.slice(0, 60) + ` … ${l.length}`).join('\n'), 'pairs', pairs.length, 'canon', canon.length, 'compat', compat.length, 'ccc runs', byClass.length);
