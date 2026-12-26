// One writer at a time: a lock left behind is taken over at once, a lock in use is waited for, by both programs.
import { store } from '../legacy.mjs';
import { exits, holds, version } from '../merges.mjs';
import { GRAPH, lessons } from '../steps.mjs';

const LOCK = '.agentsmesh/lessons/.lessons.lock';
const graph = version({ both: 'x f-a f-b', left: 'x f-a k-left', dup: 'x f-c', old: ['x k-old', { rule: 'Old rule. See L12.' }] });

/**
 * Shell functions for the steps. `$dead` was a process, `$$` is the shell, `$past` and `$later` are ten minutes
 * away: older than a minute is too old, and more than five minutes ahead cannot be true.
 */
const TOOLS = `dead=$(sh -c 'echo $$'); host=$(uname -n); at() { echo $(($(date +%s) + $1))000; }
now=$(at 0); recent=$(at -20); past=$(at -600); soon=$(at 100); later=$(at 600)
# lock HOLDER OWNER...: make a lock folder; aged: make it look old; try NAME: run a command that must take the lock.
lock() { mkdir -p ${LOCK}; printf '%s' "$1" > ${LOCK}/holder.json; shift; for owner in "$@"; do mkdir ${LOCK}/owner-$owner; done; }
aged() { touch -t 202601010000 ${LOCK}; }
# A lock without a readable holder gets two seconds, and after two seconds a program says that it waits: up to the machine.
try() {
  echo "== $1"; $PROGRAM lessons deprecate both 2> err.txt; echo "exit $?"; ls -A .agentsmesh/lessons
  grep -v 'held by unknown (unreadable lock metadata)' err.txt >&2; rm err.txt
}
# seen TEXT FILE PID: wait until the file has the text.
seen() { n=0; until grep -q "$1" "$2" 2>/dev/null || [ $n -gt 300 ] || ! kill -0 $3 2>/dev/null; do sleep 0.1; n=$((n + 1)); done; }
started() { LC_ALL=C TZ=UTC ps -o lstart= -p $1 | sed 's/ *$//'; }
# stop COMMAND...: start a writer that stops inside the lock while it reads the graph, which is a pipe here.
stop() { mv ${GRAPH} graph.json; mkfifo ${GRAPH}; "$@" > one.txt 2>&1 & one=$!; seen token ${LOCK}/holder.json $one; kill -0 $one && exec 3> ${GRAPH}; }
# go: send it the graph, again if it reads it again, and wait for its end.
go() {
  cat graph.json >&3; exec 3>&-; text=$(cat graph.json)
  while sleep 1 && [ -p ${GRAPH} ]; do printf '%s\\n' "$text" > ${GRAPH}; done > /dev/null 2>&1 & more=$!
  wait $one; echo "exit $?"; { kill $more; wait $more; } 2>/dev/null
}
`;
const files = { [GRAPH]: graph, 'tools.sh': TOOLS };
/** The text of a lock file as one shell word, in which `$names` are filled in. */
const holder = (fields) => `"{${Object.entries(fields).map(([name, value]) => `\\"${name}\\":${`${value}`.replaceAll('"', '\\"')}`).join(',')}}"`;
const HOST = '"$host"';
const left = {
  'a process that ended': `lock ${holder({ pid: '$dead', started: '$now', hostname: HOST, token: '"a"' })} a`,
  'a process id that is used again': `lock ${holder({ pid: '$$', started: '$recent', hostname: HOST, token: '"a"', procStart: '"Thu Jan  1 00:00:00 1970"' })} a`,
  'older than a minute, still running': `lock ${holder({ pid: '$$', started: '$past', hostname: HOST, token: '"a"' })} a`,
  'older than a minute, another computer': `lock ${holder({ pid: '$$', started: '$past', hostname: '"elsewhere"', token: '"a"' })} a`,
  'from the future': `lock ${holder({ pid: '$$', started: '$later', hostname: '"elsewhere"', token: '"a"' })} a`,
  'the form before tokens': `lock ${holder({ pid: '$dead', started: '$now' })}`,
  'no process id': `lock ${holder({ pid: 0, started: '$now', token: '"a"' })} a`,
  'an old empty folder': `mkdir ${LOCK}; aged`,
  'an empty folder from the future': `mkdir ${LOCK}; touch -t 209901010000 ${LOCK}`,
  'an old folder with an owner only': `mkdir -p ${LOCK}/owner-a; aged`,
  'an old holder with a wrong field': `lock ${holder({ pid: '$$', started: '"$now"', hostname: HOST, token: '"a"' })} a; aged`,
  'an old folder with other things': `lock 'no JSON'; mkdir -p ${LOCK}/x/y; echo x > ${LOCK}/x/y/z; aged`,
  'an old folder with two owners': `lock ${holder({ pid: '$$', started: '$now', token: '"a"' })} a b; aged`,
};

