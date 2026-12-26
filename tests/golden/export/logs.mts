// Writes logs.json: which log rows count, the statistics about them, and the settings file.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';

const { isCaptureRecord, isOutcomeEvent, isRecallRecord } = await load('lessons/log-record-guards');
const { summarizeRecall } = await load('lessons/stats');
const { summarizeCapture } = await load('lessons/stats-capture');
const { statsAdvice } = await load('lessons/stats-advice');
const { defaultLessonsConfig, lessonsConfigWarning, loadRecallConfig } = await load('lessons/recall-config');
const { configFlag } = await load('lessons/telemetry');
const { isIdleSession } = await load('lessons/session-window');

const { int, pick } = random(7);
const maybe = <T,>(value: T, odds = 2): T | undefined => (int(odds) === 0 ? undefined : value);
const some = <T,>(list: readonly T[], max: number): T[] => Array.from({ length: int(max + 1) }, () => pick(list));
type Row = Record<string, unknown>;

// Rows: every field, then one field at a time missing or with a wrong value.
const counts = { file: 1, command: 0, keyword: 2.5, text: 1 };
const full: Record<string, Row> = {
  recall: { ts: '2026-01-01T00:00:00.000Z', hasFile: true, hasCommand: false, hasKeyword: true, totalMatches: 3, returnedCount: 2, returnedTokens: 40, truncated: true, contextKey: 'file:a.ts', matchedByKind: counts, lessonIds: ['a', 'b'], bypassed: false, session: 's' },
  capture: { ts: 'x', isNewLesson: true, isNewTopic: false, newTriggerCount: 2, triggerKinds: { file: 1, command: 2, keyword: 3 }, blocked: false, warningCodes: ['W'], session: 's', lessonId: 'a' },
  delivered: { ts: 'x', kind: 'delivered', lessonId: 'a', contextKey: 'cmd:git', rank: 0, session: 's' },
  failure: { ts: 'x', kind: 'failure', contextKey: 'cmd:git', errorClass: 'E', session: 's' },
};
const wrong = [undefined, null, 1, -1.5, '', 'text', true, false, [], ['a'], [1], {}, { file: 1, command: 1, keyword: 1 }, { file: 1, command: 1 }, { file: '1', command: 1, keyword: 1 }, { file: 1, command: 1, keyword: 1, text: 'no' }];
const accepted = (row: unknown) => [isRecallRecord(row), isCaptureRecord(row), isOutcomeEvent(row)].map(Number).join('');
const others = [null, 1, 'x', [], {}].map((row) => [row, accepted(row)]);
// [which row, field, the answers for each wrong value]
const rows = Object.entries(full).flatMap(([name, row]) => [...Object.keys(row), 'extra'].map((key) => [name, key, wrong.map((value) => accepted({ ...row, [key]: value }))]));
// Numbers that only the text of a row can hold.
const texts = ['1e999', '-1e999', '1e308', '0.1', '-0'].map((n) => JSON.stringify(full.recall).replace('40', n)).map((text) => [text, accepted(JSON.parse(text))]);

