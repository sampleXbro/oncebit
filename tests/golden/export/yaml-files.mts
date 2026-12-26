// Writes yaml-files.json: what AgentsMesh does with hooks.yaml, the features in its settings and
// the lines it adds to .gitignore and .gitattributes.
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { cases, load, random, rename, save } from './host.mjs';
import { damage } from './yaml/docs.mjs';
import { attributes, features, gitFiles, ignores } from './yaml/files.mjs';
import { hooksDocs, hooksTexts, templates } from './yaml/hooks.mjs';
import { YAML } from './yaml/package.mjs';

const { wireRecallHook } = await load('lessons/recall-hook-scaffold');
const { recallHookTeamHint, RECALL_HOOK_TEAM_HINT } = await load('lessons/recall-hook-hint');
const { hooksFeatureOffWarning } = await load('lessons/hooks-feature');
const { TEMPLATE_HOOKS } = await load('cli/commands/init-templates');
const { ensureGitignoreEntries } = await load('utils/filesystem/gitignore');
const { ensureGitattributesEntries } = await load('utils/filesystem/gitattributes');
const HOOKS = '.agentsmesh/hooks.yaml';
const COMMAND = 'oncebit agentsmesh lessons hook';

type Files = Record<string, string | null>;
/** Run a call in a new folder with these files. */
const inFolder = async <T,>(files: Files, run: (root: string) => T | Promise<T>): Promise<T> => {
  const root = mkdtempSync(join(tmpdir(), 'oncebit-export-'));
  try {
    for (const [name, content] of Object.entries(files)) {
      if (content === null) continue;
      mkdirSync(dirname(join(root, name)), { recursive: true });
      writeFileSync(join(root, name), content);
    }
    return await run(root);
  } finally {
    rmSync(root, { recursive: true });
  }
};
const inTurn = async <A, T>(items: A[], run: (item: A) => Promise<T>): Promise<T[]> => {
  const results: T[] = [];
  for (const item of items) results.push(await run(item));
  return results;
};

/** A text for us and for AgentsMesh. Its own command stands for ours, and two that it replaces for the ones we replace. */
const forUs = (text: string) => text.replaceAll('OWN', 'oncebit agentsmesh').replaceAll('OLD', 'agentsmesh').replaceAll('SHORT', 'oncebit');
const forHost = (text: string) =>
  text.replaceAll('OWN', 'agentsmesh').replaceAll('OLD', 'npx --old agentsmesh').replaceAll('SHORT', 'npx --short agentsmesh');
const otherNames = (text: string) => text.replaceAll('npx --old agentsmesh', 'agentsmesh').replaceAll('npx --short agentsmesh', 'oncebit');
const fromHost = (json: string) => otherNames(json.replace(/(?<=")((?:\s|\\n)*)agentsmesh(?= lessons hook(?:\s|\\n)*")/g, '$1oncebit agentsmesh'));

/** The value of hooks.yaml with short names for the entries that a setup writes. */
const hooksOf = (root: string): string =>
  fromHost(JSON.stringify(YAML.parse(readFileSync(join(root, HOOKS), 'utf8'), { logLevel: 'error' })))
    .replaceAll(`{"matcher":"Edit|Write|NotebookEdit|Bash|PowerShell","type":"command","command":"${COMMAND}"}`, '<tools>')
    .replaceAll(`{"matcher":"*","type":"command","command":"${COMMAND}"}`, '<any>');

/** What happened, and the new value, the reason or the failure. */
const wire = (root: string, template?: string): string[] => {
  try {
    const { status, reason } = wireRecallHook(root, template);
    return [status, status === 'skipped' ? reason : status === 'current' ? '' : hooksOf(root)];
  } catch (error) {
    return ['failed', (error as Error).message];
  }
};

const STALE = /^Lessons recall hooks run `([^`]*)`/;
/** The hint for a team: 0 for none, 1 for the plain one, or the command that is out of date. */
const hint = (root: string): number | string => {
  const text = recallHookTeamHint(root);
  return text === null ? 0 : text === RECALL_HOOK_TEAM_HINT ? 1 : otherNames(STALE.exec(text)![1]!);
};

/** [text, the hint, what happened, details]. */
const wireText = (text: string) =>
  inFolder({ [HOOKS]: forHost(text), 'package.json': '{}' }, (root) => [forUs(text), hint(root), ...wire(root)]);
/** [template, what happened, details]. */
const wireNew = (template: string | null) =>
  inFolder({}, (root) => {
    const result = wire(root, template === null ? undefined : forHost(template));
    if (existsSync(join(root, HOOKS)) !== (result[0] === 'created')) throw new Error(`file: ${result}`);
    return [template === null ? null : forUs(template), ...result];
  });
/** The template, the bytes of a new file, and the hint about an old command with `{}` in its place. */
const wording = await inFolder({}, (root) => {
  wireRecallHook(root, TEMPLATE_HOOKS);
  const created = readFileSync(join(root, HOOKS), 'utf8').replaceAll('agentsmesh lessons hook', COMMAND);
  writeFileSync(join(root, HOOKS), 'Stop:\n  - command: npx agentsmesh lessons hook\n');
  const stale = rename(recallHookTeamHint(root).replace(STALE, 'Lessons recall hooks run `{}`')).replace('`oncebit lessons hook`', `\`${COMMAND}\``);
  return { template: TEMPLATE_HOOKS, created, stale };
});

/** [text, new lines, the text after]. No text after when nothing changed. */
const addLines = (file: string, add: (root: string, lines: string[]) => Promise<boolean>) => ([text, lines]: [string | null, string[]]) =>
  inFolder({ [file]: text }, async (root) => {
    const isChanged = await add(root, lines);
    return [text, lines, isChanged ? readFileSync(join(root, file), 'utf8') : null];
  });

const valueOf = (text: string): string => JSON.stringify(YAML.parse(text, { logLevel: 'error' }));
/** Whether a text means the same for both programs, and AgentsMesh does not change it by printing it again. */
const isFair = (text: string): boolean => {
  try {
    const value = valueOf(forHost(text));
    return fromHost(value) === valueOf(forUs(text)) && valueOf(String(YAML.parseDocument(forHost(text)))) === value;
  } catch {
    return true;
  }
};

const seed = Number(process.env.SEED ?? 1);
const hooks = hooksDocs(random(seed));
const broken = random(seed);
const damagedHooks = (): string => {
  const text = damage(broken, hooks());
  return isFair(text) ? text : damagedHooks();
};
const files = gitFiles(random(seed));
const some = <T,>(part: number, make: () => T): T[] => Array.from({ length: Math.ceil(cases / part) }, make);

save({
  hooks: await inTurn(hooksTexts, wireText),
  randomHooks: await inTurn(some(6, hooks), wireText),
  damagedHooks: await inTurn(some(8, damagedHooks), wireText),
  templates: await inTurn(templates, wireNew),
  wording,
  features: await inTurn(features, ([project, local]: (string | null)[]) =>
    inFolder({ 'agentsmesh.yaml': project!, 'agentsmesh.local.yaml': local! }, (root) => [project, local, hooksFeatureOffWarning(root)])),
  gitignore: await inTurn([...ignores, ...some(3, files)], addLines('.gitignore', ensureGitignoreEntries)),
  gitattributes: await inTurn([...attributes, ...some(3, files)], addLines('.gitattributes', ensureGitattributesEntries)),
});
