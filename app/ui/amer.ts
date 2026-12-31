// What Amer Tequila adds to Tequila's pages: the add-ons on the Mods page, Clean install in the settings, and the name.
// Tequila's own files call the functions here (scripts/tequila/prepare.py puts the calls in). The Rust side is
// src-tauri/src/amer/.
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { t, translateDom } from './i18n'
import './amer.css'

interface Settings {
  kerosene: boolean
  trueKeys: boolean
  viEmotes: boolean
  /** Its files are here: turning it on downloads nothing. */
  viEmotesHere: boolean
}
type Addon = 'kerosene' | 'viEmotes' | 'trueKeys'
interface Sizes {
  cache: number
  settings: number
  mods: number
  logs: number
  saves: number
  downloads: string
}
interface Outcome {
  freed: number
  backup: { path: string; files: number } | null
  problems: string[]
}
/** What main.ts lends. */
interface Host {
  config(): unknown
  /** The game or another program of Tequila runs. */
  busy(): boolean
  notice(text?: unknown, error?: boolean): void
  esc(value: unknown): string
  formatBytes(bytes: number): string
  /** Changes one launch option and saves it, as its switch does. */
  setLaunch(key: 'ultimateEdition' | 'viceCityPack', value: boolean): void
  /** Reads the list of mods again. */
  modsChanged(): void
}

let host: Host
let settings: Settings | undefined
/** The add-on that is being switched. */
let busy: Addon | '' = ''

const ADDONS: { key: Addon; label: string; about: string }[] = [
  {
    key: 'kerosene',
    label: 'Kerosene trainer (mod menu)',
    about: 'Adds Kerosene, an all-in-one story-mode mod menu: god mode, vehicles, weapons, outfits, teleport, weather and more. Press F4 (or RB + d-pad left) in the game to open it. Story mode only.',
  },
  {
    key: 'viEmotes',
    label: 'VI Emotes (emote wheel)',
    about: 'Adds VI Emotes: 157 dances and emotes with music on an emote wheel (hold B, or D-pad left + R3), group emotes and a conga line, on the VISE script extender. Kerosene then runs through VISE. Turning this off only stops it: the files stay, so nothing is downloaded again.',
  },
  {
    key: 'trueKeys',
    label: 'TrueKeys (native keyboard and mouse)',
    about: 'Keyboard and mouse use the game\'s own controls for each situation (on foot, aiming, driving, flying, menus) instead of a pretend controller, with keyboard icons in button prompts. Turns Tequila\'s own keyboard mode off while it is on. Installed in the game folder when you press Play, removed when you turn this off; your key bindings are kept. Supports one game build only: the log says if yours is not it.',
  },
]

/* ---- add-ons ---- */

export function amerAddons(): string {
  if (!settings) void read()
  const rows = ADDONS.map(({ key, label, about }) => `
        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">${label}</span></div>
            <p class="setting-desc">${about}</p>
          </div>
          <div class="setting-control-cell">
            ${key === 'trueKeys' ? `<button type="button" class="btn sm" data-amer="keys"${settings?.trueKeys ? '' : ' disabled'}>Key bindings</button>` : ''}
            <label class="switch">
              <input type="checkbox" data-amer-addon="${key}" aria-label="${label}"${settings?.[key] ? ' checked' : ''}${settings && !busy ? '' : ' disabled'}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>`).join('')
  return `<section class="card amer-addons" id="amer-addons" aria-label="Amer add-ons">
      <span class="card-title">Amer add-ons${busy ? ' · <small>Working…</small>' : ''}</span>${rows}
    </section>`
}

function redraw(): void {
  const old = document.getElementById('amer-addons')
  if (!old) return
  const box = document.createElement('div')
  box.innerHTML = amerAddons()
  old.replaceWith(box.firstElementChild!)
}

async function read(): Promise<void> {
  try {
    settings = await invoke<Settings>('amer_settings', { config: host.config() })
    redraw()
  } catch (error) {
    host.notice(error, true)
  }
}

