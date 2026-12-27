import assert from 'node:assert/strict'
import { test } from 'node:test'
import { markdown, slug } from '../lib/markdown.mjs'

const html = (text, options) => markdown(text, options).html.trim()

test('headings get the ids that GitHub gives them', () => {
  assert.equal(slug('Codex, Cursor, Gemini CLI and Copilot'), 'codex-cursor-gemini-cli-and-copilot')
  assert.equal(slug('Hooks do not fire?'), 'hooks-do-not-fire')
  const page = markdown('## Use `oncebit` now\n\n### Part\n\n## Use `oncebit` now')
  assert.equal(page.html.trim(), '<h2 id="use-oncebit-now">Use <code>oncebit</code> now</h2>\n<h3 id="part">Part</h3>\n<h2 id="use-oncebit-now-1">Use <code>oncebit</code> now</h2>')
  assert.deepEqual(page.headings, [
    { level: 2, id: 'use-oncebit-now', text: 'Use oncebit now' },
    { level: 3, id: 'part', text: 'Part' },
    { level: 2, id: 'use-oncebit-now-1', text: 'Use oncebit now' },
  ])
})

test('text is escaped, also in code', () => {
  assert.equal(html('a < b & "c"'), '<p>a &lt; b &amp; &quot;c&quot;</p>')
  assert.equal(html('`<i> **no**`'), '<p><code>&lt;i&gt; **no**</code></p>')
  assert.equal(html('```json\n{"a": "<b>"}\n```').includes('<b>'), false)
})

test('bold, emphasis and links work inside a line', () => {
  assert.equal(html('**Go** to [the *docs*](https://example.com/a?b=1&c=2).'), '<p><strong>Go</strong> to <a href="https://example.com/a?b=1&amp;c=2">the <em>docs</em></a>.</p>')
  assert.equal(html('A * star and snake_case_name stay.'), '<p>A * star and snake_case_name stay.</p>')
  assert.equal(html('[1.0]\n\n[1.0]: https://example.com/x'), '<p><a href="https://example.com/x">1.0</a></p>')
})

test('a short command is not broken at its dashes', () => {
  assert.equal(html('Run `oncebit init --lessons`.'), '<p>Run <code class="whole">oncebit init --lessons</code>.</p>')
  assert.equal(html('`a-very-long-command --with several --options`'), '<p><code>a-very-long-command --with several --options</code></p>')
})

test('a link target can be changed by the page', () => {
  assert.equal(html('[a](docs/x.md#y)', { link: href => `/moved/${href}` }), '<p><a href="/moved/docs/x.md#y">a</a></p>')
})

test('lists nest, and an item can hold code', () => {
  assert.equal(html('- a\n- b\n  - c\n- d'), '<ul>\n<li>a</li>\n<li>b\n<ul>\n<li>c</li>\n</ul></li>\n<li>d</li>\n</ul>')
  assert.equal(html('1. one\n2. two\n   - x'), '<ol>\n<li>one</li>\n<li>two\n<ul>\n<li>x</li>\n</ul></li>\n</ol>')
  const item = html('1. Run\n\n   ```sh\n   ls\n   ```\n\n2. Look')
  assert.match(item, /^<ol>\n<li>\n?<p>Run<\/p>\n<div class="code one"[\s\S]*ls[\s\S]*<\/div>\n?<\/li>\n<li>\n?<p>Look<\/p>\n?<\/li>\n<\/ol>$/)
})

test('a table has a header, and a pipe in code can be escaped', () => {
  const table = html('| A | B |\n| --- | ---: |\n| `a \\| b` | 2 |')
  assert.equal(table, '<div class="table" tabindex="0" role="region" aria-label="Table: A, B"><table>\n<thead><tr><th scope="col">A</th><th scope="col" class="num">B</th></tr></thead>\n<tbody>\n<tr><td><code>a | b</code></td><td class="num">2</td></tr>\n</tbody>\n</table></div>')
})

test('without a name for the first column, its cells are the names of the rows', () => {
  const table = html('| | A |\n| --- | --- |\n| Speed | 1 |')
  assert.equal(table, '<div class="table" tabindex="0" role="region" aria-label="Table: A"><table>\n<thead><tr><td></td><th scope="col">A</th></tr></thead>\n<tbody>\n<tr><th scope="row">Speed</th><td>1</td></tr>\n</tbody>\n</table></div>')
})

test('a terminal block marks commands and results', () => {
  const block = html('```terminal A new session\n$ npm test\n✗ it failed\n✓ fine\n# a note\nplain\n```')
  for (const part of ['class="term"', '>A new session<', '<span class="cmd">npm test</span>', '<span class="bad">✗ it failed</span>', '<span class="good">✓ fine</span>', '<span class="dim"># a note</span>', '<span class="line">plain\n</span>'])
    assert.ok(block.includes(part), part)
})

test('an option is never broken after its dashes', () => {
  assert.ok(html('```terminal T\n$ oncebit query --cmd "npm test" -q\n```').includes('query <span class="whole">--cmd</span> &quot;npm test&quot; <span class="whole">-q</span></span>'))
  assert.ok(html('```sh\ncargo install --locked --git https://a.b\n```').includes('install <span class="whole">--locked</span> <span class="whole">--git</span> https://a.b'))
  assert.ok(!html('```json\n{ "args": ["--all"] }\n```').includes('whole'))
})

test('a quote is a note', () => {
  assert.equal(html('> **Note.** Text\n> goes on'), '<aside class="note"><p><strong>Note.</strong> Text goes on</p></aside>')
})

test('front matter is read as plain text fields', () => {
  assert.deepEqual(markdown('---\ntitle: A: b\nupdated: 2026-12-26\n---\n\nHi').data, { title: 'A: b', updated: '2026-12-26' })
})
