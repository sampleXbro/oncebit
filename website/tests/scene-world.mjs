// A browser made of paper: enough of a page and of WebGL to run scene.js, with a clock that the test moves.
import { createContext, runInContext } from 'node:vm'

const HEIGHT = 900, WIDTH = 1440

/** Runs the scene on a page with these stages, given as [shape, tone, top]. */
export function world(code, stages, { calm = false, touch = false, saved = null, broken = false, contents = 5000 } = {}) {
  const heard = {}, draws = [], uniforms = {}
  const listen = name => (type, call) => { (heard[`${name} ${type}`] ??= []).push(call) }
  const page = { now: 1000, late: 0, scroll: 0, draws, uniforms, asked: [], broken, pictures: [], stored: saved }
  const watchers = new Set()
  const at = (top, height) => ({ top: top - page.scroll, bottom: top + height - page.scroll, left: 0, right: WIDTH, width: 400, height })
  const node = (name, more) => ({ style: { setProperty() {} }, dataset: {}, addEventListener: listen(name), getBoundingClientRect: () => at(0, contents), ...more })
  const gl = new Proxy({}, {
    get: (own, name) => {
      if (name in own) return own[name]
      if (name === 'getProgramParameter') return (made, what) => (what === 'ACTIVE_UNIFORMS' ? 2 : !page.broken)
      if (name === 'getActiveUniform') return (made, i) => ({ name: ['uGroups[0]', 'uMix'][i] })
      if (name === 'getUniformLocation') return (made, what) => what
      if (name === 'getAttachedShaders') return () => []
      if (name === 'getProgramInfoLog') return () => 'link failed'
      if (name === 'drawArraysInstanced') return () => draws.push(page.now)
      if (/^uniform/.test(name)) return (place, ...value) => { uniforms[place.replace('[0]', '')] = value.at(-1) }
      if (/^[a-z]/.test(name)) return () => ({})
      return name
    },
  })
  const canvas = node('canvas', { clientWidth: WIDTH, clientHeight: HEIGHT, width: 0, height: 0, getContext: () => gl })
  const button = node('button', { hidden: true, ariaPressed: 'false' })
  // A finished picture of one stage. `drawn` counts how often it was made.
  const picture = () => {
    const made = { style: {}, drawn: 0, getContext: () => ({ drawImage: () => { made.drawn++ } }), remove: () => { page.pictures.splice(page.pictures.indexOf(made), 1) } }
    return made
  }
  const boxes = stages.map(([shape, tone, top]) => node('stage', { dataset: { shape, tone }, append: made => { page.pictures.push(Object.assign(made, { shape })) }, closest: () => node('section', { nextElementSibling: null, getBoundingClientRect: () => at(top - 100, 800) }), getBoundingClientRect: () => at(top, 400) }))
  const rows = [1, 2].map(i => node(`row${i}`, { dataset: { group: String(i) } }))
  const root = node('root', { className: '', clientWidth: WIDTH }), media = {}
  const document = { documentElement: root, hidden: false, createElement: picture, querySelector: name => ({ '.scene': canvas, '.pause': button })[name] ?? null, querySelectorAll: name => (name === '.stage' ? boxes : name === '[data-group]' ? rows : []) }
  const inside = createContext({
    document,
    devicePixelRatio: 1, performance: { now: () => page.now },
    matchMedia: query => (media[query] = node(`media ${query}`, { matches: (calm && query.includes('reduce')) || (touch && query === '(pointer: coarse)') })),
    requestAnimationFrame: call => { page.asked.push(call); return 7 }, cancelAnimationFrame: () => { page.asked = [] },
    addEventListener: listen('window'), localStorage: { getItem: () => page.stored, setItem: (_, value) => { page.stored = value } },
    ResizeObserver: class { constructor(call) { this.call = call } observe() { this.call() } }, // The margin is one window on each side, as in the scene.
    IntersectionObserver: class {
      constructor(call) { this.call = call; this.seen = new Set(); watchers.add(this) }
      observe(box) { this.seen.add(box) }
      unobserve(box) { this.seen.delete(box) }
      disconnect() { this.seen.clear() }
      look() {
        const entries = [...this.seen].map(target => ({ target, isIntersecting: target.getBoundingClientRect().top < 2 * HEIGHT && target.getBoundingClientRect().bottom > -HEIGHT }))
        if (entries.length) this.call(entries, this)
      }
    },
  })
  runInContext(code, inside)
  return Object.assign(page, {
    canvas, root, inside, media, button,
    /** The browser tells the observers what is near. */
    look: () => { for (const one of watchers) one.look() },
    /** Something happens in the page. */
    fire: (name, event = {}) => { for (const call of [...heard[name] ?? []]) call({ preventDefault() {}, ...event }) },
    /** Shows `count` pictures, one each `step` milliseconds. The browser may give a picture a time that is `late`. */
    show: (count, step = 1000 / 60) => {
      for (let i = 0; i < count && page.asked.length; i++) {
        page.now += step
        for (const call of page.asked.splice(0)) call(page.now - page.late)
      }
    },
  })
}