async function turn(key: Addon, on: boolean): Promise<void> {
  if (!settings || busy) return
  if (key === 'viEmotes' && on && !settings.viEmotesHere) {
    const answer = await ask(`<h2>VI Emotes</h2>
      <p>Download VI Emotes from its own GitHub release? It is about 600 MB, and takes about 2 GB on your drive. Tequila's VISE is turned on with it.</p>
      <div class="amer-dialog-foot"><button class="btn" value="">Cancel</button><button class="btn primary" value="yes">Download</button></div>`)
    if (answer !== 'yes') return redraw()
  }
  busy = key
  redraw()
  try {
    settings = await invoke<Settings>('amer_switch', { config: host.config(), addon: key, on })
    host.notice(key === 'trueKeys' && host.busy() ? t('Saved. It takes effect with the next Play.') : undefined)
  } catch (error) {
    host.notice(error, true)
  }
  busy = ''
  redraw()
  if (key !== 'trueKeys') host.modsChanged()
}

/* ---- one folder ---- */

interface Home { from: string; to: string; size: number }
let home: Home | null = null
const ASKED = 'amer.homeAsked'

/** Once at the start, behind Tequila's own questions. A new installation has everything in one folder already. */
async function offerHome(): Promise<void> {
  home = await invoke<Home | null>('amer_home_status').catch(() => null)
  document.getElementById('amer-home')?.toggleAttribute('hidden', !home)
  if (!home || localStorage.getItem(ASKED) === '1') return
  for (let open = document.querySelector<HTMLDialogElement>('dialog[open]'); open; open = document.querySelector<HTMLDialogElement>('dialog[open]')) {
    const dialog = open
    await new Promise(done => dialog.addEventListener('close', done, { once: true }))
  }
  if (host.busy()) return
  localStorage.setItem(ASKED, '1')
  await moveHome()
}

async function moveHome(): Promise<void> {
  if (!home) return
  const { esc, formatBytes } = host
  const answer = await ask(`<h2>Everything of Amer in one folder</h2>
    <p>${esc(t('Your settings, saves, shaders and logs ({0}) are in a hidden Windows folder. Amer can move them next to the launcher: one tidy folder, and uninstalling leaves nothing behind.', formatBytes(home.size)))}</p>
    <p class="amer-paths" data-no-i18n>${esc(home.from)}<br>→ ${esc(home.to)}</p>
    <p>Saves are copied and compared before the old ones are deleted. Then Amer restarts.</p>
    <div class="amer-dialog-foot"><button class="btn" value="">Later</button><button class="btn primary" value="move">Move now</button></div>`)
  if (answer !== 'move') return
  if (host.busy()) return host.notice(t('Wait for the current task to finish first.'), true)
  const wait = document.createElement('dialog')
  wait.className = 'amer-dialog'
  wait.innerHTML = '<h2>Everything of Amer in one folder</h2><p role="status">Moving… Please keep Amer open.</p>'
  wait.addEventListener('cancel', event => event.preventDefault())
  document.body.append(wait)
  translateDom(wait)
  wait.showModal()
  try {
    await invoke('amer_home_move')
    await invoke('amer_restart')
  } catch (error) {
    wait.close()
    wait.remove()
    host.notice(error, true)
  }
}

/* ---- extra content ---- */

const OWNED = 'amer.ownedAsked'
const CONTENT = [['ultimateEdition', 'Ultimate Edition'], ['viceCityPack', 'Vice City Pack']] as const

