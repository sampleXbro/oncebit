// Where each bit has its place in the logo: x, y, z and its part. The shape follows lib/brand.mjs.
const SIDE = 26, LAYERS = 6
export const COUNT = 2197
export const STAYS = 0, BITTEN = 1, REMEMBERS = 2, LOOSE = 3

function part(x, y) {
  const r = SIDE * 0.215, dx = Math.max(r - x - 0.5, x + 0.5 - (SIDE - r), 0), dy = Math.max(r - y - 0.5, y + 0.5 - (SIDE - r), 0)
  if (x < 0 || y < 0 || x >= SIDE || y >= SIDE || Math.hypot(dx, dy) > r) return null
  const u = (SIDE - x - 0.5) / SIDE, v = (SIDE - y - 0.5) / SIDE
  if (u < 0.3 && v < 0.3) return REMEMBERS
  const teeth = [[0.395, 0.06], [0.275, 0.275], [0.06, 0.395]].some(([a, b]) => Math.hypot(u - a, v - b) < 0.175)
  return teeth || Math.hypot(u, v) < 0.4 ? BITTEN : STAYS
}

/** Bits that nobody can see are left out. The rest of the number floats around loosely. */
export function homes() {
  const out = []
  for (let x = 0; x < SIDE; x++) for (let y = 0; y < SIDE; y++) for (let z = 0; z < LAYERS; z++) {
    const own = part(x, y)
    if (own === null) continue
    const edge = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => part(x + a, y + b) !== own)
    if (z > 0 && z < LAYERS - 1 && (!edge || own === BITTEN)) continue
    out.push((x - (SIDE - 1) / 2) / SIDE, (y - (SIDE - 1) / 2) / SIDE, (z - (LAYERS - 1) / 2) / SIDE, own)
  }
  while (out.length < COUNT * 4) out.push(0, 0, 0, LOOSE)
  return new Float32Array(out)
}

/** Numbers that look random and are the same on each visit. */
export function seeds(count) {
  let state = 7
  return Float32Array.from({ length: count * 4 }, () => {
    state = (state * 48271) % 2147483647
    return state / 2147483647
  })
}
