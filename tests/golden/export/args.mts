// How AgentsMesh reads command lines, and which it refuses.
import { cases, load, random, rename, save } from './host.mjs';

const { parseArgs } = await load('cli/index');
const { validateLessonsFlags, validateLessonsPositionals } = await load('cli/commands/lessons-known-flags');
const { LESSONS_SUBCOMMANDS } = await load('cli/commands/lessons-usage');

const { int, pick } = random(7);
const words = [
  ...LESSONS_SUBCOMMANDS, 'lessons', 'help', 'x', '', ' ', 'a b', '-x', '-', '--', '--=', '--json', '--json=false', '--json=1', '--verbose', '--help', '--version', '--file', '--file=',
  '--file=a=b', '--cmd', '--command', '--keyword', '--always', '--always=false', '--format', '--format=md', '--top', '3', '--all', '--max-tokens', '--session', '--no-dedup', '--ids', '--rule',
  '--rule=--no-x', '--topic', '--trigger-file', '--trigger-cmd', '--trigger-kw', '--trigger-kw=', '--evidence', '--rationale', '--new-topic', '--topic-summary', '--scope', '--superseded-by', '--dry-run',
  '--apply', '--cap', '--merge', '--force', '--migrated-at', '--nope', '--no-verify is bad', '--Ünï', '2026-01-01',
];
const lists = [[], ['lessons'], ['help', 'lessons'], ['--help', 'lessons'], ['--version'], ['lessons', '--version'], ['lessons', '--help'], ['init', '--lessons', 'x']];
for (let i = 0; i < cases * 4; i++) {
  const start = int(8) ? ['lessons', pick(LESSONS_SUBCOMMANDS)] : [];
  lists.push([...start, ...Array.from({ length: int(7) }, () => pick(words))]);
}
save(
  lists.map((argv) => {
    const { command, flags, args } = parseArgs(argv);
    const checked = command === 'lessons' && args.length > 0 && flags.help !== true;
    const problem = checked ? (validateLessonsFlags(args[0], flags) ?? validateLessonsPositionals(args[0], args.slice(1))) : null;
    return { argv, command, flags, args, problem: problem === null ? null : rename(problem) };
  }),
);
