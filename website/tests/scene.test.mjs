import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'
import { after, test } from 'node:test'
import { build } from '../build.mjs'
import { COUNT } from '../scripts/scene/bits.js'
import { SHAPES, TONES, look } from '../scripts/scene/looks.js'
import { fly, seconds } from '../scripts/scene/math.js'
import { pace } from '../scripts/scene/pace.js'
import { world } from './scene-world.mjs'

const out = mkdtempSync(join(tmpdir(), 'oncebit-scene-'))
after(() => rmSync(out, { recursive: true, force: true }))
const { pages } = build({ out })
const html = path => readFileSync(join(out, path === '404.html' ? path : `${path}index.html`), 'utf8')
const code = readFileSync(join(out, 'scene.js'), 'utf8')
const stages = path => [...html(path).matchAll(/<div class="stage" data-shape="([^"]*)" data-tone="([^"]*)">/g)].map(m => [m[1], m[2]])

test('the scene is one small file that a browser can read', async () => {
  // As a module, without its last line, which starts the scene. Two functions with one name would fail here.
  const [module, start] = [code.trimEnd().split('\n').slice(0, -1).join('\n'), code.trimEnd().split('\n').at(-1)]
  assert.equal(start, "scene(document.querySelector('.scene'), SHADERS)")
  await import(`data:text/javascript,${encodeURIComponent(module)}`)
  assert.doesNotMatch(code, /^\s*(import|export) /m)
  assert.ok(gzipSync(code).length < 12_500, `${gzipSync(code).length} bytes`)
  for (const { path } of pages) assert.match(html(path), /<script type="module" src="[^"]*scene\.js\?v=[0-9a-f]{8}" onerror="document\.documentElement\.className='flat'"><\/script>/, path)
})

test('every page has places for the scene, with shapes and tones that exist', () => {
  assert.deepEqual(stages('').map(([shape]) => shape), ['logo', 'fail', 'rule', 'open', 'field', 'rule', 'copies', 'merge', 'lock', 'line', 'logo'])
  const used = new Set()
  for (const { path } of pages) {
    const found = stages(path)
    assert.equal(found.length, path === '' ? 11 : 1, path)
    for (const [shape, tone] of found) {
      assert.ok(shape in SHAPES && tone in TONES, `${path}: ${tone} ${shape}`)
      used.add(shape)
    }
  }
  assert.deepEqual([...used, 'chaos'].sort(), Object.keys(SHAPES).sort(), 'no shape without a use')
})

test('each shape has its own number and complete colours', () => {
  const kinds = Object.values(SHAPES).map(shape => shape.kind)
  assert.deepEqual(kinds, kinds.map((_, i) => i))
  for (const shape of Object.keys(SHAPES)) for (const tone of Object.keys(TONES)) {
    const made = look({ shape, tone })
    for (const colour of [made.body, made.mark, made.tone.ground, made.tone.sky, made.tone.tint]) assert.ok(colour.length === 3 && colour.every(part => part >= 0 && part <= 1))
  }
  assert.equal(COUNT, 2197)
})

test('a flight ends after about a second and never goes too far', () => {
  const time = (from, to, rate) => {
    let at = from, frames = 0
    while (at !== to) {
      const next = fly(at, to, 1 / rate)
      assert.ok(Math.abs(to - next) < Math.abs(to - at) && Math.sign(to - next) !== -Math.sign(to - from), `${at} ${next}`)
      at = next; frames++
    }
    return frames / rate
  }
  for (const rate of [30, 60, 120]) {
    assert.ok(Math.abs(time(0, 1, rate) - 0.95) < 0.05, `${rate}: ${time(0, 1, rate)}`)
    assert.ok(Math.abs(time(9, 0, rate) - 1.43) < 0.05, `${rate}: ${time(9, 0, rate)}`)
  }
})

test('everybody can stop the movement', () => {
  for (const { path } of pages) assert.equal(html(path).split('<button class="pause" type="button" hidden aria-pressed="false" aria-label="Stop the animation"></button>').length, 2, path)
  assert.match(code, /querySelector\('\.pause'\)/)
})

test('the first picture after a sleep moves nothing backwards', () => {
  // The browser can give a picture a time that is a little older than the moment that asked for it.
  assert.deepEqual([seconds(1000, 1004), seconds(1016, 1000), seconds(9000, 1000)], [0, 0.016, 0.05])
  for (const at of [0, 3, 10]) assert.equal(fly(at, at, seconds(1000, 1004)), at)
})

