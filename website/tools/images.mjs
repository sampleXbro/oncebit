// Writes the logo files, the icons and the share image into public/. Run it after a change of lib/brand.mjs:
//   CHROME="/path/to/chrome" node website/tools/images.mjs
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { INK, LOGO, YELLOW, logo, symbol, tile } from '../lib/brand.mjs'
import { build } from '../build.mjs'
import { share } from './share.mjs'

const out = name => fileURLToPath(new URL(`../public/${name}`, import.meta.url))
const chrome = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const work = mkdtempSync(join(tmpdir(), 'oncebit-images-'))
const svg = (box, body, extra = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}"${extra}>${body}</svg>`

function picture(html, width, height, { transparent = false, scene = false } = {}) {
  const page = join(work, 'page.html'), image = join(work, 'page.png')
  writeFileSync(page, `<!doctype html><meta charset="utf-8"><style>html,body{margin:0;overflow:hidden}svg{display:block}</style>${html}`)
  const flags = ['--headless=new', '--hide-scrollbars', '--no-first-run', '--force-device-scale-factor=1', '--virtual-time-budget=3000']
  // The scene needs the graphics chip, and with reduced motion it draws one still picture.
  flags.push(scene ? '--force-prefers-reduced-motion' : '--disable-gpu')
  if (transparent) flags.push('--default-background-color=00000000')
  execFileSync(chrome, [...flags, `--user-data-dir=${join(work, 'profile')}`, `--window-size=${width},${height}`, `--screenshot=${image}`, pathToFileURL(page).href], { stdio: 'ignore', timeout: 60_000 })
  return readFileSync(image)
}

const icon = (size, options) => picture(svg('0 0 64 64', tile(options), ` width="${size}" height="${size}"`), size, size, { transparent: true })

/** An .ico file that holds PNG images. */
function ico(sizes) {
  const images = sizes.map(size => icon(size, {}))
  const head = Buffer.alloc(6 + 16 * sizes.length)
  head.writeUInt16LE(1, 2)
  head.writeUInt16LE(sizes.length, 4)
  let offset = head.length
  images.forEach((image, i) => {
    const at = 6 + 16 * i
    head.writeUInt8(sizes[i], at)
    head.writeUInt8(sizes[i], at + 1)
    head.writeUInt16LE(1, at + 4)
    head.writeUInt16LE(32, at + 6)
    head.writeUInt32LE(image.length, at + 8)
    head.writeUInt32LE(offset, at + 12)
    offset += image.length
  })
  return Buffer.concat([head, ...images])
}

const label = ' role="img" aria-label="Oncebit"'
const size = ` width="${LOGO.width}" height="${LOGO.height}"`
writeFileSync(out('brand/oncebit-logo-light.svg'), svg(LOGO.box, logo(INK, INK), size + label))
writeFileSync(out('brand/oncebit-logo-dark.svg'), svg(LOGO.box, logo('#fff', YELLOW), size + label))
writeFileSync(out('brand/oncebit-symbol.svg'), svg('0 0 84 84', symbol(INK, INK), ` width="84" height="84"${label}`))
writeFileSync(out('favicon.svg'), svg('0 0 64 64', tile({}), label))
const wide = 1200, high = Math.round((wide * LOGO.height) / LOGO.width)
writeFileSync(out('brand/oncebit-logo.png'), picture(`<div style="background:#fff;padding:60px">${svg(LOGO.box, logo(INK, INK), ` width="${wide - 120}"`)}</div>`, wide, high + 120 - 20))
writeFileSync(out('favicon.ico'), ico([16, 32, 48]))
const large = { draw: symbol, scale: 0.64 }
writeFileSync(out('icon-192.png'), icon(192, large))
writeFileSync(out('icon-512.png'), icon(512, large))
writeFileSync(out('icon-maskable-512.png'), icon(512, { draw: symbol, scale: 0.5, radius: 0 }))
writeFileSync(out('apple-touch-icon.png'), icon(180, { draw: symbol, scale: 0.6, radius: 0 }))
const font = name => readFileSync(out(`fonts/${name}.woff2`)).toString('base64')
build({ out: join(work, 'site') })
const scene = readFileSync(join(work, 'site/scene.js'), 'utf8')
writeFileSync(out('og.png'), picture(share({ display: font('display'), text: font('text'), scene }), 1200, 630, { scene: true }))
rmSync(work, { recursive: true, force: true })
