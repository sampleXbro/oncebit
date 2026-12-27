// Removes what may differ between two equal runs: folders, clock times, process ids, temp files, program name.
import { rename } from '../golden/export/host.mjs';

const MINUTE = 60_000;
const RECENT = 3 * 24 * 60 * MINUTE;

/** A recent clock time as "minutes ago", in steps of five; other times stay as they are. */
function clock(ms, text) {
  const age = Date.now() - ms;
  if (Number.isNaN(age) || Math.abs(age) > RECENT) return text;
  return `<now${age > 2.5 * MINUTE ? '-' : '+'}${Math.round(Math.abs(age) / MINUTE / 5) * 5}m>`;
}

/** What our merge driver has around the command of AgentsMesh. A decision: Git marks the conflict when the program is gone. */
const FALLBACK = [
  'if command -v oncebit >/dev/null 2>&1; then ', '; else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi',
];

/** What AgentsMesh must find in Git, and what we write there. */
const DRIVERS = [
  ['oncebit merge-driver %O %A %B %P', 'oncebit lessons merge-driver %O %A %B'],
  ['npx --no --offline oncebit', 'oncebit'],
  ['oncebit union of both branches', 'agentsmesh lessons union'],
];

/** Texts that only a program with other commands besides these has, or only one without them. */
const OWN_TEXTS = [
  [/ Full manual: the `lessons` skill\./g, ''],
  [/(so `lessons_query` returns no matches\.(?:\\n|\n)+)[^"]*/g, '$1<what to do>'],
  [/^ +-V, --version +Print the version\n/gm, ''],
  [/^( +-[jh], --(?:json|help)) +/gm, '$1 '],
];

const day = (offset) => new Date(Date.now() + offset * 24 * 60 * MINUTE).toISOString().slice(0, 10);

/** One run's text in a form that is equal for both programs. */
export function normalize(text, side) {
  let out = text.replace(/^\(node:\d+\) .*\n\(Use `node .*\n/gm, '');
  for (const base of side.names) out = out.replaceAll(base, '<side>');
  for (const part of FALLBACK) out = out.replaceAll(part, '');
  out = out
    .replace(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z/g, (t) => clock(Date.parse(t), t))
    .replace(/\b1[5-9]\d{11}(?:\.\d+)?\b/g, (t) => clock(Number(t), t))
    .replace(/\bmcp-\d+-[0-9a-z]+/g, 'mcp-<id>')
    .replace(/__[0-9a-z]+\.json\b/g, '__<root>.json')
    .replace(/(agentsmesh-lessons-cmdidx\/)[0-9a-z]+/g, '$1<root>')
    .replace(/\bpid \d+/g, 'pid <pid>')
    .replace(/\.(?:tmp-[\w-]+|\d+\.tmp)\b/g, '.<temp file>')
    .replace(/\(running \d+ms\)/g, '(running <ms>)')
    .replace(/\.merge_file_\w+/g, '.merge_file_<id>')
    // A decision: there is no JavaScript stack to show.
    .replace('Show full error details on failure', 'Accepted as in AgentsMesh; changes nothing here');
  for (const date of [day(0), day(-1)]) out = out.replaceAll(date, '<today>');
  const renamed = DRIVERS.reduce((all, [ours, theirs]) => all.replaceAll(ours, theirs), rename(out));
  return OWN_TEXTS.reduce((all, [from, to]) => all.replace(from, to), renamed);
}

/** The first lines that differ, for the report. */
export function difference(host, ours) {
  const [a, b] = [host.split('\n'), ours.split('\n')];
  const at = a.findIndex((line, i) => line !== b[i]);
  const from = at < 0 ? a.length : at;
  const show = (lines) => lines.slice(from, from + 6).map((l) => (l.length > 600 ? `${l.slice(0, 600)}…` : l)).join('\n        ');
  return `line ${from + 1}\n   host ${show(a)}\n   ours ${show(b)}`;
}
