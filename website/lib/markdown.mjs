// The part of Markdown that our documents use. Raw HTML is always shown as text.
import { codeBlock, terminal } from './code.mjs'
import { escape } from './html.mjs'

export const slug = text => text.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-')

const plain = text => text.replace(/`([^`]+)`/g, '$1').replace(/\*\*?([^*]+)\*\*?/g, '$1').replace(/\[([^\]]+)\](?:\([^)]*\))?/g, '$1')

function inline(text, context) {
  const kept = []
  const keep = html => `\u0000${kept.push(html) - 1}\u0000`
  const link = (label, href) => keep(`<a href="${escape(context.link(href))}">`) + label + keep('</a>')
  const html = escape(
    text
      .replace(/`([^`]+)`/g, (_, code) => keep(`<code${code.includes('-') && code.length < 28 ? ' class="whole"' : ''}>${escape(code)}</code>`))
      .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, label, href) => link(label, href))
      .replace(/\[([^\]]+)\](?!\()/g, (all, label) => (context.references.has(label) ? link(label, context.references.get(label)) : all)),
  )
    .replace(/\*\*(\S(?:.*?\S)?)\*\*/g, '<strong>$1</strong>')
    .replace(/(?<![\w*])\*(\S(?:[^*]*?\S)?)\*(?![\w*])/g, '<em>$1</em>')
  const restore = part => part.replace(/\u0000(\d+)\u0000/g, (_, i) => restore(kept[i]))
  return restore(html)
}

const cells = row => row.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map(cell => cell.trim().replaceAll('\\|', '|'))

function table(rows, context) {
  const [head, line, ...body] = rows
  const number = cells(line).map(cell => (cell.endsWith(':') ? ' class="num"' : ''))
  const names = cells(head), isNamed = names[0] !== ''
  // An empty first head cell means that the first column names the rows. A screen reader reads the name with each cell.
  const cell = (text, i, isHead) => {
    const tag = isHead ? (i || isNamed ? 'th scope="col"' : 'td') : i || isNamed ? 'td' : 'th scope="row"'
    return `<${tag}${number[i]}>${inline(text, context)}</${tag.slice(0, 2)}>`
  }
  const row = text => `<tr>${cells(text).map((text, i) => cell(text, i, false)).join('')}</tr>`
  const header = names.map((text, i) => cell(text, i, true)).join('')
  const label = escape(`Table: ${names.map(plain).filter(Boolean).join(', ')}`)
  return `<div class="table" tabindex="0" role="region" aria-label="${label}"><table>\n<thead><tr>${header}</tr></thead>\n<tbody>\n${body.map(row).join('\n')}\n</tbody>\n</table></div>`
}

const BULLET = /^(\s*)([-*]|\d+\.)\s+(.*)$/

/** One list from line `start` on. Returns its HTML and the first line after it. */
function list(lines, start, context) {
  const [, indent, mark] = lines[start].match(BULLET)
  const ordered = /\d/.test(mark)
  const items = []
  let i = start, loose = false
  while (i < lines.length) {
    const found = lines[i].match(BULLET)
    if (!found || found[1].length !== indent.length || /\d/.test(found[2]) !== ordered) break
    const width = lines[i].length - found[3].length
    const item = [found[3]]
    for (i++; i < lines.length; i++) {
      if (!lines[i].trim()) {
        const next = lines.slice(i).find(line => line.trim())
        if (next === undefined || next.search(/\S/) <= indent.length && !next.match(BULLET)) break
        item.push('')
      } else if (lines[i].search(/\S/) > indent.length) item.push(lines[i].slice(Math.min(width, lines[i].search(/\S/))))
      else break
    }
    if (item.slice(0, -1).includes('') || (item.at(-1) === '' && lines[i]?.match(BULLET))) loose = true
    items.push(item)
  }
  const html = items.map(item => {
    const inner = blocks(item, context)
    return `<li>${loose ? `\n${inner}\n` : inner.replace(/^<p>([\s\S]*?)<\/p>/, '$1')}</li>`
  })
  const tag = ordered ? 'ol' : 'ul'
  return [`<${tag}>\n${html.join('\n')}\n</${tag}>`, i]
}

function blocks(lines, context) {
  const out = []
  for (let i = 0; i < lines.length; ) {
    const line = lines[i]
    const heading = line.match(/^(#{1,6}) (.+)$/)
    const fence = line.match(/^```(\S*)\s*(.*)$/)
    if (!line.trim()) i++
    else if (heading) {
      const text = plain(heading[2]), name = slug(text)
      const count = context.ids.get(name) ?? 0
      context.ids.set(name, count + 1)
      const id = count ? `${name}-${count}` : name
      context.headings.push({ level: heading[1].length, id, text })
      out.push(`<h${heading[1].length} id="${id}">${inline(heading[2], context)}</h${heading[1].length}>`)
      i++
    } else if (fence) {
      const end = lines.indexOf('```', i + 1)
      const code = lines.slice(i + 1, end).join('\n')
      out.push(fence[1] === 'terminal' ? terminal(fence[2], code) : codeBlock(fence[1], code))
      i = end + 1
    } else if (line.startsWith('|') && /^\|[\s:|-]+\|$/.test(lines[i + 1] ?? '')) {
      let end = i
      while (lines[end]?.startsWith('|')) end++
      out.push(table(lines.slice(i, end), context))
      i = end
    } else if (line.startsWith('>')) {
      let end = i
      while (lines[end]?.startsWith('>')) end++
      out.push(`<aside class="note">${blocks(lines.slice(i, end).map(text => text.replace(/^> ?/, '')), context)}</aside>`)
      i = end
    } else if (BULLET.test(line)) {
      const [html, next] = list(lines, i, context)
      out.push(html)
      i = next
    } else {
      const text = []
      while (lines[i]?.trim() && (!text.length || !/^(#{1,6} |```|\||>)/.test(lines[i])) && !(text.length && BULLET.test(lines[i]))) text.push(lines[i++].trim())
      out.push(`<p>${inline(text.join(' '), context)}</p>`)
    }
  }
  return out.join('\n')
}

/** Turns Markdown into HTML. `link` may change each target. Returns the headings and the front matter too. */
export function markdown(source, { link = href => href } = {}) {
  let text = source.replaceAll('\r\n', '\n')
  const data = {}
  const front = text.match(/^---\n([\s\S]*?)\n---\n/)
  if (front) {
    for (const line of front[1].split('\n')) data[line.slice(0, line.indexOf(':'))] = line.slice(line.indexOf(':') + 1).trim()
    text = text.slice(front[0].length)
  }
  const references = new Map()
  text = text.replace(/^\[([^\]]+)\]: (\S+)$/gm, (_, name, href) => (references.set(name, href), ''))
  const context = { link, references, headings: [], ids: new Map() }
  const html = blocks(text.split('\n'), context)
  return { html, headings: context.headings, data }
}
