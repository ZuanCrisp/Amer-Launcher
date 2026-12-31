// Amer LARP's window. The launcher (larp-more-better's code, in Rust) holds the state and sends it whole after
// every change; this draws it. A click sends the number or name of its button back.
import { $, $$, button, confirm, draw, esc, icons, invoke, listen, note } from './lib.js'
import { achievementsPage, banners, crashPage, home, launchingPage, mods, nativePage, setupPage, shaderPage, snapshotsPage, summary, tools } from './pages.js'
import { aboutRow, isChanged, settingsPage, shown, sliderText } from './settings.js'
import { cleanInstall, clearCache, openSaves, savesPage } from './saves.js'
import { applyLook, applySize, openPalette } from './look.js'
import { followPads, layoutPage } from './keys.js'

let state, catalogue
const view = { query: '', matches: [], raw: false, focus: '', layout: false, filter: 'All', unlocked: 'All' }
const SETTINGS = ['graphics', 'display', 'controls', 'overlay', 'experimental', 'prelaunch']
const PARENT = { shader: 'tools', saves: 'tools', snapshots: 'tools', achievements: 'home', native: 'home' }

function content() {
  const page = state.page
  if (page.startsWith('setup')) return setupPage(state)
  if (SETTINGS.includes(page)) {
    const made = settingsPage(page, catalogue.pages.find(p => p.name === page).title, catalogue, state, view)
    return page === 'controls' && view.layout && !view.query ? { head: made.head, body: layoutPage(state, catalogue) } : made
  }
  return { home, tools, native: nativePage, shader: shaderPage, saves: savesPage, snapshots: snapshotsPage, launching: launchingPage, crash: crashPage,
    mods: s => mods(s, view), achievements: s => achievementsPage(s, view) }[page]?.(state) ?? home(state)
}

function drawNav() {
  const tab = PARENT[state.page] ?? state.page, quiet = /^(setup|launching|crash)/.test(state.page)
  draw($('#nav'), quiet ? '' : `<span class="slab"></span>${catalogue.pages.map(p => `<button type="button" class="nv" role="tab" data-page="${p.name}" data-key="${p.name}" aria-selected="${p.name === tab}" tabindex="${p.name === tab ? 0 : -1}">${esc(p.title)}</button>`).join('')}`)
  placeSlab()
}

function placeSlab() {
  const on = $('#nav [aria-selected=true]'), slab = $('#nav .slab')
  if (!slab || !on) return
  slab.classList.add('placed')
  slab.style.setProperty('--x', on.offsetLeft + 'px')
  slab.style.setProperty('--w', on.offsetWidth + 'px')
}

function drawBar() {
  const { updates, busy, launch } = state, setup = !!state.native?.needed, blocked = !!busy || !!launch || state.gameRunning
  $('#version-number').textContent = state.version
  $('#version-label').textContent = updates.update ? 'Update available' : updates.checking ? 'Checking…' : 'Check for updates'
  $('#version').classList.toggle('has-update', !!updates.update)
  draw($('#update-menu'), `<p>${esc(updates.status)}</p>${updates.update ? `<button type="button" data-do="updateApply">${icons.download}Update to ${esc(updates.update.tag.replace(/^larp-/, ''))}</button><button type="button" data-do="updateOpen">Release notes</button>` : ''}
    <button type="button" data-do="updateCheck" aria-disabled="${updates.checking}">${icons.refresh}${updates.checking ? 'Checking…' : 'Check for updates'}</button>${updates.rollback ? `<button type="button" data-do="updateRollback">${icons.revert}${esc(updates.rollback)}</button>` : ''}`)
  $('#status-text').textContent = state.gameRunning ? 'Game running' : setup ? 'Finish the setup to play' : !state.live ? 'Larp files not found' : state.game ? 'Ready to play' : 'Choose your game'
  $('#status-detail').textContent = setup ? state.native.packsText : summary(state)
  const task = $('#task')
  task.hidden = !busy
  if (busy) draw(task, `<span>${esc(busy.label)}</span><div class="lm-progress${busy.fraction == null ? ' moving' : ''}"><span style="width:${(busy.fraction ?? 0.25) * 100}%"></span></div>${busy.cancel ? button('Cancel', 'data-do="updateCancel"', 'ghost') : ''}`)
  const play = $('#play')
  draw(play, launch ? `${icons.stop}<span>Cancel</span>` : `${icons.play}<span>${state.gameRunning ? 'Running' : setup ? 'Set up' : 'Play'}</span>`)
  play.dataset.do = launch ? 'cancel' : 'play'
  play.disabled = launch ? launch.canceled : blocked || (!state.live && !setup)
  // Setup has its own way on.
  play.hidden = state.page.startsWith('setup') || state.page === 'native'
}

