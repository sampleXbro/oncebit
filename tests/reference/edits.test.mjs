// The roadmap's acceptance tests for changes, on a real graph (see both.mjs).
import assert from 'node:assert/strict';
import { describe, test } from 'node:test';
import { GRAPH } from '../parity/steps.mjs';
import { Both, graphOf, original, run } from './both.mjs';

const graph = JSON.parse(original);
const active = Object.keys(graph.lessons).filter((id) => graph.lessons[id].status === 'active');
const lesson = (id) => graph.lessons[id];
const ref = (id) => ['--topic', lesson(id).topics[0]];
const flag = { file_glob: '--trigger-file', command_pattern: '--trigger-cmd', keyword: '--trigger-kw' };

describe('changes to a real graph', { concurrency: 4 }, () => {
  test('0.2.0: the same edits give the same graph, and every other trigger stays', async (t) => {
    const both = await Both.start(t);
    const [same, retired, replaced, successor, loser, keeper] = active;
    const loose = active.slice(6).find((id) => lesson(id).triggers.length > 1);
    const trigger = graph.triggers[lesson(same).triggers[0]];
    await both.lessons(['add', lesson(same).rule, ...ref(same), flag[trigger.kind], trigger.pattern]);
    assert.equal(graphOf(both.ours), original, 'saying a known lesson again changes nothing');

    const topic = ['--topic', 'acceptance', '--new-topic', '--topic-summary', 'Acceptance tests'];
    await both.lessons(['add', 'Keep “quoted” paths 🎉 when a link is rewritten.', ...topic, '--trigger-file', 'src/links/**/*.ts']);
    await both.lessons(['add', 'Ask first.', '--topic', 'acceptance', '--scope', 'always', '--rationale', 'Surprises cost time.']);
    await both.lessons(['add', lesson(same).rule, ...ref(same), '--trigger-kw', 'acceptance testing', '--evidence', 'commit:abc1234']);
    await both.lessons(['deprecate', retired, '--json']);
    await both.lessons(['deprecate', replaced, '--superseded-by', successor]);
    await both.lessons(['merge', loser, keeper]);
    await both.lessons(['untrigger', loose, lesson(loose).triggers[0]]);
    await both.lessons(['strip-markers']);
    await both.lessons(['validate', '--json']);
    const after = JSON.parse(graphOf(both.ours));
    const changed = new Set([same, keeper, loose]);
    for (const id of Object.keys(graph.lessons).filter((id) => !changed.has(id))) {
      assert.deepEqual(after.lessons[id].triggers, lesson(id).triggers, id);
    }
    await both.lessons(['prune']);
    await both.lessons(['prune', '--apply', '--cap', '4', '--json']);
  });

  test('0.2.0: a refused change leaves the graph as it was', async (t) => {
    const both = await Both.start(t);
    const refused = [
      ['add', 'A rule without a trigger.', ...ref(active[0])],
      ['add', '   ', ...ref(active[0]), '--trigger-kw', 'word'],
      ['add', 'x'.repeat(5000), ...ref(active[0]), '--trigger-kw', 'word'],
      ['add', 'Too broad.', ...ref(active[0]), '--trigger-file', '**'],
      ['add', 'Too broad.', ...ref(active[0]), '--trigger-cmd', '.*'],
      ['add', 'No pattern.', ...ref(active[0]), '--trigger-cmd', '(npm'],
      ['add', 'No such topic.', '--topic', 'no-such-topic', '--trigger-kw', 'word'],
      ['deprecate', 'no-such-lesson'],
      ['deprecate', active[0], '--superseded-by', 'no-such-lesson'],
      ['merge', active[0], active[0]],
      ['untrigger', active[0], 't-kw-00000000'],
    ];
    for (const args of refused) {
      const { status, stdout } = await both.lessons([...args, '--json']);
      assert.notEqual(status, 0, args.join(' '));
      assert.equal(JSON.parse(stdout).success, false);
      assert.equal(graphOf(both.ours), original);
    }
  });

  test('1.0.0: both programs capture at the same time and nothing is lost', async (t) => {
    const { host, ours } = await Both.start(t);
    // Our program works in the project of the host.
    const guest = Object.assign(Object.create(Object.getPrototypeOf(ours)), host, { program: ours.program });
    const results = await Promise.all(Array.from({ length: 8 }, (_, i) =>
      run(i % 2 ? host : guest, ['add', `Lesson ${i} at the same time.`, ...ref(active[0]), '--trigger-file', `src/same/${i}.ts`])));
    assert.deepEqual(results.map((r) => r.status), Array(8).fill(0), JSON.stringify(results));
    const rules = Object.values(JSON.parse(graphOf(host)).lessons).map((l) => l.rule);
    assert.equal(rules.length, Object.keys(graph.lessons).length + 8);
  });

  test('1.0.0: branches with different lessons merge, and the old graph comes back', async (t) => {
    const both = await Both.start(t, { '.gitattributes': `${GRAPH} merge=agentsmesh-lessons\n` });
    const git = async (side, ...args) => {
      const { status, stdout, stderr } = await side.exec(['git', ...args]);
      assert.equal(status, 0, `git ${args.join(' ')}\n${stdout}${stderr}`);
    };
    const each = (work) => Promise.all([both.host, both.ours].map(work));
    const add = (rule, file) => both.lessons(['add', rule, ...ref(active[0]), '--trigger-file', file]);
    await each((side) => git(side, 'config', 'merge.agentsmesh-lessons.driver', `${side.program} lessons merge-driver %O %A %B`));
    await each((side) => git(side, 'checkout', '-qb', 'work'));
    await add('Lesson of the branch.', 'src/branch.ts');
    await both.lessons(['deprecate', active[1]]);
    await each((side) => git(side, 'commit', '-qam', 'work'));
    await each((side) => git(side, 'checkout', '-q', 'main'));
    await add('Lesson of main.', 'src/main.ts');
    await each((side) => git(side, 'commit', '-qam', 'main'));
    await each((side) => git(side, 'merge', '-q', 'work', '-m', 'merge'));
    await both.lessons(['validate', '--json']);
    const merged = JSON.parse(graphOf(both.ours));
    const rules = Object.values(merged.lessons).map((l) => l.rule);
    assert.ok(rules.includes('Lesson of the branch.') && rules.includes('Lesson of main.'));
    assert.equal(merged.lessons[active[1]].status, 'deprecated');

    await each((side) => git(side, 'checkout', '-q', 'HEAD~1~1', '--', GRAPH));
    assert.equal(graphOf(both.ours), original);
    await both.lessons(['validate', '--json']);
  });
});