test('without the scene the page shows still pictures', () => {
  for (const { path } of pages) {
    const text = html(path)
    assert.match(text, /^<!doctype html>\n<html lang="en" class="flat">/, path)
    assert.match(text, /<script>document\.documentElement\.className=''<\/script>/, path)
    assert.match(text, /\.flat [^{]*\.stage\{[^}]*url\([^)]*brand\/oncebit-symbol\.svg\)/, path)
  }
})

test('the scene sleeps out of view and is there again after the way back', () => {
  const page = world(code, [['logo', 'yellow', 200]])
  page.show(200)
  assert.ok(page.draws.length > 300, 'it moves while it is in view')
  page.scroll = 3000; page.fire('window scroll'); page.show(200)
  assert.equal(page.asked.length, 0, 'it sleeps')
  for (const scroll of [3100, 3200, 0]) { page.late = 20; page.scroll = scroll; page.fire('window scroll'); page.show(1) }
  const before = page.draws.length
  page.late = 0; page.show(10)
  assert.equal(page.draws.length - before, 20, 'two draws for each picture: the shadow and the bits')
})

test('one mistake in a picture does not stop the scene for good', () => {
  const page = world(code, [['logo', 'yellow', 200]])
  page.show(5)
  const wrong = page.canvas.getContext()
  Object.defineProperty(wrong, 'clear', { value: () => { throw new Error('once') }, configurable: true })
  assert.throws(() => page.show(1), /once/)
  delete wrong.clear
  page.fire('window scroll'); page.show(3)
  assert.equal(page.asked.length, 1, 'it goes on')
})

test('a scene that cannot start leaves the still pictures', () => {
  const page = world(code, [['logo', 'yellow', 200]], { broken: true })
  assert.equal(page.root.className, 'flat')
  assert.equal(page.asked.length, 0)
  const lost = world(code, [['logo', 'yellow', 200]])
  lost.show(5); lost.fire('canvas webglcontextlost')
  assert.equal(lost.root.className, 'flat')
  lost.broken = true; lost.fire('canvas webglcontextrestored')
  assert.equal(lost.root.className, 'flat')
  lost.broken = false; lost.fire('canvas webglcontextrestored')
  assert.equal(lost.root.className, '')
  const before = lost.draws.length
  lost.show(5)
  assert.equal(lost.draws.length - before, 10)
})

test('an agent is shown at once when the movement is off', () => {
  for (const calm of [false, true]) {
    const page = world(code, [['copies', 'white', 200]], { calm })
    page.look(); page.show(5); page.fire('row1 pointerenter'); page.show(calm ? 1 : 120)
    assert.ok(Math.abs(page.uniforms.uGroups[1] - 1) < 0.001, `calm ${calm}: ${page.uniforms.uGroups}`)
  }
})

test('the canvas follows the screen and stays under six million points', () => {
  const page = world(code, [['logo', 'yellow', 200]])
  assert.deepEqual([page.canvas.width, page.canvas.height], [1440, 900])
  page.inside.devicePixelRatio = 1.5
  page.fire('media (resolution: 1dppx) change')
  assert.deepEqual([page.canvas.width, page.canvas.height], [2160, 1350])
  Object.assign(page.canvas, { clientWidth: 3840, clientHeight: 2160 })
  page.fire('media (resolution: 1.5dppx) change')
  assert.ok(page.canvas.width * page.canvas.height <= 6_010_000 && page.canvas.width * page.canvas.height > 5_900_000)
})

test('a slow chip gets a coarser scene, a slow screen does not', () => {
  // `cost` says how long a picture takes at each quality, in milliseconds.
  const run = (cost, seconds) => {
    const next = pace(), seen = [1]
    let quality = 1
    for (let time = 0; time < seconds * 1000;) {
      const step = cost(quality, time)
      time += step; quality = next(step / 1000)
      if (quality !== seen.at(-1)) seen.push(quality)
    }
    return seen
  }
  assert.deepEqual(run(() => 16.7, 60), [1], 'a normal screen')
  assert.deepEqual(run(() => 8.3, 60), [1], 'a fast screen')
  assert.deepEqual(run(() => 33.3, 60), [1, 0.7, 1], 'a screen with 30 pictures in a second gets its points back')
  assert.deepEqual(run(quality => (quality > 0.8 ? 33.3 : 16.7), 60), [1, 0.7, 1, 0.7], 'one try to go up again')
  assert.deepEqual(run(quality => 100 * quality ** 2, 60), [1, 0.7, 0.5], 'a very slow chip')
  assert.deepEqual(run((_, time) => (time < 3000 ? 40 : 16.7), 60).at(-1), 1, 'a slow start is forgotten')
  assert.deepEqual(run((_, time) => (time % 2000 < 16 ? 3000 : 16.7), 60), [1], 'a pause is not slowness')
})