/** Two real writers: the second one waits for the first and says so. */
const queue = (first, second) => ({
  sh: `. ./tools.sh; stop ${first} lessons deprecate both; ls ${LOCK} | sed 's/owner-.*/owner-T/'
    grep -c "^{\\"pid\\":$one,\\"started\\":[0-9]*,\\"hostname\\":\\"$host\\",\\"token\\":\\"$(ls ${LOCK} | sed -n 's/owner-//p')\\",\\"procStart\\":\\"$(started $one)\\"}$" ${LOCK}/holder.json
    ${second} lessons add "Second writer." --topic x --trigger-kw second > two.txt 2>&1 3>&- & two=$!
    seen Waiting two.txt $two; go; wait $two; echo "exit $?"
    cat one.txt; head -1 two.txt; ls -A .agentsmesh/lessons; rm one.txt two.txt graph.json; cat ${GRAPH}`,
  expect: (stdout, status, stderr) => {
    exits(
      0, 'holder.json\nowner-T\n1\nexit 0\nexit 0\n', 'Deprecated both',
      'Waiting for the lessons lock, held by', 'pid <pid> (running <ms>); a lock older than 60 s is taken over.',
    )(stdout, status, stderr);
    holds({ 'both.status': 'deprecated', 'x-second-writer.rule': 'Second writer.' })(stdout, status, stderr);
  },
});

