// Everything for search engines and shared links: titles, addresses and structured data.
import { escape } from './html.mjs'
import { REPOSITORY, VERSION } from './site.mjs'

const LICENSE = 'https://opensource.org/license/mit'
const json = data => `<script type="application/ld+json">${JSON.stringify(data).replaceAll('<', '\\u003c')}</script>`

function home(site, page) {
  const name = 'Oncebit', id = part => `${site.url}#${part}`
  const app = {
    '@type': 'SoftwareApplication', '@id': id('app'), name, url: site.url, description: page.description,
    applicationCategory: 'DeveloperApplication', operatingSystem: 'macOS, Linux, Windows',
    offers: { '@type': 'Offer', price: 0, priceCurrency: 'USD' }, isAccessibleForFree: true, license: LICENSE,
    image: `${site.url}og.png`, softwareHelp: `${site.url}docs/`, sameAs: [REPOSITORY], publisher: { '@id': id('project') },
  }
  if (site.released) Object.assign(app, { softwareVersion: VERSION, downloadUrl: `${REPOSITORY}/releases/latest`, installUrl: `${site.url}install/`, releaseNotes: `${site.url}changelog/` })
  return {
    '@context': 'https://schema.org',
    '@graph': [
      { '@type': 'WebSite', '@id': id('site'), name, url: site.url, description: page.description, inLanguage: 'en', publisher: { '@id': id('project') } },
      { '@type': 'Organization', '@id': id('project'), name, url: site.url, logo: `${site.url}brand/oncebit-logo.png`, sameAs: [REPOSITORY] },
      app,
      { '@type': 'SoftwareSourceCode', '@id': id('code'), name, codeRepository: REPOSITORY, programmingLanguage: 'Rust', license: LICENSE, targetProduct: { '@id': id('app') } },
    ],
  }
}

const crumbs = (site, page) => ({
  '@context': 'https://schema.org', '@type': 'BreadcrumbList',
  itemListElement: page.crumbs.map(([path, name], i) => ({ '@type': 'ListItem', position: i + 1, name, item: site.url + path })),
})

const article = (site, page) => ({
  '@context': 'https://schema.org', '@type': 'Article', headline: page.heading, description: page.description, image: `${site.url}og.png`, inLanguage: 'en',
  datePublished: page.published, dateModified: page.updated, mainEntityOfPage: site.url + page.path,
  author: { '@type': 'Organization', name: 'Oncebit', url: site.url },
  publisher: { '@type': 'Organization', '@id': `${site.url}#project`, name: 'Oncebit', url: site.url, logo: `${site.url}brand/oncebit-logo.png` },
})

export function head(site, page) {
  const address = site.url + page.path, hidden = page.path === '404.html'
  const title = escape(page.title), description = escape(page.description)
  const meta = (name, content) => `<meta property="${name}" content="${content}">`
  const file = name => site.base + name
  return [
    '<meta charset="utf-8">',
    '<meta name="viewport" content="width=device-width, initial-scale=1">',
    `<title>${title}</title>`,
    `<meta name="description" content="${description}">`,
    `<meta name="robots" content="${hidden ? 'noindex' : 'max-image-preview:large'}">`,
    ...(hidden ? [] : [
      `<link rel="canonical" href="${address}">`,
      meta('og:type', page.type ?? 'website'), meta('og:site_name', 'Oncebit'), meta('og:locale', 'en_US'), meta('og:title', escape(page.share ?? page.title)), meta('og:description', description), meta('og:url', address),
      meta('og:image', `${site.url}og.png`), meta('og:image:type', 'image/png'), meta('og:image:width', '1200'), meta('og:image:height', '630'),
      meta('og:image:alt', 'Your coding agent shouldn’t make the same mistake twice. Oncebit logo: a dark square with one bite taken out.'),
      '<meta name="twitter:card" content="summary_large_image">',
    ]),
    '<meta name="theme-color" content="#ffd21e">',
    `<link rel="icon" href="${file('favicon.ico')}" sizes="48x48">`,
    `<link rel="icon" href="${file('favicon.svg')}" type="image/svg+xml">`,
    `<link rel="icon" href="${file('icon-192.png')}" type="image/png" sizes="192x192">`,
    `<link rel="apple-touch-icon" href="${file('apple-touch-icon.png')}">`,
    `<link rel="manifest" href="${file('site.webmanifest')}">`,
    ...['display', 'text'].map(font => `<link rel="preload" href="${file(`fonts/${font}.woff2`)}" as="font" type="font/woff2" crossorigin>`),
    hidden ? '' : json(page.path === '' ? home(site, page) : crumbs(site, page)),
    page.type === 'article' ? json(article(site, page)) : '',
  ].filter(Boolean).join('\n')
}
