// Turns a file of content/ into a page: yellow title band, contents, text, next steps.
import { escape } from './html.mjs'
import { markdown } from './markdown.mjs'
import { REPOSITORY, repositoryFile } from './site.mjs'

const PARENTS = { agents: 'Agents', docs: 'Docs', guides: 'Guides' }
const RENDERED = { 'docs/lessons.md': 'docs/', 'docs/commands.md': 'docs/commands/', 'docs/library.md': 'docs/library/', 'CHANGELOG.md': 'changelog/' }

/** Keeps the part that fits the state of the release: %before, %after and %end stand on their own lines. */
const choose = (text, released) => text.replace(/^%before\n([\s\S]*?)^%after\n([\s\S]*?)^%end\n/gm, (_, before, after) => (released ? after : before))

const address = name => {
  const path = name.replace(/\.md$/, '/').replace(/(^|\/)index\/$/, '$1')
  return path === '404/' ? '404.html' : path
}

/** Links in our own documents point to files of the repository. On the site they lead to a page, else to GitHub. */
const target = (site, source = '') => href => {
  if (/^(https:|#)/.test(href)) return href
  if (href.startsWith('/')) return site.base + href.slice(1)
  const { pathname, hash } = new URL(href, `file:///${source}`)
  const file = pathname.slice(1)
  return (RENDERED[file] === undefined ? `${REPOSITORY}/blob/main/${file}` : site.base + RENDERED[file]) + hash
}

export function article(site, name, source) {
  let { html, headings, data } = markdown(choose(source, site.released), { link: target(site) })
  if (data.source) {
    const file = markdown(repositoryFile(data.source).replace(/^# .*\n/, '').replace(/^## \[(.*)\] - Unreleased$/m, '## $1 - Unreleased'), { link: target(site, data.source) })
    html += file.html
    headings = [...headings, ...file.headings]
  }
  const path = address(name)
  const parent = path.split('/').length > 2 ? path.split('/')[0] : null
  const crumbs = [['', 'Home'], ...(parent ? [[`${parent}/`, PARENTS[parent]]] : []), [path, data.name]]
  const trail = crumbs.map(([to, text], i) => (i === crumbs.length - 1 ? `<li aria-current="page">${escape(text)}</li>` : `<li><a href="${site.base}${to}">${escape(text)}</a></li>`)).join('')
  const parts = headings.filter(heading => heading.level === 2)
  const contents = parts.length > 2
    ? `<nav class="toc" aria-label="On this page"><details open><summary>On this page</summary><ul>${parts.map(part => `<li><a href="#${part.id}">${escape(part.text)}</a></li>`).join('')}</ul></details></nav><script>innerWidth < 960 && (document.currentScript.previousSibling.firstChild.open = false)</script>` : ''
  const next = (data.next ?? '').split('|').map(part => part.trim()).filter(Boolean).map(part => {
    const [to, ...text] = part.split(' ')
    return `<li><a href="${site.base}${to}">${escape(text.join(' '))}</a></li>`
  })
  // The manual and the changelog change in their own files, so a date here would be wrong.
  const dated = !data.source && path !== '404.html'
  const day = !dated ? '' : `<p class="day">Updated <time datetime="${data.updated}">${new Date(`${data.updated}T00:00:00Z`).toLocaleDateString('en-US', { dateStyle: 'long', timeZone: 'UTC' })}</time></p>`
  return {
    path, crumbs, name: data.name, title: data.title, description: data.description, updated: data.updated, dated, published: data.published, heading: data.heading, type: data.type, body: 'inner',
    html: `<div class="band yellow"><div class="in"><div class="say">${path === '404.html' ? '' : `<nav class="crumbs" aria-label="You are here"><ol>${trail}</ol></nav>`}
<h1>${escape(data.heading)}</h1>
<p class="lead">${escape(data.lead)}</p>${day}</div><div class="stage" data-shape="${data.shape ?? 'logo'}" data-tone="yellow"></div></div></div>
<div class="sheet white"><div class="page${contents ? '' : ' alone'}">${contents}
<article class="text">
${html}
${next.length ? `<nav class="next" aria-labelledby="next"><p id="next">Read next</p><ul>${next.join('')}</ul></nav>` : ''}
</article></div></div>`,
  }
}
