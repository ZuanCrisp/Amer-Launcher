// Saves, as in Amer before: the saves in use, their backups, and other launchers' saves found or picked.
import { $, button, bytes, confirm, date, esc, icons, invoke, note, today } from './lib.js'

const slots = n => n === 1 ? '1 save slot' : `${n} save slots`
let now = null, found = null, picked = null, undo = null, busy = '', run = 0

const redraw = () => window.dispatchEvent(new Event('look'))

async function look() {
  const own = ++run
  found = null
  redraw()
  // The saves in use do not wait for the search.
  invoke('saves_now').then(value => { if (own === run) { now = value; redraw() } }, error => { if (own === run) { now = { error }; redraw() } })
  try {
    const list = await invoke('saves_find', { folder: picked })
    if (own !== run) return
    found = list
    if (picked && !list.some(s => s.chosen)) note('No saves in that folder. Pick another one, for example your old launcher\'s folder.', true)
  } catch (error) {
    if (own === run) { found = []; note(error, true) }
  }
  redraw()
}

/** Read again each time the page opens. */
export const openSaves = () => { picked = null; look() }

const reason = text => esc(text)
export function savesPage(state) {
  const off = !state.writable || !!busy, current = now?.current
  const head = !now ? 'Looking for your saves…' : now.error ? 'Saves' : current.slots ? slots(current.slots) : 'No saves here yet'
  const others = n => n ? `<p class="save-warning">${slots(n)} belong to another player profile. The game does not show them.</p>` : ''
  const backups = (now?.backups ?? []).map(b => `<article class="lm-line" data-key="${esc(b.id)}"><span><b>${reason(b.reason)}</b> ${esc(date(b.created))} · ${slots(b.slots)}</span><span class="lm-row">${button('Restore', `data-restore="${esc(b.id)}"`, 'ghost', off)}${button(icons.folder, `data-open-saves="${esc(b.id)}" title="Open folder" aria-label="Open folder"`, 'icon-only ghost')}</span></article>`).join('')
  const kept = (now?.others ?? []).map(b => `<article class="lm-line" data-key="${esc(b.path)}"><span><b>${/^pre-mods/.test(b.name) ? 'Before mods' : 'Backup'}</b> ${esc(date(b.newest))} · ${slots(b.slots)}</span>${button('Restore…', `data-import="${esc(b.path)}" data-label="${esc(b.name)}"`, 'ghost', off)}</article>`).join('')
  const sources = (found ?? []).map(s => `<article class="lm-source${s.chosen ? ' chosen' : ''}" data-key="${esc(s.path)}"><div><b>${esc(s.label || 'Picked folder')}</b><small>${slots(s.slots)}${s.newest ? `, newest ${esc(date(s.newest))}` : ''}</small><small class="path">${esc(s.path)}</small>
    ${others(s.otherProfiles)}${current?.newest && s.newest && s.newest < current.newest ? '<small class="save-warning">Older than the saves you have now</small>' : ''}</div>${button(`${icons.download}<span>Import…</span>`, `data-import="${esc(s.path)}" data-label="${esc(s.label || 'the picked folder')}"`, 'primary', off)}</article>`).join('')
  return { head: `<div class="lm-head">${button(icons.back, 'data-page="tools" aria-label="Back" title="Back"', 'icon-only')}<h1>${head}</h1><div class="grow"></div>${busy ? `<span class="lm-hint" role="status">${busy}</span>` : ''}${button(`${icons.folder}<span>Open folder</span>`, 'data-open-saves=""', 'ghost')}${button('Back up now', 'data-backup', '', off || !(current?.slots || current?.otherProfiles))}</div>`,
    body: `${now?.error ? `<p class="save-warning" role="alert">${esc(now.error)}</p>` : ''}${current?.slots ? `<p class="lm-hint">Newest: ${esc([current.label, date(current.newest)].filter(Boolean).join(' · '))}</p>` : ''}${others(current?.otherProfiles)}
    ${undo ? `<div class="lm-banner" role="status"><span>Your earlier saves are kept as a backup.</span><div class="lm-row">${button('Undo', `data-restore="${esc(undo)}"`, '', off)}</div></div>` : ''}
    <div class="lm-cols lm-saves"><section aria-labelledby="backups"><h2 class="lm-label" id="backups">Backups</h2>${backups + kept || `<p class="lm-empty">${now ? 'No backups yet. One is made before every import and restore.' : 'Looking…'}</p>`}</section>
    <section class="lm-card" aria-labelledby="others"><h2 id="others">Saves from other launchers</h2><p>Amer on VODKA, larp and larp-more-better are found by themselves. Your own backup folder? Pick it: any folder around the saves will do.</p>
      ${sources || `<p class="lm-empty">${found ? 'None found.' : 'Looking for saves…'}</p>`}<div class="lm-row">${button(`${icons.folder}<span>Pick folder…</span>`, 'data-pick-saves', found && !found.length ? 'primary' : '')}${button(icons.refresh, 'data-saves-again title="Look again" aria-label="Look again"', 'icon-only ghost')}</div></section></div>` }
}

