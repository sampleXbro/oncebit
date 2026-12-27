import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, test } from 'node:test'
import { build } from '../build.mjs'

const PAGES = [
  '', '404.html', 'agents/', 'agents/claude-code/', 'agents/codex/', 'agents/cursor/', 'agents/gemini-cli/', 'agents/github-copilot/', 'agents/mcp-server/',
  'changelog/', 'compare/', 'docs/', 'docs/commands/', 'faq/', 'guides/', 'guides/agents-md-or-claude-md/', 'guides/claude-code-keeps-making-the-same-mistake/', 'guides/claude-md-too-long/',
  'guides/lessons-md-to-triggers/', 'guides/share-agent-memory-with-git/', 'how-it-works/', 'install/',
]
const FILES = [
  'apple-touch-icon.png', 'brand/oncebit-logo-dark.svg', 'brand/oncebit-logo-light.svg', 'brand/oncebit-logo.png', 'brand/oncebit-symbol.svg', 'favicon.ico', 'favicon.svg',
  'fonts/OFL-bricolage-grotesque.txt', 'fonts/OFL-figtree.txt', 'fonts/OFL-jetbrains-mono.txt', 'fonts/display.woff2', 'fonts/mono.woff2', 'fonts/text.woff2',
  'icon-192.png', 'icon-512.png', 'icon-maskable-512.png', 'llms.txt', 'og.png', 'robots.txt', 'scene.js', 'site.webmanifest', 'sitemap.xml',
]
const out = mkdtempSync(join(tmpdir(), 'oncebit site '))
after(() => rmSync(out, { recursive: true, force: true }))
const VARIANTS = [
  { name: 'project page', dir: join(out, 'a'), url: 'https://samplexbro.github.io/oncebit/', released: false },
  { name: 'own domain', dir: join(out, 'b'), url: 'https://example.dev/', released: true },
]
for (const site of VARIANTS) build({ url: site.url, released: site.released, out: site.dir })

const file = page => (page === '' || page.endsWith('/') ? `${page}index.html` : page)
const read = (site, name) => readFileSync(join(site.dir, name), 'utf8')
const all = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1])
const one = (text, pattern, what) => {
  const found = all(text, pattern)
  assert.equal(found.length, 1, `${what}: ${found.length}`)
  return found[0]
}
const plain = html => html.replace(/<\/?span[^>]*>/g, '')
const decode = text => text.replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&')

