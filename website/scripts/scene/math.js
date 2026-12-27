// The little mathematics that the scene needs. Matrices are lists in column order, as WebGL wants them.
export const mix = (a, b, t) => a + (b - a) * t
/** Comes closer to `goal`, fast at first, the same way at each frame rate. */
export const follow = (value, goal, speed) => mix(value, goal, 1 - Math.exp(-speed))
export const clamp = (value, low = 0, high = 1) => Math.min(high, Math.max(low, value))
/** The time between two pictures. It is never negative, and a pause counts as one short step. */
export const seconds = (now, before) => clamp((now - before) / 1000, 0, 0.05)
/** One flight takes about a second. After a jump over many stages only the last part of the way is flown. */
export const fly = (from, to, span) => clamp(to, clamp(from, to - 1.5, to + 1.5) - span * 1.05, clamp(from, to - 1.5, to + 1.5) + span * 1.05)
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
export const unit = v => v.map(part => part / Math.hypot(...v))

export function multiply(a, b) {
  const out = new Float32Array(16)
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let i = 0; i < 4; i++) out[c * 4 + r] += a[i * 4 + r] * b[c * 4 + i]
  return out
}

/** One unit is one CSS pixel at z = 0, with the middle of the window as origin. */
export function camera(width, height, distance) {
  const near = distance * 0.2, far = distance * 4
  return new Float32Array([(2 * distance) / width, 0, 0, 0, 0, (2 * distance) / height, 0, 0, 0, 0, (near + far) / (near - far), -1, 0, 0, (2 * near * far) / (near - far) - (distance * (near + far)) / (near - far), distance])
}

/** What a lamp sees that shines from `way` on a ball around `middle`. */
export function lamp(way, middle, reach) {
  const z = way, x = unit(cross([0, 1, 0], z)), y = cross(z, x)
  const from = middle.map((part, i) => part + z[i] * reach * 2)
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
  const look = [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, from), -dot(y, from), -dot(z, from), 1]
  const box = [1 / reach, 0, 0, 0, 0, 1 / reach, 0, 0, 0, 0, -1 / (2 * reach), 0, 0, 0, -1, 1]
  return multiply(box, look)
}

/** Turns around x, then y, then z. */
export function turn(x, y, z = 0) {
  const [a, b, c, d, e, f] = [Math.cos(x), Math.sin(x), Math.cos(y), Math.sin(y), Math.cos(z), Math.sin(z)]
  return [c * e, a * f + b * d * e, b * f - a * d * e, -c * f, a * e - b * d * f, b * e + a * d * f, d, -b * c, a * c]
}

/** A cube with soft edges: 108 triangles, each corner point with its direction. */
export function cube(round = 0.17) {
  const at = [-0.5, -0.5 + round, 0.5 - round, 0.5], out = []
  const point = (axis, side, u, v) => {
    const p = [0, 0, 0]
    p[axis] = side; p[(axis + 1) % 3] = u; p[(axis + 2) % 3] = v
    const inner = p.map(part => clamp(part, -0.5 + round, 0.5 - round)), n = unit(p.map((part, i) => part - inner[i]))
    out.push(...inner.map((part, i) => part + n[i] * round), ...n)
  }
  for (let axis = 0; axis < 3; axis++) for (const side of [-0.5, 0.5]) for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) {
    const corners = [[at[i], at[j]], [at[i + 1], at[j]], [at[i + 1], at[j + 1]], [at[i], at[j + 1]]]
    const order = side > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]
    for (const k of order) point(axis, side, ...corners[k])
  }
  return new Float32Array(out)
}