async function step(text, work) {
  if (busy) return
  busy = text
  redraw()
  try { await work() } catch (error) { note(error, true) }
  busy = ''
  look()
}

async function bring(source, label) {
  const plan = await invoke('saves_preview', { source })
  const list = plan.replacedSlots.map(s => `<li>${esc(s.name)}</li>`)
  const yes = await confirm('Import these saves?', `<p class="save-path"><bdi>${esc(source)}</bdi></p><p>${slots(plan.slots)}, newest ${esc(date(plan.newest))}</p>
    ${plan.older ? `<p class="save-warning">They are older than yours, from ${esc(date(plan.currentNewest))}.</p>` : ''}
    ${list.length ? `<p>These slots are replaced:</p><ul>${list.join('')}</ul>` : '<p>None of your slots is replaced.</p>'}<p>Your saves are backed up first. The other folder stays as it is.</p>`, 'Import')
  if (!yes) return
  const done = await invoke('saves_import', { preview: plan, label })
  undo = done.backupId
  note(`${slots(done.slots)} imported.`)
}

document.addEventListener('click', event => {
  const target = event.target.closest?.('[data-restore],[data-import],[data-open-saves],[data-backup],[data-pick-saves],[data-saves-again]')
  if (!target) return
  const { restore, import: source, label, openSaves: folder } = target.dataset
  if (folder !== undefined) invoke('saves_open', { id: folder || null }).catch(error => note(error, true))
  else if (source) step('Importing saves…', () => bring(source, label))
  else if (restore) {
    step('Restoring saves…', async () => {
      const b = now.backups.find(b => b.id === restore)
      if (!await confirm('Restore this backup?', `<p>${esc(date(b?.created))}, ${slots(b?.slots ?? 0)}</p><p>It replaces the saves you have now. They are backed up first.</p>`, 'Restore')) return
      undo = await invoke('saves_restore', { id: restore })
      note('Saves restored.')
    })
  } else if ('backup' in target.dataset) step('Backing up saves…', async () => { await invoke('saves_backup'); note('Saves backed up.') })
  else if ('savesAgain' in target.dataset) look()
  else invoke('saves_pick').then(folder => { if (folder) { picked = folder; look() } }, error => note(error, true))
})

// ---- Clean install ----

const ITEMS = [
  ['cache', 'Shader cache', 'Shaders compile again the next time you play.', true],
  ['settings', 'Settings', 'Back to defaults. Your game folder stays chosen.', true],
  ['mods', 'Amer add-ons', 'Kerosene, TrueKeys and VI Emotes. Your own mods stay.', true],
  ['logs', 'Logs', '', true],
  ['saves', 'Saves', 'Deleted only after the backup is checked.', false],
]

export async function clearCache() {
  // The question comes at once, its size when it is known: a large cache takes a while to count.
  const question = confirm('Clear the shader cache?', `<p id="clean-size" role="status">Checking…</p><p class="save-warning">Shaders compile again. The first session takes longer and may stutter.</p>`, 'Clear shader cache')
  const size = document.querySelector('#clean-size')
  invoke('clean_sizes').then(sizes => { size.textContent = bytes(sizes.cache) }, () => size.remove())
  return question
}