for (const site of VARIANTS) {
  const base = new URL(site.url).pathname
  const address = page => site.url + page

  test(`${site.name}: exactly these files`, () => {
    const found = readdirSync(site.dir, { recursive: true, withFileTypes: true }).filter(e => e.isFile())
      .map(e => join(e.parentPath, e.name).slice(site.dir.length + 1).replaceAll('\\', '/')).sort()
    assert.deepEqual(found, [...PAGES.map(file), ...FILES].sort())
  })

  test(`${site.name}: every page has its own title, description and address`, () => {
    const titles = new Set(), descriptions = new Set()
    for (const page of PAGES) {
      const html = read(site, file(page))
      const title = decode(one(html, /<title>([^<]*)<\/title>/g, `${page} title`))
      const description = decode(one(html, /<meta name="description" content="([^"]*)">/g, `${page} description`))
      assert.ok(title.length >= 20 && title.length <= 62, `${page}: title has ${title.length}: ${title}`)
      assert.ok(description.length >= 90 && description.length <= 160, `${page}: description has ${description.length}: ${description}`)
      assert.ok(title.includes('Oncebit'), `${page}: ${title}`)
      titles.add(title); descriptions.add(description)
      const canonical = all(html, /<link rel="canonical" href="([^"]*)">/g)
      const robots = all(html, /<meta name="robots" content="([^"]*)">/g)
      if (page === '404.html') {
        assert.deepEqual([canonical, robots], [[], ['noindex']])
        continue
      }
      assert.deepEqual([canonical, robots], [[address(page)], ['max-image-preview:large']], page)
      assert.equal(one(html, /<meta property="og:url" content="([^"]*)">/g, 'og:url'), address(page))
      assert.equal(one(html, /<meta property="og:image" content="([^"]*)">/g, 'og:image'), address('og.png'))
    }
    assert.deepEqual([titles.size, descriptions.size], [PAGES.length, PAGES.length])
  })

  test(`${site.name}: one h1, no skipped heading, no id twice`, () => {
    for (const page of PAGES) {
      const html = read(site, file(page))
      one(html, /<(h1)[ >]/g, `${page} h1`)
      let last = 0
      for (const level of all(html, /<h([1-6])[ >]/g).map(Number)) {
        assert.ok(level <= last + 1, `${page}: h${level} after h${last}`)
        last = level
      }
      const ids = all(html, / id="([^"]*)"/g)
      assert.equal(new Set(ids).size, ids.length, `${page}: ${ids.filter((id, i) => ids.indexOf(id) !== i)}`)
      assert.match(html, /^<!doctype html>\n<html lang="en"/)
    }
  })

  test(`${site.name}: every link inside the site has a target`, () => {
    const known = new Map(PAGES.map(page => [base + page, new Set(all(read(site, file(page)), / id="([^"]*)"/g))]))
    const linked = new Set()
    for (const page of PAGES) {
      const html = read(site, file(page))
      for (const raw of all(html, /(?:href|src)="([^"]*)"/g)) {
        const href = decode(raw)
        if (href.startsWith('https://') && !href.startsWith(site.url)) continue
        const target = new URL(href, address(page === '404.html' ? '' : page))
        const own = known.get(target.pathname)
        if (own) {
          assert.ok(!target.hash || own.has(target.hash.slice(1)), `${page}: ${href}`)
          if (target.pathname !== base + page) linked.add(target.pathname)
        } else assert.ok(FILES.includes(target.pathname.slice(base.length)), `${page}: ${href}`)
      }
      assert.doesNotMatch(html, /href="http:|src="http:|href=""|undefined|\[object|NaN|TODO/, page)
    }
    for (const page of PAGES) if (page !== '404.html') assert.ok(linked.has(base + page), `no page links to /${page}`)
  })

  test(`${site.name}: images say what they show, links out are safe`, () => {
    for (const page of PAGES) {
      const html = read(site, file(page))
      for (const [tag] of html.matchAll(/<img [^>]*>/g)) assert.match(tag, / alt="[^"]*".* width="\d+" height="\d+"/, `${page}: ${tag}`)
      for (const [tag] of html.matchAll(/<svg [^>]*>/g)) assert.match(tag, /aria-hidden="true"|role="img" aria-label="[^"]+"/, `${page}: ${tag.slice(0, 120)}`)
      for (const [, attributes, body] of html.matchAll(/<(?:a|button)( [^>]*)>([\s\S]*?)<\/(?:a|button)>/g))
        assert.ok(/aria-label="[^"]+"/.test(attributes) || body.replace(/<svg[\s\S]*?<\/svg>|<[^>]*>/g, '').trim(), `${page}: a link or button without a name: ${attributes}`)
    }
  })
}

test('the texts depend on the first release', () => {
  const [before, after] = VARIANTS.map(site => plain(read(site, 'install/index.html')))
  assert.match(before, /first release/i)
  assert.match(before, /cargo install --locked --git https:\/\/github\.com\/sampleXbro\/oncebit/)
  assert.doesNotMatch(after, /The ready programs come with the first release/)
  for (const command of ['brew install sampleXbro/tap/oncebit', 'npm install --global oncebit', 'pnpm add --global oncebit', 'yarn global add oncebit']) assert.ok(after.includes(command), command)
})

test('our own documents link to pages of the site, and other files to GitHub', () => {
  const links = page => new Set(all(read(VARIANTS[0], file(page)).match(/<article[\s\S]*<\/article>/)[0], /href="([^"]*)"/g))
  assert.ok(links('docs/').has('/oncebit/docs/commands/'))
  assert.ok(links('docs/commands/').has('/oncebit/docs/'))
  assert.ok(links('changelog/').has('/oncebit/docs/commands/'))
  for (const page of PAGES) for (const href of all(read(VARIANTS[0], file(page)), /href="https:\/\/github\.com\/sampleXbro\/oncebit\/blob\/main\/([^"#]*)/g)) assert.ok(existsSync(new URL(`../../${href}`, import.meta.url)), `${page}: ${href}`)
})

test('Oncebit stands on its own: only the documents about both tools name the folder of AgentsMesh', () => {
  for (const page of PAGES) if (!['docs/', 'docs/commands/', 'changelog/'].includes(page)) assert.doesNotMatch(plain(read(VARIANTS[0], file(page))), /\.agentsmesh/, page)
})

test('the first screen has a command that works today', () => {
  const [before, after] = VARIANTS.map(site => plain(read(site, 'index.html').match(/<section class="hero[\s\S]*?<\/section>/)[0]))
  assert.match(before, /<div class="quick"><p>Before the first release: build it with Rust<\/p><div class="code one"><pre[^>]*><code>cargo install --locked --git https:\/\/github\.com\/sampleXbro\/oncebit<\/code>/)
  assert.match(after, /<div class="quick"><p>macOS and Linux, with Homebrew<\/p><div class="code one"><pre[^>]*><code>brew install sampleXbro\/tap\/oncebit<\/code>/)
})

test('the answers stand next to the choices, before the place of the scene', () => {
  const part = read(VARIANTS[0], 'index.html').match(/<section class="when[\s\S]*?<\/section>/)[0]
  const order = ['class="try"', 'data-case="0"', 'data-case="3"', 'data-shape="field"'].map(text => part.indexOf(text))
  assert.ok(order.every((at, i) => at > 0 && (i === 0 || at > order[i - 1])), `${order}`)
})

test('the menu shows the part of the site that a page belongs to', () => {
  const current = page => all(read(VARIANTS[0], file(page)).match(/<nav class="wide"[\s\S]*?<\/nav>/)[0], /<a href="([^"]*)" aria-current="[^"]*"/g)
  const marks = page => all(read(VARIANTS[0], file(page)).match(/<nav class="wide"[\s\S]*?<\/nav>/)[0], /aria-current="([^"]*)"/g)
  assert.deepEqual([current('agents/codex/'), marks('agents/codex/')], [['/oncebit/agents/'], ['true']])
  assert.deepEqual([current('agents/'), marks('agents/')], [['/oncebit/agents/'], ['page']])
  assert.deepEqual([current(''), current('faq/'), current('404.html')], [[], [], []])
})

test('the keyboard stops only at code that can scroll, and that code has a name', () => {
  for (const page of PAGES) for (const [block] of read(VARIANTS[0], file(page)).matchAll(/<(?:figure class="term"|div class="code[^"]*")>[\s\S]*?<pre[^>]*>/g)) {
    const [pre] = block.match(/<pre[^>]*>$/)
    assert.equal(pre, block.startsWith('<figure') || block.startsWith('<div class="code diff"') ? '<pre>' : '<pre tabindex="0" role="group" aria-label="Code">', page)
  }
})

test('a folder with other files is never emptied', t => {
  const out = mkdtempSync(join(tmpdir(), 'oncebit-site-'))
  t.after(() => rmSync(out, { recursive: true, force: true }))
  writeFileSync(join(out, 'index.html'), 'something else')
  assert.throws(() => build({ out }), /is not an older build/)
  assert.deepEqual(readdirSync(out), ['index.html'])
  rmSync(join(out, 'index.html'))
  build({ out })
  const files = readdirSync(out, { recursive: true }).length
  writeFileSync(join(out, 'old.html'), '')
  build({ out })
  assert.equal(readdirSync(out, { recursive: true }).length, files)
})