function drawToast() {
  const box = $('#toast'), text = state.toast?.text
  box.hidden = !text
  if (!text) return
  draw(box, `<span>${esc(text)}</span>${state.toast.undo ? button('Undo', 'data-do="undo"', 'ghost') : ''}`)
}

let page = ''
function render() {
  if (!state) return
  if (page !== state.page) {
    const before = page
    page = state.page
    $('#canvas').scrollTop = 0
    $('#canvas').dataset.page = page
    Object.assign(view, { query: '', matches: [], focus: '' })
    if (page === 'saves') openSaves()
    if (before && document.activeElement === document.body) $('#canvas').focus({ preventScroll: true })
  }
  drawNav()
  const { head, body } = content()
  // Home shows them in its own place.
  draw($('#notices'), ['home', 'launching', 'crash'].includes(page) ? '' : banners({ banners: state.banners.filter(b => (b.alert || state.gameRunning) && !(page === 'native' && b.text.startsWith('Native Setup'))) }))
  draw($('#head'), head)
  draw($('#body'), body)
  drawBar()
  drawToast()
}

let offered = false
const apply = next => {
  state = next
  render()
  if (state.smartOffer && !offered) smartOffer()
  offered = state.smartOffer
}
const failed = error => note(String(error), true)
const send = (name, args) => invoke(name, args).then(apply, failed)
/** `sure`: the player said yes already. Otherwise the launcher asks before it deletes something, and the answer goes back. */
async function act(id, dir = 1, sure = false) {
  await send('act', { id, dir, sure })
  if (state?.confirm) await confirm('Are you sure?', `<p>This will ${esc(state.confirm)}.</p>`, 'Yes') ? act(id, dir, true) : send('dismiss')
}

/** Asked once, before the first start with a full shader warm-up. */
async function smartOffer() {
  const smart = await confirm('Prepare fewer shaders?', '<p><b>Smart</b> keeps the shaders you use: the start is much faster and the cache smaller. Now and then a rare one is made while you play, with a short hitch.</p><p class="lm-hint">You can change it under Launch, Shader prewarm.</p>', 'Use Smart and play', 'Keep Full and play')
  smart === null ? send('dismiss') : act(catalogue.ids[smart ? 'useSmart' : 'keepFull'])
}

/** An installation from before keeps its shaders in a hidden folder of Windows. Asked once; Tools, Shader cache has the button. */
async function offerFolder() {
  const { shader: s, writable } = state
  if (s.portable || s.custom || !writable || state.page !== 'home' || localStorage.getItem('amer.homeAsked') === '1' || document.querySelector('dialog[open]')) return
  localStorage.setItem('amer.homeAsked', '1')
  const move = await confirm('Everything of Amer in one folder', `<p>Settings, saves and mods are beside the launcher already. Only the shader cache (${esc(s.size)}) is in a hidden Windows folder. Amer can move it here: one tidy folder, and uninstalling leaves nothing behind.</p><p class="save-path"><bdi>${esc(s.dir)}</bdi></p>`, 'Move now', 'Later')
  if (move) act(catalogue.ids.cachePortable)
}

// What a button of Amer's own does, by its name.
const COMMANDS = {
  palette: () => openPalette(true),
  raw: () => { view.raw = !view.raw; render() },
  'layout-on': () => { view.layout = true; render() },
  'layout-off': () => { view.layout = false; render() },
  'reset-page': async () => {
    const keys = shown(catalogue.rows).filter(row => row.page === state.page && isChanged(row, state.settings.rows[row.key])).map(row => row.key)
    if (await confirm('Reset this page?', `<p>${keys.length} settings go back to their defaults. Undo brings them back.</p>`, 'Reset')) send('reset', { keys })
  },
  truekeys: () => send('truekeys_keys'),
  clean: () => cleanInstall().catch(failed),
  'clear-cache': async () => { if (await clearCache().catch(failed)) act(catalogue.ids.cacheClear, 1, true) },
  'custom-exe': async () => {
    const on = !state.tools.customExe
    if (!on || await confirm('Allow a custom larp.exe?', '<p>The launcher then starts any larp.exe in its bin folder without checking it. Only for a build that you made yourself.</p>', 'Allow')) act(catalogue.ids.customExe)
    else render()
  },
  'setup-saves': async () => { await act(catalogue.ids.done); send('page', { name: 'saves' }) },
}

