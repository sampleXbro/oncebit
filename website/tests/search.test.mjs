import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync, statSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, test } from 'node:test'
import { build } from '../build.mjs'

const url = 'https://samplexbro.github.io/oncebit/'
const out = mkdtempSync(join(tmpdir(), 'oncebit-search-'))
after(() => rmSync(out, { recursive: true, force: true }))
const { pages } = build({ url, released: false, out })
const read = name => readFileSync(join(out, name), 'utf8')
const page = path => read(`${path}index.html`)
const data = path => [...page(path).matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map(m => JSON.parse(m[1]))
const nodes = path => data(path).flatMap(item => item['@graph'] ?? [item])

test('the sitemap lists each page once, with the day of its last change', () => {
  const rows = [...read('sitemap.xml').matchAll(/<url><loc>([^<]*)<\/loc>(?:<lastmod>([^<]*)<\/lastmod>)?<\/url>/g)].map(m => [m[1], m[2]])
  assert.deepEqual(rows.map(row => row[0]), pages.filter(p => p.path !== '404.html').map(p => url + p.path))
  const today = new Date().toISOString().slice(0, 10)
  // The manual and the changelog change in their own files, and nobody would keep a date here right.
  const undated = [`${url}changelog/`, `${url}docs/`, `${url}docs/commands/`, `${url}docs/library/`]
  assert.deepEqual(rows.filter(row => row[1] === undefined).map(row => row[0]), undated)
  for (const [loc, day] of rows) if (day) assert.ok(/^\d{4}-\d\d-\d\d$/.test(day) && day <= today, `${loc}: ${day}`)
  assert.equal(read('robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${url}sitemap.xml\n`)
})

test('the home page describes the program, without invented ratings', () => {
  const app = nodes('').find(node => node['@type'] === 'SoftwareApplication')
  assert.deepEqual(
    [app.name, app.applicationCategory, app.operatingSystem, app.offers.price, app.isAccessibleForFree, app.license],
    ['Oncebit', 'DeveloperApplication', 'macOS, Linux, Windows', 0, true, 'https://opensource.org/license/mit'],
  )
  assert.equal('softwareVersion' in app, false, 'no version before the first release')
  const text = JSON.stringify(data(''))
  assert.doesNotMatch(text, /aggregateRating|"review"|SearchAction|FAQPage|HowTo/)
  assert.deepEqual(nodes('').map(node => node['@type']).sort(), ['Organization', 'SoftwareApplication', 'SoftwareSourceCode', 'WebSite'])
})

test('inner pages show where they are', () => {
  for (const { path } of pages) {
    if (path === '' || path === '404.html') continue
    const crumbs = nodes(path).find(node => node['@type'] === 'BreadcrumbList').itemListElement
    assert.deepEqual(crumbs.map(c => c.position), crumbs.map((_, i) => i + 1), path)
    assert.deepEqual([crumbs[0].item, crumbs.at(-1).item], [url, url + path])
    for (const crumb of crumbs) assert.ok(page(path).includes(`>${crumb.name.replace('&', '&amp;')}<`), `${path}: ${crumb.name} is not on the page`)
  }
})

test('guides are articles with a date that people see too', () => {
  const guides = pages.filter(p => p.type === 'article')
  assert.deepEqual(guides.map(p => p.path), pages.map(p => p.path).filter(path => /^guides\/./.test(path)))
  for (const { path, heading, description, published, updated } of guides) {
    const article = nodes(path).find(node => node['@type'] === 'Article')
    assert.deepEqual(
      [article.headline, article.description, article.datePublished, article.dateModified, article.mainEntityOfPage, article.image, article.author['@type']],
      [heading, description, published, updated, url + path, `${url}og.png`, 'Organization'],
    )
    assert.deepEqual([article.publisher['@type'], article.publisher.name, article.publisher.url, article.publisher.logo], ['Organization', 'Oncebit', url, `${url}brand/oncebit-logo.png`])
    assert.ok(published <= updated, path)
  }
  for (const { path, updated } of pages) {
    const dates = [...page(path === '404.html' ? '' : path).matchAll(/<time datetime="([^"]*)">([^<]*)<\/time>/g)].map(m => [m[1], m[2]])
    const own = ['', '404.html', 'docs/', 'docs/commands/', 'docs/library/', 'changelog/'].includes(path)
    assert.deepEqual(dates, own ? [] : [[updated, new Date(`${updated}T00:00:00Z`).toLocaleDateString('en-US', { dateStyle: 'long', timeZone: 'UTC' })]], path)
  }
})

test('llms.txt links to every page', () => {
  const text = read('llms.txt')
  assert.match(text, /^# Oncebit\n\n> /)
  for (const { path } of pages) if (path !== '404.html') assert.ok(text.includes(`](${url}${path})`), path)
  assert.match(text, /There is no release yet/)
  assert.match(text, /- \[Claude Code keeps making the same mistake: 5 fixes\]\(/)
})

test('pages are small and need no other host', () => {
  for (const { path } of pages) {
    const name = path === '404.html' ? path : `${path}index.html`
    const html = read(name)
    assert.ok(statSync(join(out, name)).size < 120_000, `${name} is too large`)
    assert.doesNotMatch(html, /<script[^>]* src="(?!\/oncebit\/scene\.js\?)|<link rel="stylesheet"|@import|fonts\.googleapis|url\((?!["']?(?:\/oncebit\/(?:fonts|brand)\/|data:|#))/, name)
  }
  const fonts = ['display', 'text', 'mono'].reduce((sum, font) => sum + statSync(join(out, `fonts/${font}.woff2`)).size, 0)
  assert.ok(fonts < 45_000, `the fonts have ${fonts} bytes`)
  assert.ok(statSync(join(out, 'og.png')).size < 1_000_000)
})
