// While nothing moves, each place has a finished picture of its own, and the page scrolls without any drawing.
const FINE = 1.5e6 // points of one picture

/** The part of the window that a shape, its loose bits and its shadow can reach: left, top, width and height. */
const room = ({ wide, tall }, { left, top, width, height }) => {
  const size = wide ? width : tall ? height : Math.min(width, height)
  const across = size * (tall ? 0.05 : 1.4), high = size * (tall ? 0.52 : wide ? 0.8 : 1.3)
  const x = left + width / 2, y = top + height / 2, start = Math.max(0, x - across)
  return { left: start, top: y - high, width: Math.min(document.documentElement.clientWidth, x + across) - start, height: high * 2 }
}

/** `shoot(stage, frame, ratio)` draws one stage on `canvas`. A picture is made once, when its place comes near. */
export function stills(canvas, stages, shoot) {
  const made = new Map()
  const take = stage => {
    const place = stage.box.getBoundingClientRect(), frame = room(stage, place), { left, top, width, height } = frame
    if (!(width > 0 && height > 0)) return
    const ratio = Math.min(devicePixelRatio || 1, 2, Math.sqrt(FINE / (width * height)))
    const picture = made.get(stage) ?? document.createElement('canvas')
    picture.width = canvas.width = Math.round(width * ratio); picture.height = canvas.height = Math.round(height * ratio)
    picture.style = `position:absolute;z-index:-1;pointer-events:none;left:${left - place.left}px;top:${top - place.top}px;width:${width}px;height:${height}px`
    shoot(stage, frame, ratio)
    picture.getContext('2d').drawImage(canvas, 0, 0)
    if (made.has(stage)) return
    made.set(stage, picture)
    picture.ariaHidden = 'true'
    stage.box.append(picture)
  }
  const watch = new IntersectionObserver(entries => {
    for (const { target, isIntersecting } of entries) if (isIntersecting) {
      watch.unobserve(target)
      take(stages.find(({ box }) => box === target))
    }
  }, { rootMargin: '100%' })
  return {
    /** Makes all pictures anew, each one when it is near. */
    start() { watch.disconnect(); for (const { box } of stages) watch.observe(box) },
    stop() { watch.disconnect(); for (const picture of made.values()) picture.remove(); made.clear() },
    /** The shapes of this kind look different now. */
    renew(kind) { for (const stage of made.keys()) if (stage.kind === kind) take(stage) },
  }
}
