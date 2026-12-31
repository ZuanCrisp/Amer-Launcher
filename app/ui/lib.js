// Small helpers: text to HTML, drawing without losing focus, dialogs, and the calls to the launcher.
const tauri = window.__TAURI__

export const invoke = (name, args) => tauri.core.invoke(name, args)
export const listen = (name, run) => tauri.event.listen(name, event => run(event.payload))

export const $ = (selector, root = document) => root.querySelector(selector)
export const $$ = (selector, root = document) => [...root.querySelectorAll(selector)]
export const esc = text => String(text ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c])

const line = (body, width = 1.4) => `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`
export const icons = {
  play: '<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M4.2 2.8a.6.6 0 0 1 .9-.52l8.1 4.8a.6.6 0 0 1 0 1.04l-8.1 4.8a.6.6 0 0 1-.9-.52V2.8Z"/></svg>',
  stop: '<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1.2"/></svg>',
  chevron: line('<path d="m4.5 6.2 3.5 3.6 3.5-3.6"/>', 1.5),
  search: line('<circle cx="7.2" cy="7.2" r="4.5"/><path d="m10.8 10.8 2.8 2.8"/>'),
  revert: line('<path d="M4 5.5H10a3.5 3.5 0 1 1 0 7H6.5"/><path d="M6.2 3.2 3.8 5.5l2.4 2.3"/>'),
  refresh: line('<path d="M13 8a5 5 0 1 1-1.3-3.4L13 6"/><path d="M13 2.8V6H9.8"/>'),
  download: line('<path d="M8 2.5v7.8M5 7.5 8 10.6l3-3.1M3 13h10"/>'),
  folder: line('<path d="M2 4.2A1.2 1.2 0 0 1 3.2 3h3l1.3 1.5h5.3A1.2 1.2 0 0 1 14 5.7v6.1a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 11.8V4.2Z"/>'),
  check: line('<path d="m3.5 8.4 3 3 6-6.4"/>', 1.6),
  close: line('<path d="m4.2 4.2 7.6 7.6M11.8 4.2l-7.6 7.6"/>', 1.5),
  back: line('<path d="M10 3.5 5.5 8l4.5 4.5"/>', 1.6),
  trophy: '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 3h10v2h3.2c.4 0 .8.4.8.8v1.7c0 2.4-1.8 4.3-4.1 4.5a5 5 0 0 1-3.6 2.9V17h2c.9 0 1.7.8 1.7 1.7V21H7v-2.3c0-.9.8-1.7 1.7-1.7h2v-2.1A5 5 0 0 1 7.1 12C4.8 11.8 3 9.9 3 7.5V5.8c0-.4.4-.8.8-.8H7V3Zm0 4H5v.5c0 1.1.8 2.1 2 2.4V7Zm10 0v2.9c1.2-.3 2-1.3 2-2.4V7h-2Z"/></svg>',
}

const same = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName &&
  (a.nodeType !== 1 || (a.id === b.id && a.dataset.key === b.dataset.key))

/** Makes `to` out of `from` and changes only what differs, so focus, scroll and open menus stay. */
function morph(from, to) {
  if (from.nodeType === 3) {
    if (from.data !== to.data) from.data = to.data
    return
  }
  if (from.nodeType !== 1) return
  for (const { name } of [...from.attributes]) {
    if (!to.hasAttribute(name) && !(name === 'open' && from.nodeName === 'DETAILS')) from.removeAttribute(name)
  }
  for (const { name, value } of to.attributes) if (from.getAttribute(name) !== value) from.setAttribute(name, value)
  if (from.nodeName === 'INPUT') {
    if (from.type === 'checkbox' || from.type === 'radio') from.checked = to.hasAttribute('checked')
    // What the player is typing or dragging is theirs until they leave it.
    else if (from !== document.activeElement && from.value !== to.getAttribute('value')) from.value = to.getAttribute('value') ?? ''
  }
  children(from, to)
}

function children(from, to) {
  let own = from.firstChild
  for (const next of [...to.childNodes]) {
    let found = own
    while (found && !same(found, next)) found = found.nextSibling
    if (!found) {
      from.insertBefore(next, own)
      continue
    }
    while (own !== found) {
      const gone = own
      own = own.nextSibling
      gone.remove()
    }
    morph(own, next)
    own = own.nextSibling
  }
  while (own) {
    const gone = own
    own = own.nextSibling
    gone.remove()
  }
}

/** Draws `html` in `box`. Drawing the same again does nothing. */
export function draw(box, html) {
  if (!box || box.drawn === html) return
  box.drawn = html
  const next = document.createElement(box.nodeName)
  next.innerHTML = html
  children(box, next)
}

export function bytes(n) {
  if (!n) return '0 MB'
  if (n < 1e3) return '1 KB'
  const [size, unit] = n >= 1e9 ? [n / 1e9, 'GB'] : n >= 1e6 ? [n / 1e6, 'MB'] : [n / 1e3, 'KB']
  return `${size >= 100 ? Math.round(size) : size.toFixed(1)} ${unit}`
}

export const date = seconds => seconds
  ? new Date(seconds * 1000).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }) : 'unknown date'

export const today = () => {
  const now = new Date()
  return [now.getFullYear(), now.getMonth() + 1, now.getDate()].map(n => String(n).padStart(2, '0')).join('-')
}

/** Asks before something that cannot simply be taken back. True for `action`, false for the other button, null when it is only closed. */
export function confirm(heading, body, action, other = 'Cancel') {
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm'
  dialog.setAttribute('aria-labelledby', 'confirm-heading')
  dialog.innerHTML = `<h2 id="confirm-heading">${esc(heading)}</h2><div>${body}</div>
    <form method="dialog" class="version-actions">
      <button class="btn sm" value="cancel" autofocus>${esc(other)}</button>
      <button class="btn sm primary" value="yes">${esc(action)}</button>
    </form>`
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.addEventListener('close', () => { dialog.remove(); resolve({ yes: true, cancel: false }[dialog.returnValue] ?? null) }, { once: true })
    dialog.showModal()
  })
}

let noteTimer = 0
/** A message of the window's own, below the launcher's. */
export function note(text, bad = false) {
  const box = $('#note')
  box.textContent = text
  box.className = 'toast' + (bad ? ' bad' : '')
  box.hidden = false
  clearTimeout(noteTimer)
  noteTimer = setTimeout(() => { box.hidden = true }, bad ? 9000 : 4000)
}

export const toggle = (on, attrs, label, disabled = false) =>
  `<label class="switch"><input type="checkbox" role="switch" ${attrs} aria-label="${esc(label)}"${on ? ' checked' : ''}${disabled ? ' disabled' : ''}><span class="switch-track" aria-hidden="true"></span></label>`

export const button = (label, attrs, kind = '', disabled = false) =>
  `<button type="button" class="btn sm ${kind}" ${attrs}${disabled ? ' disabled' : ''}>${label}</button>`

/** Buttons that the launcher sends with their number. */
export const sent = (buttons, kind = '') => buttons.map(b => button(esc(b.label), `data-act="${b.id}"`, b.primary ? 'primary' : kind)).join('')
