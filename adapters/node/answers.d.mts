// What each command answers with `--json`. `tests/answers.mjs` compares these types with real answers.

/** A rule that fits a query. Without `score` it belongs to every task. */
export interface FoundLesson {
  id: string;
  rule: string;
  topics: string[];
  triggers: string[];
  evidence: string[];
  score?: number;
  /** Found by its words and not by a trigger. */
  lexical?: true;
}
export interface QueryAnswer {
  lessons: FoundLesson[];
  query: { file?: string; files?: string[]; command?: string; keyword?: string };
  totalMatches: number;
  /** How many were left out, because this session has seen them. */
  suppressed?: number;
  showIds?: true;
  /** For example that the rules cannot be read, or that a query without a file misses some. */
  warning?: string;
}
export interface AddAnswer {
  id: string;
  isNewLesson: boolean;
  isNewTopic: boolean;
  newTriggerIds: string[];
  /** What a rule that was there already got. */
  changes: string[];
  warnings: { code: string; message: string }[];
  autoPruned?: { triggers: number; topics: number; deadGlobs: number };
  activationNote?: string;
}
export type LessonStatus = 'active' | 'deprecated' | 'superseded';
export interface ListAnswer {
  entries: { id: string; rule: string; createdAt: string; topics: string[]; status: LessonStatus; supersededBy?: string }[];
  setupHint?: string;
}
export interface TopicsAnswer { topics: { id: string; summary: string }[]; setupHint?: string }
export interface ShowAnswer { subject: string; markdown: string }
export interface StatusAnswer {
  /** The version of the program. */
  version: string;
  /** `none`: no rules yet, or no project at all when `root` is null. */
  state: 'ready' | 'none' | 'unreadable';
  root: string | null;
  /** The absolute path of the file with the rules, also when it is not there yet. */
  graph: string | null;
  /** Active rules. */
  lessons: number;
  /** Whether `init` ran here. */
  isSetUp: boolean;
  problem?: 'MERGE_CONFLICT' | 'CORRUPT_GRAPH' | 'SCHEMA_INVALID' | 'NEWER_GRAPH_VERSION';
  /** Only from `status()`: what is wrong, with the next step. */
  message?: string;
}
export interface Finding {
  level: 'error' | 'warning';
  code: string;
  message: string;
  lessonId?: string;
  lessonIds?: string[];
  topicId?: string;
  triggerId?: string;
}
export interface ValidateAnswer { ok: boolean; findings: Finding[] }
export interface Trimmed { id: string; removedCount: number; keptCount: number }
export interface PruneAnswer {
  applied: boolean;
  cap: number;
  removedTriggerIds: string[];
  removedTopicIds: string[];
  trimmedLessons: Trimmed[];
  removedDeadGlobs: Trimmed[];
  unreachableLessons: string[];
}
export interface ResolveAnswer {
  source: 'index' | 'markers';
  path: string;
  lessonCount: number;
  onlyOurs: number;
  onlyTheirs: number;
  introduced: string[];
  baseKnown: boolean;
  nextStep: 'merge' | 'rebase' | 'cherry-pick' | 'revert' | 'none' | null;
  alreadyResolved?: true;
}
export interface InitAnswer {
  scope: 'project';
  agents: ('claude' | 'codex' | 'cursor' | 'gemini' | 'copilot')[];
  lessons: {
    created: string[];
    updated: string[];
    skipped: string[];
    gitignoreUpdated: boolean;
    gitattributesUpdated: boolean;
    mergeDriver: {
      status: 'configured' | 'updated' | 'unchanged' | 'skipped' | 'custom' | 'failed';
      command: string;
      existing?: string;
      reason?: string;
    };
  };
  warnings: string[];
}
export interface StatsAnswer {
  report: {
    totalRecalls: number;
    noMatchRate: number;
    matchCountHistogram: { bucket: string; count: number }[];
    returnedTokens: { p50: number; p90: number; max: number };
    cumulativeRecallTokens: number;
    wholeActiveSetTokens: number;
    bypassedRecalls: number;
    preloadBreakEven: { sessions: number; preloadTokens: number; mandatoryRecallTokens: number; recallCheaper: boolean; ratio: number };
    redundancy: { rate: number; coverage: number };
    reachability: { keywordOnlyRecallRate: number; keywordOnlyUnreachableLessons: number };
  };
  captureReport: {
    total: number;
    blocked: number;
    newLessons: number;
    upserts: number;
    newTopics: number;
    withWarnings: number;
    byTriggerKind: { file: number; command: number; keyword: number };
  };
  effectiveness: {
    deliveries: number;
    lessonsDelivered: number;
    failuresObserved: number;
    misses: number;
    failingActions: number;
    heldRate: number;
    ineffectiveLessons: number;
  };
  advice: string[];
  hasLog: boolean;
  hasCaptureLog: boolean;
  hasOutcomeLog: boolean;
  telemetryEnabled: boolean;
}
/** The answer of each command by its name. */
export interface Answers {
  query: QueryAnswer;
  add: AddAnswer;
  list: ListAnswer;
  topics: TopicsAnswer;
  show: ShowAnswer;
  status: StatusAnswer;
  stats: StatsAnswer;
  validate: ValidateAnswer;
  prune: PruneAnswer;
  deprecate: { id: string; supersededBy: string | null };
  merge: { loserId: string; keeperId: string };
  untrigger: { lessonId: string; triggerId: string; removedTriggerNode: boolean; remainingTriggerCount: number };
  resolve: ResolveAnswer;
  'strip-markers': { changedIds: string[]; changedCount: number; dryRun: boolean };
  init: InitAnswer;
}
