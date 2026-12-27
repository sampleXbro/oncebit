// The frame of every page: head, header, footer.
import { LOGO, YELLOW, logo } from './brand.mjs'
import { head } from './head.mjs'
import { escape } from './html.mjs'
import { FOOTER, NAV, REPOSITORY } from './site.mjs'

const mark = (ink, accent, width) => `<svg aria-hidden="true" width="${width}" height="${Math.round((width * LOGO.height) / LOGO.width)}" viewBox="${LOGO.box}">${logo(ink, accent)}</svg>`

const links = (site, page, items) => items.map(([path, name]) => {
  const current = page.path === path ? 'page' : page.path.startsWith(path) ? 'true' : ''
  return `<li><a href="${site.base}${path}"${current && ` aria-current="${current}"`}>${escape(name)}</a></li>`
}).join('')

function header(site, page) {
  const list = `<ul>${links(site, page, NAV)}<li><a class="source" href="${REPOSITORY}">GitHub</a></li></ul>`
  return `<a class="skip" href="#main">Skip to the text</a>
<header class="top"><a class="home" href="${site.base}" aria-label="Oncebit, home page">${mark('#fff', YELLOW, 138)}</a>
<nav class="wide" aria-label="Main">${list}</nav>
<button class="pause" type="button" hidden aria-pressed="false" aria-label="Stop the animation"></button>
<details class="menu"><summary>Menu</summary><nav aria-label="Main, small screens">${list}</nav></details></header>`
}

const footer = (site, page) => `<footer class="end"><div class="in">
<div class="about">${mark('#fff', YELLOW, 190)}<p>Teach a fix once. Recall it where it matters.</p>
<p class="small">Free software under the MIT License. It also works in projects of <a href="https://github.com/sampleXbro/agentsmesh">AgentsMesh</a>, where the idea began.</p></div>
${FOOTER.map(([name, items], i) => `<nav aria-labelledby="end-${i}"><p class="name" id="end-${i}">${name}</p><ul>${links(site, page, items)}</ul></nav>`).join('\n')}
<p class="small legal">This site sets no cookies and has no analytics. <a href="${REPOSITORY}/blob/main/SECURITY.md">Report a security problem</a>. Product names belong to their owners.</p>
</div></footer>`

export const layout = (site, page, { css, js }) => `<!doctype html>
<html lang="en" class="flat">
<head>
${head(site, page)}
<script>document.documentElement.className=''</script>
<style>${css}</style>
<script type="module" src="${site.scene}" onerror="document.documentElement.className='flat'"></script>
</head>
<body${page.body ? ` class="${page.body}"` : ''}>
<canvas class="scene" aria-hidden="true"></canvas>
${header(site, page)}
<main id="main">
${page.html}
</main>
${footer(site, page)}
<p class="hide" role="status"></p>
<script type="module">${js}</script>
</body>
</html>
`
