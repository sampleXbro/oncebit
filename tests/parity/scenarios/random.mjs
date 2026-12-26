// Random sequences from a seed. ONCEBIT_RANDOM sets how many of each kind, ONCEBIT_SEED the first seed.
import { branches, session } from '../random.mjs';

const count = Number(process.env.ONCEBIT_RANDOM ?? 1);
const first = Number(process.env.ONCEBIT_SEED ?? 1);
const seeds = Array.from({ length: count }, (_, i) => first + i);

export default [...seeds.map((seed) => session(seed)), ...seeds.map((seed) => branches(seed))];
