// The AgentsMesh side of sys_processes.rs: does what it reads on stdin, one line at a time, exactly as
// `obey` does there. That file starts it: cd AGENTSMESH && ONCEBIT_PEER=FOLDER node --import tsx THIS_FILE
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { load, rename } from './golden/export/host.mjs';

const { acquireProcessLock } = await load('utils/filesystem/process-lock');
const { acquireLessonsLock } = await load('lessons/lessons-lock');
const { updateSeenStore } = await load('lessons/seen-store');

type Lock = (() => Promise<void>) & { isHeld(): Promise<boolean> };

const dir = process.env.ONCEBIT_PEER!;
const [lock, counter, store] = ['.x.lock', 'counter', 'seen/s.json'].map((name) => join(dir, name));
const take = (retries: number, staleMs: number): Promise<Lock> =>
  acquireProcessLock(lock, { retries, staleMs, label: 'test lock', retryDelayMs: 1, maxRetryDelayMs: 8, jitter: true });
/** AgentsMesh gives up when macOS answers EINVAL: the folder of the lock vanished during the call. */
const patient = (): Promise<Lock> =>
  take(1_000_000, 5_000).catch((e) => (e.code === 'EINVAL' ? patient() : Promise.reject(e)));

let held: Lock | undefined;

const actions: Record<string, (...words: string[]) => Promise<string>> = {
  async take(retries, staleMs) {
    held = await take(Number(retries), Number(staleMs));
    return 'taken';
  },
  async lessons() {
    held = await acquireLessonsLock(dir);
    return 'taken';
  },
  held: async () => String(await held!.isHeld()),
  async release() {
    await held!();
    return 'released';
  },
  async add(rounds) {
    for (let left = Number(rounds); left > 0; ) {
      const mine = await patient();
      const count = Number(readFileSync(counter, 'utf8'));
      if (await mine.isHeld()) {
        writeFileSync(counter, String(count + 1));
        left -= 1;
      }
      await mine();
    }
    return 'added';
  },
  async crash() {
    await patient();
    process.kill(process.pid, 'SIGKILL');
    return new Promise(() => {});
  },
  async see(...ids) {
    for (const id of ids) {
      updateSeenStore(store, ({ ids, stamps }: { ids: Set<string>; stamps: Map<string, number> | null }) => ({
        data: stamps ? new Map([...stamps, [id, 1]]) : [...ids, id],
      }));
      // As in the worker of sys_processes.rs: the others need a turn.
      await new Promise((done) => setTimeout(done, 10));
    }
    return 'seen';
  },
};

for await (const line of createInterface({ input: process.stdin })) {
  const [name, ...words] = line.split(' ');
  console.log(`> ${await actions[name!]!(...words).catch((e: Error) => rename(e.message))}`);
}