// Statistics over random logs.
const ids = ['a', 'b', 'c', 'gone', '7'];
const stamps = ['2026-01-01T10:20:00.000Z', '2026-01-01T10:50:00.000Z', '2026-01-01T10:50:00.001Z', '2026-01-01T10:00:00.000Z', '2026-01-02T00:00:00.000Z', 'soon', '2026-01-01', ''];
const trigger = () => ({ kind: pick(['file_glob', 'command_pattern', 'keyword']), pattern: 'p' });
const makeGraph = () => {
  const triggers = Object.fromEntries(some(['t1', 't2', 't3', 't4', '9'], 6).map((id) => [id, trigger()]));
  const lesson = () => ({ rule: 'r'.repeat(1 + int(90)) + pick(['', '😀', 'é']), topics: ['t'], triggers: some(['t1', 't2', 't3', 't4', '9', 'missing'], 3), evidence: [], status: pick(['active', 'active', 'active', 'deprecated']), createdAt: '2026-01-01', scope: maybe('always', 4) });
  return { version: 2, lessons: Object.fromEntries(some(ids.filter((id) => id !== 'gone'), 6).map((id) => [id, JSON.parse(JSON.stringify(lesson()))])), topics: { t: { summary: 's' } }, triggers };
};
const kinds = () => ({ file: int(3), command: int(3), keyword: int(4), text: maybe(int(3)) });
const makeRecall = (commandsOnly: boolean, withSession: boolean) => ({
  ts: pick(stamps), hasFile: !commandsOnly && int(2) === 0, hasCommand: commandsOnly || int(2) === 0, hasKeyword: !commandsOnly && int(3) === 0,
  totalMatches: commandsOnly && int(4) > 0 ? 0 : pick([0, 0, 1, 2, 3, 4, 9, 10, 25, 1.5]), returnedCount: int(5), returnedTokens: pick([0, 1, 12, 40, 250, 1200, 0.1, 0.2]), truncated: int(2) === 0,
  contextKey: maybe('cmd:git'), matchedByKind: kinds(), lessonIds: maybe(some(ids, 4), 5), bypassed: maybe(int(4) === 0), session: withSession ? maybe(pick(['s1', 's2', '']), 4) : undefined,
});
const makeCapture = () => ({ ts: 'x', isNewLesson: int(2) === 0, isNewTopic: int(3) === 0, newTriggerCount: int(4), triggerKinds: { ...kinds(), text: undefined }, blocked: int(4) === 0, warningCodes: some(['A', 'B'], 2), session: maybe('s'), lessonId: maybe('a') });
// Pauses of exactly 30 minutes, one millisecond more, back in time, and stamps that are no dates.
const pauses = [0, 1, 0, 2, 3, 0, 1, 4, 5, 0, 5, 5, 6, 7].map((i) => stamps[i]!);
const stats = Array.from({ length: Math.ceil(cases / 3) }, (_, i) => {
  const [commandsOnly, withSession] = [int(3) === 0, int(2) === 0];
  const graph = makeGraph();
  const recalls = JSON.parse(JSON.stringify(Array.from({ length: i < 3 ? i : int(14) }, () => makeRecall(commandsOnly, withSession))));
  if (i === 3) recalls.splice(0, recalls.length, ...pauses.map((ts) => ({ ...JSON.parse(JSON.stringify(makeRecall(true, false))), ts })));
  const captures = JSON.parse(JSON.stringify(Array.from({ length: i < 3 ? 0 : int(6) }, makeCapture)));
  const report = summarizeRecall(recalls, graph);
  return { graph, recalls, captures, report: JSON.stringify(report), advice: statsAdvice(recalls, graph, report).map(rename), captured: JSON.stringify(summarizeCapture(captures)) };
});

// The settings file, as text because it may be broken.
const settings = [undefined, '', '{', 'null', '[]', '[1]', '5', '"x"', '{}', '\ufeff{"recallLimit":3}', '\ufeff\ufeff{}', JSON.stringify(defaultLessonsConfig())];
for (const key of ['recallLimit', 'recallMaxTokens', 'autoPrune', 'telemetry', 'outcomeLog'])
  for (const value of ['1', '50', '51', '8000', '8001', '1e3', '2.0', '2.5', '0', '-0', '-3', '1e999', '"5"', 'null', 'true', 'false', '[]', '{}']) settings.push(`{"${key}":${value}}`);
settings.push('{"recallLimit":0,"recallMaxTokens":"x"}', '{"recallLimit":0,"telemetry":1}', '{"autoPrune":1,"outcomeLog":0,"telemetry":"on","recallLimit":99}', '{"recallLimit":99,"recallMaxTokens":9999}', '{"recallLimit":5,"recallLimit":6}', '{"telemetry":true,"outcomeLog":false}');
const root = mkdtempSync(join(tmpdir(), 'oncebit-export-'));
mkdirSync(join(root, '.agentsmesh/lessons'), { recursive: true });
const config = settings.map((text) => {
  const path = join(root, '.agentsmesh/lessons/config.json');
  rmSync(path, { force: true });
  if (text !== undefined) writeFileSync(path, text);
  const { limit, maxTokens } = loadRecallConfig(root);
  return { text, limit, maxTokens, warning: lessonsConfigWarning(root) ?? undefined, flags: ['telemetry', 'outcomeLog', 'autoPrune', 'recallLimit'].map((key) => configFlag(root, key) ?? null) };
});
rmSync(root, { recursive: true });

// Minutes before now; a pause ends a session after 30 of them.
const minutes = [-600, -2, -0.5, 0, 1, 29.5, 30.5, 200];
const at = (m: number) => Date.now() - m * 60_000;
const idle = [[undefined, undefined], [undefined, 200], [[], undefined], [[], 200], [[], 0], ...minutes.flatMap((a) => [[[a], undefined], ...minutes.map((b) => [[a], b]), ...minutes.map((b) => [[a, b], undefined])])]
  .map(([seen, last]) => [seen ?? null, last ?? null, isIdleSession(seen === undefined ? null : new Map((seen as number[]).map((m, i) => [String(i), at(m)])), last === undefined ? undefined : at(last as number))]);

save({ full, wrong: wrong.map((value) => (value === undefined ? [] : [value])), others, rows, texts, stats, config, defaults: JSON.stringify(defaultLessonsConfig()), idle });