/** Asked once, because saves made with it need it turned on. Never turned on without the answer: it is sold separately. */
async function offerOwned(): Promise<void> {
  if (localStorage.getItem(OWNED) === '1') return
  // A moment later: another question opens when the one before it closes.
  do await new Promise(done => window.setTimeout(done, 1000))
  while (host.busy() || !host.config() || document.querySelector('dialog[open]'))
  const { launch } = host.config() as { launch: Record<string, unknown> }
  if (launch.ultimateEdition || launch.viceCityPack) return
  let boxes: HTMLInputElement[] = []
  const answer = await ask(`<h2>Do you own any extra content?</h2>
    <p>Saves made with extra content need it turned on. Check only what you own.</p>
    <div class="amer-clean-list">${CONTENT.map(([key, label]) => `<label><input type="checkbox" name="${key}"><span>${label}</span></label>`).join('')}</div>
    <p>You can change this later in Settings.</p>
    <div class="amer-dialog-foot"><button class="btn" value="">I own neither</button><button class="btn primary" value="save" disabled>Save</button></div>`, dialog => {
    boxes = [...dialog.querySelectorAll<HTMLInputElement>('input')]
    dialog.addEventListener('change', () => { dialog.querySelector<HTMLButtonElement>('[value="save"]')!.disabled = !boxes.some(box => box.checked) })
  })
  localStorage.setItem(OWNED, '1')
  if (answer !== 'save') return
  for (const [key] of CONTENT) if (boxes.some(box => box.name === key && box.checked)) host.setLaunch(key, true)
}

/* ---- Clean install ---- */

export function amerClean(): string {
  return `<div class="adv-section" id="amer-clean">
        <h3 class="adv-section-title">Clean install</h3>
        <div class="flat-rows"><div class="setting-row" id="amer-home"${home ? '' : ' hidden'}>
          <div class="setting-info">
            <p class="setting-desc">Settings, saves, shaders and logs are in another folder. Amer can keep everything in its own.</p>
          </div>
          <div class="setting-control-cell"><button type="button" class="btn sm" data-amer="home">Move into one folder</button></div>
        </div><div class="setting-row">
          <div class="setting-info">
            <p class="setting-desc">Delete caches, settings and mods to start fresh. Your saves are backed up to Downloads first.</p>
          </div>
          <div class="setting-control-cell"><button type="button" class="btn sm" data-amer="clean">Clean install</button></div>
        </div></div>
      </div>`
}

const ITEMS: { key: keyof Omit<Sizes, 'downloads'>; label: string; note: string; on: boolean }[] = [
  { key: 'cache', label: 'Shader and pipeline cache', note: 'Shaders compile again the next time you play.', on: true },
  { key: 'settings', label: 'Game and launcher settings', note: 'Back to defaults. Your folders and key bindings stay.', on: true },
  { key: 'mods', label: 'Mods installed by Amer', note: 'Kerosene, TrueKeys, VI Emotes, VISE', on: true },
  { key: 'logs', label: 'Logs and leftover downloads', note: '', on: true },
  { key: 'saves', label: 'Save games', note: 'Deleted only after the backup is verified.', on: false },
]

/** Shows a dialog; its buttons close it with their value. */
function ask(html: string, ready?: (dialog: HTMLDialogElement) => void): Promise<string> {
  const dialog = document.createElement('dialog')
  dialog.className = 'amer-dialog'
  dialog.innerHTML = `<form method="dialog">${html}</form>`
  document.body.append(dialog)
  translateDom(dialog)
  ready?.(dialog)
  dialog.showModal()
  return new Promise(done => dialog.addEventListener('close', () => {
    dialog.remove()
    done(dialog.returnValue)
  }))
}