test('the shaders use no function outside its rules', () => {
  const shaders = ['bits.vert', 'bits.frag', 'wall.vert', 'wall.frag'].map(name => readFileSync(new URL(`../scripts/scene/${name}`, import.meta.url), 'utf8')).join('\n')
  // smoothstep with swapped edges is undefined, and so is pow with a base below zero.
  for (const [all, low, high] of shaders.matchAll(/smoothstep\((-?[\d.]+), (-?[\d.]+),/g)) assert.ok(+low < +high, all)
  for (const [all, base] of shaders.matchAll(/pow\((.*?), /g)) assert.match(base, /^(\.5 \+ \.5 \* sin|1\. - go$|clamp\(1\. - dot|c$)/, all)
})

// Three places: two within one window of the first view, one far below.
const LONG = [['logo', 'yellow', 200], ['fail', 'ink', 1400], ['field', 'ink', 4000]]

test('a phone gets finished pictures, and then nothing is drawn', () => {
  const page = world(code, LONG, { touch: true })
  page.look(); page.show(300)
  assert.deepEqual(page.pictures.map(one => [one.shape, one.drawn]), [['logo', 1], ['fail', 1]], 'only what is near')
  assert.equal(page.draws.length, 4, 'two draws for each picture: the shadow and the bits')
  assert.equal(page.asked.length, 0, 'no loop')
  assert.equal(page.canvas.style.visibility, 'hidden')
  for (let scroll = 0; scroll <= 1000; scroll += 20) {
    page.scroll = scroll
    page.fire('window scroll'); page.fire('window pointermove', { clientX: 5, clientY: 5, pointerType: 'touch' }); page.fire('window visibilitychange')
    page.look(); page.show(3)
  }
  assert.equal(page.draws.length, 4, 'scrolling and touching draw nothing')
  page.scroll = 3500; page.fire('window scroll'); page.look(); page.show(3)
  assert.deepEqual(page.pictures.map(one => [one.shape, one.drawn]), [['logo', 1], ['fail', 1], ['field', 1]])
  page.scroll = 0; page.fire('window scroll'); page.look(); page.show(3)
  assert.equal(page.draws.length, 6, 'the way back needs no new picture')
})

test('on a phone the button starts the movement, and stops it again', () => {
  const page = world(code, LONG, { touch: true })
  page.look()
  assert.deepEqual([page.button.hidden, page.button.ariaPressed], [false, true])
  page.fire('button click'); page.show(100)
  assert.deepEqual([page.button.ariaPressed, page.stored, page.pictures.length, page.canvas.style.visibility], [false, 'no', 0, ''])
  assert.ok(page.draws.length > 150, 'it moves')
  page.fire('button click'); page.look()
  const before = page.draws.length
  page.show(100); page.fire('window scroll'); page.show(100)
  assert.deepEqual([page.draws.length, page.asked.length, page.pictures.length, page.stored], [before, 0, 2, 'yes'])
})

test('the choice of the reader counts more than the device', () => {
  const moves = options => { const page = world(code, LONG, options); page.look(); page.show(50); return page.asked.length > 0 }
  assert.equal(moves({}), true, 'a computer, also with a narrow window')
  assert.equal(moves({ touch: true }), false)
  assert.equal(moves({ touch: true, saved: 'no' }), true, 'started by hand before')
  assert.equal(moves({ saved: 'yes' }), false, 'stopped by hand before')
  assert.equal(moves({ touch: true, saved: 'no', calm: true }), false, 'the setting of the system wins')
})

test('the CSS animations run only with a mouse and without reduced motion', () => {
  const css = ['base', 'code', 'home', 'home-parts', 'page'].map(name => readFileSync(new URL(`../styles/${name}.css`, import.meta.url), 'utf8')).join('\n')
  // What is left after the blocks that hold animations on purpose.
  let rest = css, found = 0
  for (;;) {
    const start = rest.indexOf('@media (prefers-reduced-motion: no-preference) and (pointer: fine) {')
    if (start < 0) break
    let at = rest.indexOf('{', start) + 1
    for (let depth = 1; depth; at++) depth += { '{': 1, '}': -1 }[rest[at]] ?? 0
    rest = rest.slice(0, start) + rest.slice(at); found++
  }
  assert.ok(found >= 4, `${found} blocks`)
  assert.deepEqual([...rest.matchAll(/animation[a-z-]*\s*:[^;}]*|@view-transition/g)].map(([text]) => text).filter(text => !/none/.test(text)), [])
})
