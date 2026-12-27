const NAMES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }

export const escape = text => String(text).replace(/[&<>"]/g, char => NAMES[char])