async function clean(): Promise<void> {
  if (host.busy()) return host.notice(t('Wait for the current task to finish first.'), true)
  const { esc, formatBytes } = host
  const config = host.config()
  // At once, so that the click is seen: a large shader cache takes a while to count.
  let wait!: HTMLDialogElement
  const waiting = ask(`<h2>Clean install</h2><p role="status">Checking…</p><div class="amer-dialog-foot"><button class="btn" value="">Cancel</button></div>`, dialog => { wait = dialog })
  const sizes = await invoke<Sizes>('amer_clean_sizes', { config }).catch(error => { wait.close(); throw error })
  if (!wait.open) return
  wait.close()
  await waiting
  const rows = ITEMS.map(({ key, label, note, on }) => `<label><input type="checkbox" name="${key}"${on ? ' checked' : ''}${key === 'saves' && !sizes.saves ? ' disabled' : ''}>
      <span>${label}${note ? `<small>${note}</small>` : ''}</span><em data-no-i18n>${formatBytes(sizes[key])}</em></label>`).join('')
  const chosen: Record<string, boolean> = {}
  const answer = await ask(`<h2>Clean install</h2>
    <p>Choose what to delete. The game files are never touched.</p>
    <div class="amer-clean-list">${rows}</div>
    ${sizes.saves ? `<p>Your saves are backed up to Downloads first, and compared.</p><p data-no-i18n>${esc(sizes.downloads)}</p>` : '<p>No saves to back up.</p>'}
    <div class="amer-dialog-foot"><button class="btn" value="">Cancel</button><button class="btn primary" value="clean">Back up and delete</button></div>`, dialog => {
    const button = dialog.querySelector<HTMLButtonElement>('[value="clean"]')!
    const count = () => {
      for (const box of dialog.querySelectorAll<HTMLInputElement>('input')) chosen[box.name] = box.checked
      button.disabled = !Object.values(chosen).some(Boolean)
    }
    dialog.addEventListener('change', count)
    count()
  })
  if (answer !== 'clean') return
  if (host.busy()) return host.notice(t('Wait for the current task to finish first.'), true)
  host.notice(t('Deleting…'))
  const now = new Date()
  const date = [now.getFullYear(), now.getMonth() + 1, now.getDate()].map(n => String(n).padStart(2, '0')).join('-')
  const done = await invoke<Outcome>('amer_clean', { config, items: chosen, date })
  if (chosen.settings) localStorage.removeItem(OWNED)
  host.notice()
  await ask(`<h2>Clean install finished</h2>
    <p>${esc(t('{0} deleted.', formatBytes(done.freed)))}</p>
    ${done.backup ? `<p>${esc(t('Your saves are backed up and verified: {0}', done.backup.path))}</p><p>To bring them back, open Saves and import this folder.</p>` : ''}
    ${done.problems.length ? `<p class="amer-warn">Some items could not be deleted:</p><ul data-no-i18n>${done.problems.map(p => `<li>${esc(p)}</li>`).join('')}</ul>` : ''}
    <div class="amer-dialog-foot"><button class="btn primary" value="again" autofocus>Restart launcher</button></div>`)
  // Also after Esc: the page still shows, and would save, the old settings.
  await invoke('amer_restart')
}

/* ---- start ---- */

export function startAmer(from: Host): void {
  host = from
  const say = (error: unknown) => host.notice(error, true)
  document.addEventListener('change', event => {
    const box = event.target as HTMLInputElement
    if (box.dataset?.amerAddon) void turn(box.dataset.amerAddon as Addon, box.checked)
  })
  document.addEventListener('click', event => {
    const what = (event.target as Element).closest<HTMLElement>('[data-amer]')?.dataset.amer
    if (what === 'clean') void clean().catch(say)
    if (what === 'home') void moveHome().catch(say)
    if (what === 'keys') void invoke('amer_truekeys_editor', { config: host.config() }).catch(say)
  })
  window.setTimeout(() => void offerHome().then(offerOwned).catch(say), 5000)
  // The Mod Manager has switches for the same mods, and the game or its folder can be another one now.
  document.addEventListener('click', event => {
    if ((event.target as Element).closest('[data-tab="Mods"], [data-action="mods-refresh"], [data-work], [data-vtoggle], [data-vise]')) window.setTimeout(() => void read(), 600)
  })
  // What the add-ons do, such as VI Emotes' download, and why one could not start.
  let failed = ''
  void listen<[string, boolean]>('amer-note', ({ payload: [text, error] }) => {
    if (error) failed = text
    host.notice(text, error)
  })
  void listen<{ active: boolean }>('process-status', ({ payload }) => {
    if (payload.active || !failed) return
    const text = failed
    failed = ''
    window.setTimeout(() => host.notice(text, true), 500)
  })
}
