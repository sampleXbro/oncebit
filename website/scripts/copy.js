// A copy button for each block of code.
const said = document.querySelector('[role=status]')
for (const block of document.querySelectorAll('.code:not(.diff)')) {
  if (!navigator.clipboard) break
  const code = block.querySelector('code').textContent, button = document.createElement('button')
  button.type = 'button'
  button.className = 'copy'
  button.textContent = 'Copy'
  button.ariaLabel = `Copy: ${code.trim().split('\n')[0].slice(0, 60)}`
  button.addEventListener('click', async () => {
    let result = 'Copied'
    try { await navigator.clipboard.writeText(code) } catch { result = 'Select it by hand' }
    button.textContent = said.textContent = result
    setTimeout(() => { button.textContent = 'Copy'; said.textContent = '' }, 1600)
  })
  block.append(button)
}
