// The contents list marks the part that the reader is in.
const parts = [...document.querySelectorAll('.toc a')].map(link => [link, document.getElementById(link.hash.slice(1))])
const mark = () => {
  const now = parts.findLast(([, title]) => title.getBoundingClientRect().top < innerHeight * 0.4)
  for (const [link] of parts) link.ariaCurrent = link === now?.[0] ? 'true' : null
}
if (parts.length) {
  addEventListener('scroll', mark, { passive: true })
  mark()
}