async function press(name, target) {
  const id = catalogue.ids[name]
  if (id === undefined) return failed(`Unknown button ${name}`)
  if (name === 'updateApply' && !await confirm(`Update to ${state.updates.update.tag.replace(/^larp-/, '')}?`, '<p>The launcher closes, updates and opens again. Your saves, settings and mods stay.</p>', 'Update')) return
  if (name === 'updateRollback' && !await confirm(`${state.updates.rollback}?`, '<p>The launcher closes and the earlier version comes back, with the settings from then.</p>', 'Roll back')) return
  act(id + Number(target.dataset.plus ?? 0), Number(target.dataset.dir ?? 1), name === 'updateRollback')
}

document.addEventListener('click', event => {
  const target = event.target.closest?.('button,[data-do],[data-act]')
  if (!target || target.disabled || target.nodeName === 'LABEL') return
  const data = target.dataset
  if (target.closest('#update-menu')) $('#update-menu').hidePopover()
  if (data.page) send('page', { name: data.page })
  else if (data.do) press(data.do, target)
  else if (data.act) act(Number(data.act))
  else if (data.cmd) COMMANDS[data.cmd]?.()
  else if (data.win) invoke('window_action', { name: data.win }).catch(failed)
  else if (data.link) invoke('open_link', { name: data.link }).catch(failed)
  else if (data.filter) { view.filter = data.filter; render() }
  else if (data.unlocked) { view.unlocked = data.unlocked; render() }
  else if (data.reset) send('reset', { keys: [data.reset] })
  else if (data.set && data.value !== undefined) send('set', { key: data.set, value: data.value })
  else if ('addonRetry' in data) send('addon', { name: 'viEmotes', on: true })
})

document.addEventListener('change', event => {
  const target = event.target, data = target.dataset
  if (data.addon) {
    const on = target.checked
    invoke('addon', { name: data.addon, on }).then(apply, error => { failed(error); target.checked = !on })
  } else if (data.set && target.type === 'checkbox') invoke('set', { key: data.set, value: target.checked ? 'on' : 'off' }).then(apply, error => { failed(error); target.checked = !target.checked })
  else if (data.set) {
    const row = catalogue.rows.find(r => r.key === data.set)
    const value = row.key === 'first_person_fov' && Number(target.value) === row.range.min ? '0' : target.value.trim()
    invoke('set', { key: data.set, value }).then(apply, error => { failed(error); target.value = state.settings.rows[data.set][0] })
  }
})

let asked = 0
document.addEventListener('input', event => {
  const target = event.target
  if (target.type === 'range') {
    const row = catalogue.rows.find(r => r.key === target.dataset.set)
    target.style.setProperty('--fill', (target.value - target.min) / (target.max - target.min) * 100 + '%')
    target.nextElementSibling.textContent = sliderText(row, target.value)
  } else if (target.id === 'find') {
    const query = target.value, own = ++asked
    invoke('find_settings', { query }).then(keys => {
      if (own !== asked) return
      Object.assign(view, { query: query.trim() ? query : '', matches: keys })
      render()
    }, failed)
  }
})

// The side tells about the setting under the pointer or the focus.
function about(target) {
  const row = target.closest?.('[data-row]')
  if (!row || row.dataset.row === view.focus) return
  view.focus = row.dataset.row
  draw($('#about'), aboutRow(catalogue.rows.find(r => r.key === view.focus), state))
}
document.addEventListener('pointerover', event => about(event.target))
document.addEventListener('focusin', event => about(event.target))

