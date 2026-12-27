// How fine the scene is drawn. A slow graphics chip gets fewer points, so the movement stays smooth.
import { mix } from './math.js'

const STEPS = [1, 0.7, 0.5]

/** Call the result with the seconds since the last picture. It returns the part of the full number of points. */
export function pace() {
  let step = 0, cost = 0, age = 0, slow = 0, tried = false, done = false
  const go = to => { step = to; cost = age = 0 }
  return span => {
    // A longer time is a pause, not a slow picture.
    if (done || span <= 0 || span > 0.25) return STEPS[step]
    cost = cost ? mix(cost, span, 0.06) : span
    age += span
    if (age < 1) return STEPS[step]
    if (slow && cost > slow * 0.85) {
      // Fewer points did not help, so the screen sets the pace, for example to save power.
      done = true
      go(step - 1)
      return STEPS[step]
    }
    slow = 0
    if (cost > 0.025 && step < STEPS.length - 1) {
      const before = cost
      go(step + 1)
      slow = before
    } else if (step && !tried && cost < 0.018 && age > 8) {
      tried = true
      go(step - 1)
    }
    return STEPS[step]
  }
}