export default [
  {
    name: 'a lock that was left behind is taken over at once',
    files,
    steps: [
      { sh: '. ./tools.sh\n' + Object.entries(left).map(([name, make]) => `${make}; try '${name}'`).join('\n'), expect: (stdout, status, stderr) => {
        if (stderr !== '' || stdout.match(/exit 0\nlessons.json\n/g)?.length !== Object.keys(left).length) throw new Error(`not taken over\n${stdout}${stderr}`);
      } },
      // Another writer may be about to complete a new folder, so it gets two seconds.
      {
        sh: `began=$(date +%s); mkdir -p ${LOCK}/owner-a; $PROGRAM lessons deprecate both; [ $(date +%s) -gt $began ] && echo waited; ls -A .agentsmesh/lessons`,
        expect: exits(0, 'Deprecated both.\nwaited\nlessons.json'),
      },
      { ...lessons('deprecate', 'both'), files: { [LOCK]: 'not a folder' }, expect: exits(1, 'is a file, but agentsmesh keeps its lock there as a folder. Delete it') },
      { ...lessons('add', 'New.', '--topic', 'x', '--trigger-kw', 'new', '--json'), expect: exits(1, 'is a file') }, { files: { [LOCK]: null } },
    ],
  },
  {
    name: 'a lock in use is waited for, reading goes on',
    files,
    steps: [
      { sh: `. ./tools.sh; lock ${holder({ pid: '$$', started: '$now', hostname: HOST, token: '"a"', procStart: '"$(started $$)"' })} a
          $PROGRAM lessons deprecate both > one.txt 2>&1 & one=$!
          $PROGRAM lessons query --file a/x; seen Waiting one.txt $one; $PROGRAM lessons topics; rm -rf ${LOCK}
          wait $one; echo "exit $?"; cat one.txt; rm one.txt; ls -A .agentsmesh/lessons`,
        expect: exits(0, 'Rule of both', 'exit 0\n', 'Waiting for the lessons lock, held by', 'Deprecated both.') },
      { sh: `. ./tools.sh; lock ${holder({ pid: 1, started: '$soon', hostname: '"elsewhere"', token: '"a"' })} a
          $PROGRAM lessons deprecate left > one.txt 2>&1 & one=$!; $PROGRAM lessons add "New rule." --topic x --trigger-kw new --json > two.txt 2>&1 & two=$!
          seen Waiting one.txt $one; grep -c 'held by elsewhere:pid 1 (running 0ms)' one.txt; rm -rf ${LOCK}
          wait $one; echo "exit $?"; wait $two; echo "exit $?"; grep -c . two.txt; rm one.txt two.txt`,
        expect: (stdout, status) => { if (status !== 0 || stdout !== '1\nexit 0\nexit 0\n1\n') throw new Error(`exit ${status}\n${stdout}`); } },
      // The import of an old store waits as well, and then finds that somebody else made the graph.
      { files: { '.agentsmesh': null, ...store({ t: ['- Old rule.'] }), 'graph.json': graph },
        sh: `. ./tools.sh; lock ${holder({ pid: '$$', started: '$now', hostname: HOST, token: '"a"' })} a
          $PROGRAM lessons topics > one.txt 2>&1 & one=$!; $PROGRAM lessons import-md > two.txt 2>&1 & two=$!
          seen Waiting one.txt $one; seen Waiting two.txt $two; mv graph.json ${GRAPH}; rm -rf ${LOCK}
          wait $one; echo "exit $?"; wait $two; echo "exit $?"; grep -hv Waiting one.txt two.txt; rm one.txt two.txt; ls -A .agentsmesh/lessons`,
        expect: exits(0, 'exit 0\nexit 1\nx  About x.\n', 'already exists', 'index.yaml\nlessons.json\ntopics\n') },
    ],
  },
  {
    name: 'AgentsMesh waits for our program and ours for AgentsMesh',
    files,
    steps: [queue('agentsmesh', 'oncebit'), { files: { [GRAPH]: graph } }, queue('oncebit', 'agentsmesh')],
  },
  {
    name: 'a writer that lost its lock saves nothing and leaves the lock of the next one alone',
    files,
    steps: ['', ' --json'].map((json) => ({
      sh: `. ./tools.sh; stop $PROGRAM lessons deprecate both${json}; rm -rf ${LOCK}; lock ${holder({ pid: '$$', started: '$now', hostname: HOST, token: '"b"' })} b
        go; cat one.txt; ls ${LOCK}; [ -p ${GRAPH} ] && echo untouched; rm -rf ${LOCK} one.txt; mv -f graph.json ${GRAPH}`,
      expect: exits(
        0, 'exit 1\n', 'lost the lessons lock while writing (the process was paused longer than the 60 s stale window?); nothing was saved',
        'holder.json\nowner-b\nuntouched\n',
      ),
    })),
  },
  {
    name: 'a writer that is killed, and several writers at once',
    files,
    steps: [
      { sh: `. ./tools.sh; [ $PROGRAM = oncebit ] && other=agentsmesh || other=oncebit; stop $PROGRAM lessons deprecate both; kill -9 $one; wait $one 2>/dev/null; echo "exit $?"
          ls -A ${LOCK} | wc -l; rm one.txt; mv -f graph.json ${GRAPH}; $other lessons deprecate left; ls -A .agentsmesh/lessons`,
        expect: exits(0, 'exit 137', '2\n', 'Deprecated left.\nlessons.json\n') },
      { together: [
          ['lessons', 'add', 'Pin the compiler.', '--topic', 'one', '--new-topic', '--topic-summary', 'One.', '--trigger-kw', 'first'],
          ['lessons', 'add', 'Sort the imports.', '--topic', 'two', '--new-topic', '--topic-summary', 'Two.', '--trigger-kw', 'second'],
          ['lessons', 'deprecate', 'both'], ['lessons', 'merge', 'dup', 'old'], ['lessons', 'strip-markers'], ['lessons', 'untrigger', 'left', 'f-a'],
          ['lessons', 'topics', '--json'],
        // How long each one waits is up to the machine, and so is what the reader sees.
        ], view: (text) => text.replace(/^⚠ Waiting for .*\n/gm, '').replace(/^\{.*"topics".*$/m, '') },
      { sh: `cat ${GRAPH}; ls -A .agentsmesh/lessons`, expect: (stdout, status, stderr) => holds({
        lessons: 'both dup left old one-pin-the-compiler two-sort-the-imports', 'both.status': 'deprecated', 'dup.supersededBy': 'old', 'old.rule': 'Old rule.',
        'left.triggers': 'k-left',
      })(stdout.replace(/^lessons\.json\n/m, ''), status, stderr) },
    ],
  },
];
