// Colours, light and pose of each shape.
const linear = hex => [1, 3, 5].map(at => (parseInt(hex.slice(at, at + 2), 16) / 255) ** 2.2)
const YELLOW = linear('#ffcf14'), INK = linear('#1d1127'), PALE = linear('#cfc5db'), DEEP = linear('#3a2550'), WHITE = linear('#ffffff')

// `ground` and `sky` light the bits from below and above. `tint` is the colour of the shadow on the page.
export const TONES = {
  yellow: { ground: [0.95, 0.55, 0.02], sky: [1, 0.93, 0.72], tint: [0.78, 0.38, 0], shadow: 0.62, body: YELLOW, mark: INK },
  ink: { ground: [0.05, 0.02, 0.09], sky: [0.34, 0.28, 0.5], tint: [0, 0, 0], shadow: 0, body: YELLOW, mark: YELLOW },
  white: { ground: [0.8, 0.76, 0.86], sky: [1, 1, 1], tint: [0.45, 0.38, 0.55], shadow: 0.34, body: PALE, mark: YELLOW },
}
// `wide`: the shape fills the width of its place and may be flatter than wide. `tall`: it fills the height.
export const SHAPES = {
  chaos: { kind: 0, tilt: [0, 0], sway: 0 },
  logo: { kind: 1, tilt: [0.2, -0.42], sway: 0.34 },
  fail: { kind: 2, tilt: [0.2, 0], sway: 1.2 },
  rule: { kind: 3, tilt: [0.5, 0.6], sway: 0.5 },
  open: { kind: 4, tilt: [0.42, 0.9], sway: 0.4 },
  field: { kind: 5, tilt: [0.66, 0.62], sway: 0.1, wide: true },
  copies: { kind: 6, tilt: [0.45, 0], sway: 0.1 },
  merge: { kind: 7, tilt: [0.25, 0.25], sway: 0.18, wide: true },
  line: { kind: 8, tilt: [0, 0], sway: 0, tall: true },
  lock: { kind: 9, tilt: [0.16, -0.5], sway: 0.3 },
}
const SPECIAL = { 'ink fail': { body: DEEP }, 'ink field': { body: DEEP }, 'yellow merge': { body: INK, mark: WHITE }, 'white line': { body: INK, tone: { ...TONES.white, shadow: 0 } }, 'white lock': { body: INK } }

export const look = ({ shape, tone }) => ({ ...SHAPES[shape], tone: TONES[tone], body: TONES[tone].body, mark: TONES[tone].mark, ...SPECIAL[`${tone} ${shape}`] })
