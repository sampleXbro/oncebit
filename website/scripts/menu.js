// The menu of small screens closes with Escape, with a tap beside it, and when the keyboard leaves it.
const menu = document.querySelector('.menu')
addEventListener('keydown', event => {
  if (event.key !== 'Escape' || !menu.open) return
  menu.open = false
  menu.querySelector('summary').focus()
})
addEventListener('pointerdown', event => { if (!menu.contains(event.target)) menu.open = false })
menu.addEventListener('focusout', event => { if (event.relatedTarget && !menu.contains(event.relatedTarget)) menu.open = false })
