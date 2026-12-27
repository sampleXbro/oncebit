// Code blocks and terminal windows, with a little colour and no library.
import { escape } from './html.mjs'

const span = (name, text) => `<span class="${name}">${text}</span>`

// On small screens a line must not break after the dashes of an option.
const options = text => text.replace(/(^|\s)(--?[a-z][\w-]*)/g, (_, space, option) => space + span('whole', option))

const COLOURS = {
  json: text => text.replace(/&quot;(?:[^&\\]|\\.|&(?!quot;))*&quot;(\s*:)?/g, (all, colon) => (colon ? span('key', all.slice(0, -colon.length)) + colon : span('str', all))),
  toml: text => text.replace(/^(\[.*\])$/gm, span('key', '$1')).replace(/&quot;[^&]*&quot;/g, all => span('str', all)),
  sh: text => options(text).replace(/(^|\s)(#(?!!).*)$/gm, (_, space, note) => space + span('dim', note)),
  diff: text => text.replace(/^(\+.*)$/gm, span('good', '$1')).replace(/^(-.*)$/gm, span('bad', '$1')),
}
COLOURS.powershell = COLOURS.sh

export function codeBlock(language, code) {
  const paint = COLOURS[language] ?? (text => text)
  const kind = language === 'diff' ? ' diff' : code.includes('\n') ? '' : ' one'
  // A diff wraps its lines. Other code can scroll, so the keyboard has to reach it.
  return `<div class="code${kind}"><pre${language === 'diff' ? '' : ' tabindex="0" role="group" aria-label="Code"'}><code>${paint(escape(code))}</code></pre></div>`
}

const KINDS = [[/^\$ (.*)$/, (_, text) => `${span('sign', '$')} ${span('cmd', options(text))}`], [/^✗.*$/, all => span('bad', all)], [/^✓.*$/, all => span('good', all)], [/^#.*$/, all => span('dim', all)], [/^› (.*)$/, (_, text) => span('rule', text)]]

/** A terminal window. Lines that begin with $, ✓, ✗, # or › get a colour. The program does not print the ›, so the styles draw it. */
export function terminal(title, code) {
  const lines = escape(code).split('\n').map(line => {
    const kind = KINDS.find(([pattern]) => pattern.test(line))
    return `<span class="line">${kind ? line.replace(...kind) : line}\n</span>`
  })
  return `<figure class="term"><figcaption>${escape(title)}</figcaption><pre><code>${lines.join('')}</code></pre></figure>`
}