const typing = target => target.matches?.('input[type=text], select')
function turnPage(by) {
  const tab = PARENT[state.page] ?? state.page, list = catalogue.pages.map(p => p.name), at = list.indexOf(tab)
  if (at >= 0) send('page', { name: list[(at + by + list.length) % list.length] })
}
document.addEventListener('keydown', event => {
  if (!state || $('dialog[open]')) return
  const target = event.target
  if (event.key === '/' && !typing(target) && $('#find')) { event.preventDefault(); $('#find').focus() }
  else if (event.key === 'Escape' && target.id === 'find') { target.value = ''; target.blur(); view.query = ''; render() }
  else if (event.key === 'Enter' && target.type === 'text') target.blur()
  else if (event.key === 'Escape' && PARENT[state.page]) send('page', { name: PARENT[state.page] })
  else if (event.ctrlKey && event.key === 'Tab') { event.preventDefault(); turnPage(event.shiftKey ? -1 : 1) }
  else if (['ArrowLeft', 'ArrowRight'].includes(event.key) && target.classList?.contains('nv')) { turnPage(event.key === 'ArrowLeft' ? -1 : 1); requestAnimationFrame(() => $('#nav [aria-selected=true]')?.focus()) }
})

// ---- the controller, as in larp-more-better: D-pad moves, A presses, B goes back, LB and RB turn the page ----

const REACH = 'button:not(:disabled), input:not(:disabled), select:not(:disabled)'
function move(dx, dy) {
  const scope = $('dialog[open]') ?? $('#app-frame'), from = scope.contains(document.activeElement) && document.activeElement.matches(REACH) ? document.activeElement : null
  const all = $$(REACH, scope).filter(e => e.offsetParent && !e.closest('.win-controls'))
  if (!from) return (all.find(e => e.closest('#body')) ?? all[0])?.focus()
  if (from.type === 'range' && dx) { from[dx > 0 ? 'stepUp' : 'stepDown'](); from.dispatchEvent(new Event('input', { bubbles: true })); return from.dispatchEvent(new Event('change', { bubbles: true })) }
  const centre = e => { const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2] }
  const [x, y] = centre(from)
  let best, least = Infinity
  for (const e of all) {
    const [a, b] = centre(e), along = (a - x) * dx + (b - y) * dy, across = Math.abs((a - x) * dy) + Math.abs((b - y) * dx)
    if (e !== from && along > 4 && along + across * 2.5 < least) [best, least] = [e, along + across * 2.5]
  }
  best?.focus()
  best?.scrollIntoView({ block: 'nearest' })
}
function followController() {
  let held = new Set(), repeat = 0
  const read = () => {
    const pad = document.hasFocus() ? [...navigator.getGamepads?.() ?? []].find(p => p?.connected && p.mapping === 'standard') : null
    if (pad) {
      const down = new Set(pad.buttons.flatMap((b, i) => b.pressed ? [i] : []))
      if (pad.axes[1] < -0.6) down.add(12); if (pad.axes[1] > 0.6) down.add(13); if (pad.axes[0] < -0.6) down.add(14); if (pad.axes[0] > 0.6) down.add(15)
      const now = performance.now(), arrows = [12, 13, 14, 15].find(i => down.has(i))
      const fresh = i => down.has(i) && !held.has(i)
      if (arrows !== undefined && (fresh(arrows) || now > repeat)) {
        repeat = now + (fresh(arrows) ? 380 : 110)
        move(...{ 12: [0, -1], 13: [0, 1], 14: [-1, 0], 15: [1, 0] }[arrows])
      }
      if (fresh(0)) document.activeElement?.click?.()
      if (fresh(1)) { const open = $('dialog[open]'); if (open) open.dispatchEvent(new Event('cancel', { cancelable: true })) && open.close(); else if (state && PARENT[state.page]) send('page', { name: PARENT[state.page] }) }
      if (fresh(4) && !$('dialog[open]')) turnPage(-1)
      if (fresh(5) && !$('dialog[open]')) turnPage(1)
      held = down
    } else held.clear()
    // Without a controller there is nothing to read quickly.
    pad ? requestAnimationFrame(read) : setTimeout(read, 900)
  }
  read()
}

addEventListener('state', event => apply(event.detail))
addEventListener('look', render)
addEventListener('resize', () => { applySize(); if (state) placeSlab() })
document.fonts?.ready.then(() => { if (state) placeSlab() })

try {
  catalogue = await invoke('boot')
  applyLook(catalogue.state.amer.settings.look)
  await listen('state', apply)
  await listen('copy', text => navigator.clipboard.writeText(text).then(() => note('Copied'), failed))
  apply(catalogue.state)
  followPads()
  followController()
  setTimeout(() => offerFolder().catch(failed), 4000)
} catch (error) {
  $('#opening').textContent = `The launcher could not open: ${error}`
}
