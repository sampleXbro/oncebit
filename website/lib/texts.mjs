// The small files next to the pages.
import { INSTALL } from './site.mjs'

const visible = pages => pages.filter(page => page.path !== '404.html')

export const sitemap = (site, pages) => `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${visible(pages).map(page => `<url><loc>${site.url}${page.path}</loc>${page.dated ? `<lastmod>${page.updated}</lastmod>` : ''}</url>`).join('\n')}
</urlset>
`

// Crawlers read this file only at the root of a host, so it counts once the site has its own domain.
export const robots = site => `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`

export const llms = (site, pages) => `# Oncebit

> A free local command line tool that gives coding agents a memory for mistakes. Each fix becomes one short rule in the repository, with triggers for files, commands and words. When an agent comes back to one of them, the rule comes back.

It works with Claude Code, Codex, Cursor (now Grok Build), Gemini CLI, GitHub Copilot and any MCP client. It uses no network and calls no model. A lesson is advice: it never blocks an agent.

Three commands are enough to start: \`oncebit init\` connects the agents of a project, \`oncebit add\` saves a rule, \`oncebit query\` asks for the rules of a file, a command or a task.
${site.released ? `\nInstall: \`${INSTALL.brew}\` on macOS and Linux, \`${INSTALL.scoop}\` on Windows, or \`${INSTALL.npm}\` on every system with Node.js.\n` : '\nThere is no release yet. Until then, build it from source with Cargo, see the install page.\n'}
## Pages

${visible(pages).map(page => `- [${page.title.replace(/ \| Oncebit$/, '')}](${site.url}${page.path}): ${page.description}`).join('\n')}
`

export const manifest = site => `${JSON.stringify({
  name: 'Oncebit', short_name: 'Oncebit', start_url: site.base, display: 'browser', background_color: '#ffd21e', theme_color: '#ffd21e',
  icons: [
    { src: `${site.base}icon-192.png`, sizes: '192x192', type: 'image/png' },
    { src: `${site.base}icon-512.png`, sizes: '512x512', type: 'image/png' },
    { src: `${site.base}icon-maskable-512.png`, sizes: '512x512', type: 'image/png', purpose: 'maskable' },
  ],
}, null, 2)}\n`
