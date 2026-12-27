// Builds the website: node website/build.mjs [--url https://example.com/] [--out folder] [--released]
import { createHash } from 'node:crypto'
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { article } from './lib/article.mjs'
import { layout } from './lib/layout.mjs'
import { DEFAULT_URL, RELEASED } from './lib/site.mjs'
import { llms, manifest, robots, sitemap } from './lib/texts.mjs'
import { home } from './pages/home.mjs'

const MARK = 'brand/oncebit-symbol.svg'
const here = fileURLToPath(new URL('.', import.meta.url))
const local = name => readFileSync(join(here, name), 'utf8')

const smaller = css => css.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\s+/g, ' ').replace(/ ?([{};,>]) ?/g, '$1').replace(/;}/g, '}').trim()
/** One file for the browser: the modules in this order, without their import lines, and the shaders as text. */
function scene() {
  const read = name => local(`scripts/scene/${name}`)
  const shaders = Object.fromEntries(['bits.vert', 'bits.frag', 'wall.vert', 'wall.frag'].map(name => [name, read(name).replace(/\/\/ .*$/gm, '').replace(/\n\s*/g, '\n').replace(/\n+/g, '\n')]))
  const code = ['math', 'bits', 'paint', 'looks', 'pace', 'still', 'main'].map(name => read(`${name}.js`).replace(/^import .*$/gm, '').replace(/^export /gm, '')).join('\n')
  return `const SHADERS = ${JSON.stringify(shaders)}\n${script(code)}\n`
}
const script = js => js.split('\n').map(line => line.trim()).filter(line => line && !line.startsWith('// ')).join('\n')

/** The site address decides all links, so the same files fit a project page and an own domain. */
export function build({ url = DEFAULT_URL, released = RELEASED, out = join(here, 'dist') } = {}) {
  if (!/^https?:\/\/[^?#]+\/$/.test(url)) throw new Error(`The address must be complete and end with a slash: ${url}`)
  const site = { url, base: new URL(url).pathname, released }
  const style = (...names) => smaller(names.map(name => local(`styles/${name}.css`)).join('\n')).replace(/url\((?=fonts|brand)/g, `url(${site.base}`)
  const css = { home: style('base', 'code', 'home', 'home-parts'), page: style('base', 'code', 'page') }
  const js = script(['copy', 'menu', 'contents'].map(name => local(`scripts/${name}.js`)).join('\n')), bits = scene()
  site.scene = `${site.base}scene.js?v=${createHash('sha256').update(bits).digest('hex').slice(0, 8)}`

  const names = readdirSync(join(here, 'content'), { recursive: true }).map(name => name.replaceAll('\\', '/')).filter(name => name.endsWith('.md')).sort()
  const pages = [home(site), ...names.map(name => article(site, name, local(`content/${name}`)))]

  if (existsSync(out) && readdirSync(out).length && !(existsSync(join(out, MARK)) && existsSync(join(out, 'llms.txt')))) throw new Error(`${out} is not an older build of the site, so nothing in it was changed.`)
  rmSync(out, { recursive: true, force: true })
  cpSync(join(here, 'public'), out, { recursive: true })
  const write = (name, text) => {
    mkdirSync(dirname(join(out, name)), { recursive: true })
    writeFileSync(join(out, name), text)
  }
  for (const page of pages) {
    const kind = page.path === '' ? 'home' : 'page'
    write(page.path === '' || page.path.endsWith('/') ? `${page.path}index.html` : page.path, layout(site, page, { css: css[kind], js }))
  }
  write('scene.js', bits)
  write('sitemap.xml', sitemap(site, pages))
  write('robots.txt', robots(site))
  write('llms.txt', llms(site, pages))
  write('site.webmanifest', manifest(site))
  return { pages, out }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const option = name => (process.argv.includes(name) ? process.argv[process.argv.indexOf(name) + 1] : undefined)
  const address = option('--url')
  const { pages, out } = build({
    url: address && (address.endsWith('/') ? address : `${address}/`),
    out: option('--out') && resolve(option('--out')),
    released: process.argv.includes('--released') || undefined,
  })
  console.log(`${pages.length} pages in ${out}`)
}
