// The scene behind the page. Each .stage names a shape. When the next stage comes near, the bits fly there.
// Without movement still.js gives each stage a finished picture.
import { SHAPES, look } from './looks.js'
import { clamp, fly, follow, mix, seconds, turn } from './math.js'
import { pace } from './pace.js'
import { painter } from './paint.js'
import { stills } from './still.js'

const FAR = 1.9 // distance of the camera, in heights of the window
const FIELD = 5, COPIES = 6 // the kinds that change without movement
const POINTS = 6e6 // more points in one picture cost a lot and look the same

function scene(canvas, shaders) {
  const root = document.documentElement
  // Without a fast graphics chip the page keeps its still pictures.
  const gl = canvas.getContext('webgl2', { antialias: true, powerPreference: 'high-performance', failIfMajorPerformanceCaveat: true })
  if (!gl) return void (root.className = 'flat')
  let paint
  try { paint = painter(gl, shaders) } catch { return void (root.className = 'flat') }
  const stages = [...document.querySelectorAll('.stage')].map(box => ({ box, page: box.closest('.yellow, .ink, .white'), ...look(box.dataset) }))
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  const pointer = { x: 0, y: 0, power: 0, goal: 0 }, pick = { at: [99, 99], rise: 0, goal: 0, age: 9 }
  const groups = [0, 0, 0, 0, 0, 0]
  // The button in the menu stops and starts the movement, and the browser remembers it. A phone or tablet saves its battery
  // until somebody starts it. The finger tells the device: a narrow window on a computer has a mouse.
  const button = document.querySelector('.pause')
  let stopped = matchMedia('(pointer: coarse)').matches
  try { stopped = { yes: true, no: false }[localStorage.getItem('still')] ?? stopped } catch { /* storage is switched off */ }
  const still = () => calm.matches || stopped
  let time = 0, before = 0, flow = null, frame = 0, width = 0, height = 0, ratio = 1, group = 0, quality = 1
  const watch = pace()

  const measure = () => {
    width = canvas.clientWidth; height = canvas.clientHeight
    ratio = Math.min(devicePixelRatio || 1, width < 700 ? 2 : 1.75, Math.sqrt(POINTS / (width * height))) * quality
    canvas.width = Math.round(width * ratio); canvas.height = Math.round(height * ratio)
  }
  const spot = ({ box, wide, tall }) => {
    const { left, top, width: w, height: h } = box.getBoundingClientRect()
    return { x: left + w / 2 - width / 2, y: height / 2 - top - h / 2, size: wide ? w : tall ? h : Math.min(w, h) }
  }
  // The stage the bits belong to. It changes at once, and the flight takes its own time: bits never rest behind a text.
  const goal = spots => {
    let i = 0
    while (i < spots.length - 1 && spots[i + 1].y > 0) i++
    if (i === spots.length - 1 || spots[i].y < 0) return i
    return i + (spots[i].y / (spots[i].y - spots[i + 1].y) > 0.42 ? 1 : 0)
  }
  const pose = (stage, { x, y, size }, lean = 0, sway = 0) =>
    ({ ...stage, turn: turn(stage.tilt[0] - lean * (pointer.y / height) * 0.25, stage.tilt[1] + sway * stage.sway + lean * (pointer.x / width) * 0.5), slot: [x, y, 0, size] })
  // A section can lie over the end of the one before it, and then no shadow may fall on it.
  const visible = page => {
    const { top, bottom } = page.getBoundingClientRect(), next = page.nextElementSibling
    return { top, bottom: next ? Math.min(bottom, next.getBoundingClientRect().top) : bottom }
  }
  // Tells the page where the rule that stands up has its top, so the answer can stand there too.
  const label = ({ box, turn: m, slot }, { left, top }) => {
    const [x, z] = pick.at.map(part => part / 47), y = 0.23
    const [px, py, pz] = [0, 1, 2].map(k => (m[k] * x + m[k + 3] * y + m[k + 6] * z) * slot[3] + slot[k])
    const near = (height * FAR) / (height * FAR - pz)
    box.style.setProperty('--x', `${(px * near - left).toFixed(1)}px`)
    box.style.setProperty('--y', `${(-py * near - top).toFixed(1)}px`)
  }
  // One finished picture. The camera looks at the middle of its frame.
  const pictures = stills(canvas, stages, (stage, frame, fine) => {
    const place = stage.box.getBoundingClientRect(), { top, bottom } = visible(stage.page), size = spot(stage).size, { ground, sky } = stage.tone
    const x = place.left + place.width / 2 - frame.left - frame.width / 2, one = pose(stage, { x, y: 0, size })
    paint({
      width: frame.width, height: frame.height, ratio: fine, far: height * FAR, a: one, b: one, mix: 0, time: 0, bite: 1, groups: groups.map((_, k) => +(k > 0 && group === k)),
      pointer: [0, 0, 1, 0], pick: [...pick.at, pick.goal, 9],
      look: { ground, sky, pages: [{ box: { top: top - frame.top, bottom: bottom - frame.top }, tone: stage.tone }], reach: size * 0.86, back: size * 0.3, middle: [x, 0, 0] },
    })
    if (stage.kind === FIELD) label(one, { left: x - place.width / 2, top: -place.height / 2 })
  })

  function draw(now) {
    frame = 0 // first, so an error in one picture cannot stop the next ones
    const span = seconds(now, before), fine = watch((now - before) / 1000)
    before = now
    if (fine !== quality) { quality = fine; measure() }
    time += span
    const spots = stages.map(spot), wanted = goal(spots)
    flow = flow === null ? wanted : fly(flow, wanted, span)
    pointer.power = follow(pointer.power, pointer.goal, span * 6)
    pick.rise = follow(pick.rise, pick.goal, span * 7)
    pick.age += span
    for (let k = 1; k < 6; k++) groups[k] = follow(groups[k], +(group === k), span * 8)

    const i = Math.min(Math.floor(flow), stages.length - 1), j = Math.min(i + 1, stages.length - 1)
    const sway = Math.sin(time * 0.45), start = clamp(time / 1.7)
    let a = pose(stages[i], spots[i], pointer.power, sway), b = pose(stages[j], spots[j], pointer.power, sway), part = i === j ? 0 : flow - i
    if (start < 1 && i === 0 && part < 0.01) { b = a; a = { ...a, ...SHAPES.chaos }; part = start }
    const seen = ({ slot }) => Math.abs(slot[1]) < height / 2 + slot[3] * 0.7
    const shown = seen(a) || (part > 0 && seen(b)), e = clamp(part * 1.2 - 0.1)
    const both = name => a.tone[name].map((value, k) => mix(value, b.tone[name][k], e)), size = mix(a.slot[3], b.slot[3], e)
    if (shown) paint({
      width, height, ratio, far: height * FAR, a, b, mix: part, time, bite: clamp((time - 1.75) / 0.9), groups,
      pointer: [pointer.x, pointer.y, Math.min(150, width * 0.2), pointer.power], pick: [...pick.at, pick.rise, pick.age],
      look: { ground: both('ground'), sky: both('sky'), pages: [...new Set([a.page, b.page])].map(page => ({ box: visible(page), tone: a.page === page ? a.tone : b.tone })), reach: size * 0.86, back: size * 0.3, middle: [0, 1, 2].map(k => mix(a.slot[k], b.slot[k], e)) },
    })
    else gl.clear(gl.COLOR_BUFFER_BIT)
    for (const one of [a, b]) if (shown && one.kind === FIELD) {
      const { left, top } = one.box.getBoundingClientRect()
      label(one, { left: left - width / 2, top: top - height / 2 })
    }
    // Nothing to see and nothing on its way: sleep until the page moves.
    if (!document.hidden && (shown || Math.abs(wanted - flow) > 0.002)) frame = requestAnimationFrame(draw)
  }
  function wake() {
    if (frame || still()) return
    before = performance.now()
    frame = requestAnimationFrame(draw)
  }
  /** From movement to pictures or back. */
  const settle = () => {
    if (still()) { cancelAnimationFrame(frame); frame = 0; canvas.style.visibility = 'hidden'; pictures.start(); return }
    pictures.stop(); canvas.style.visibility = ''
    measure(); wake()
  }
  // The shapes of this kind look different from now on.
  const change = kind => { if (still()) pictures.renew(kind); else wake() }

  addEventListener('scroll', wake, { passive: true })
  addEventListener('visibilitychange', wake)
  addEventListener('pointermove', event => {
    pointer.x = event.clientX - width / 2; pointer.y = height / 2 - event.clientY
    pointer.goal = event.pointerType === 'mouse' ? 1 : 0
    wake()
  }, { passive: true })
  root.addEventListener('pointerleave', () => { pointer.goal = 0 })
  canvas.addEventListener('webglcontextlost', event => { event.preventDefault(); cancelAnimationFrame(frame); frame = 1; root.className = 'flat' })
  canvas.addEventListener('webglcontextrestored', () => {
    try { paint = painter(gl, shaders) } catch { return }
    frame = 0; root.className = ''
    settle()
  })
  const resize = () => { measure(); settle() }
  new ResizeObserver(resize).observe(canvas)
  // A window can move to a screen with another number of points and keep its size.
  const screen = () => matchMedia(`(resolution: ${devicePixelRatio}dppx)`).addEventListener('change', () => { resize(); screen() }, { once: true })
  screen()

  // The four examples on the home page. The numbers are places on the field, counted from its middle.
  const RULES = [[-3, 5], [-1, 9], [-3, 5], null]
  const choose = () => {
    const at = RULES[document.querySelector('.try :checked').value]
    pick.goal = at ? 1 : 0
    if (at) Object.assign(pick, { at, rise: 0, age: 0 })
    change(FIELD)
  }
  if (button) {
    const show = () => { button.hidden = calm.matches; button.ariaPressed = stopped }
    button.addEventListener('click', () => {
      stopped = !stopped
      try { localStorage.setItem('still', stopped ? 'yes' : 'no') } catch { /* works for this page only */ }
      show(); settle()
    })
    calm.addEventListener('change', () => { show(); settle() })
    show()
  }
  const form = document.querySelector('.try')
  if (form) {
    form.addEventListener('change', choose)
    if (still()) choose()
    // The first rule stands up when the field comes into view.
    else new IntersectionObserver(([entry], watch) => { if (entry.isIntersecting) { watch.disconnect(); choose() } }, { threshold: 0.5 }).observe(form)
  }
  for (const row of document.querySelectorAll('[data-group]')) {
    for (const name of ['pointerenter', 'focusin']) row.addEventListener(name, () => { group = +row.dataset.group; change(COPIES) })
    for (const name of ['pointerleave', 'focusout']) row.addEventListener(name, () => { group = 0; change(COPIES) })
  }
}
scene(document.querySelector('.scene'), SHADERS)