export async function cleanInstall() {
  if (document.querySelector('.clean-dialog')) return
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm clean-dialog'
  dialog.setAttribute('aria-labelledby', 'clean-title')
  // At once, so that the click is seen: a large shader cache takes a while to count.
  dialog.innerHTML = `<h2 id="clean-title">Clean install</h2><p role="status">Checking…</p>
    <div class="version-actions"><button type="button" class="btn sm" id="clean-cancel">Cancel</button></div>`
  $('#clean-cancel', dialog).onclick = () => dialog.close()
  dialog.onclose = () => dialog.remove()
  document.body.append(dialog)
  dialog.showModal()
  let sizes
  try { sizes = await invoke('clean_sizes') } catch (error) { dialog.close(); throw error }
  if (!dialog.open) return
  dialog.innerHTML = `<h2 id="clean-title">Clean install</h2><p>Choose what to delete. The game's files are never touched.</p>
    <div class="clean-list">${ITEMS.map(([key, name, about, on]) => `<label class="clean-item"><input type="checkbox" data-clean="${key}"${on && sizes[key] ? ' checked' : ''}${key === 'saves' && !sizes.saves ? ' disabled' : ''}><span><b>${name}</b>${about ? `<small>${about}</small>` : ''}</span><em>${bytes(sizes[key])}</em></label>`).join('')}</div>
    <div class="clean-box ok">${sizes.saves ? `<p>Your saves are backed up first, to a new folder in:</p><p class="save-path"><bdi>${esc(sizes.downloads)}</bdi></p>` : '<p>There are no saves to back up.</p>'}</div>
    <label class="clean-type"><span>Type CLEAN to continue</span><input class="input" id="clean-word" autocomplete="off" spellcheck="false" maxlength="12"></label><p class="clean-error" id="clean-error" role="alert"></p>
    <div class="version-actions"><button type="button" class="btn sm" id="clean-cancel">Cancel</button><button type="button" class="btn sm primary" id="clean-go" disabled>Delete</button></div>`
  const boxes = [...dialog.querySelectorAll('[data-clean]')], go = $('#clean-go', dialog), word = $('#clean-word', dialog)
  let locked = false
  dialog.oncancel = event => { if (locked) event.preventDefault() }
  dialog.onclose = () => locked ? dialog.showModal() : dialog.remove()
  dialog.oninput = () => {
    const sum = boxes.reduce((n, box) => n + (box.checked ? sizes[box.dataset.clean] : 0), 0)
    go.textContent = `${sizes.saves ? 'Back up and delete' : 'Delete'} (${bytes(sum)})`
    go.disabled = locked || word.value.trim().toUpperCase() !== 'CLEAN' || !boxes.some(box => box.checked)
  }
  $('#clean-cancel', dialog).onclick = () => dialog.close()
  go.onclick = async () => {
    locked = true
    dialog.oninput()
    $('#clean-cancel', dialog).disabled = true
    go.textContent = 'Working…'
    try {
      const done = await invoke('clean_run', { items: Object.fromEntries(boxes.map(box => [box.dataset.clean, box.checked])), date: today() })
      dialog.innerHTML = `<h2 id="clean-title">Clean install finished</h2><p>${bytes(done.freed)} deleted.</p>
        ${done.backup ? `<div class="clean-box ok"><p>Your saves are backed up and checked: ${slots(done.backup.slots)}</p><p class="save-path"><bdi>${esc(done.backup.path)}</bdi></p></div><p>To bring them back, open Saves. This folder is found there by itself.</p>` : ''}
        ${done.problems.length ? `<div class="clean-box warn" role="alert"><p>Some items could not be deleted:</p><ul>${done.problems.map(p => `<li>${esc(p)}</li>`).join('')}</ul></div>` : ''}
        <div class="version-actions">${done.backup ? '<button type="button" class="btn sm" id="clean-open">Open backup folder</button>' : ''}<button type="button" class="btn sm primary" id="clean-done">Done</button></div>`
      const open = $('#clean-open', dialog)
      if (open) open.onclick = () => invoke('open_backup', { path: done.backup.path }).catch(error => note(error, true))
      $('#clean-done', dialog).onclick = () => { locked = false; dialog.close(); location.reload() }
    } catch (error) {
      locked = false
      $('#clean-cancel', dialog).disabled = false
      dialog.oninput()
      $('#clean-error', dialog).textContent = String(error)
    }
  }
  dialog.oninput()
  boxes.find(box => !box.disabled)?.focus()
}
