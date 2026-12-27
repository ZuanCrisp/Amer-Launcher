// The settings pages. The rows come from larp-more-better, so a setting that it adds shows up by itself:
// GROUPS only decides where the known ones stand, and the rest goes under "More".
import { button, esc, icons, sent, toggle } from './lib.js'

const GROUPS = {
  graphics: [
    ['Upscaling and frame generation', ['upscaler', 'upscaler_mode', 'dlss_preset', 'ray_reconstruction', 'rr_raw', 'rr_mode', 'fg_backend', 'fg_multiplier', 'fg_camera', 'latency_mode', 'sharpening', 'sharpen_mode']],
    ['Textures and ray tracing', ['texture_detail', 'texture_bias', 'rt_ultra', 'aniso_16', 'view_distance', 'lod_scale']],
    ['Effects', ['motion_blur', 'motion_blur_scale', 'motion_blur_limit', 'depth_of_field', 'vignette', 'aim_vignette', 'heatwave']],
  ],
  display: [['Screen', ['resolution', 'window_mode', 'frame_pacing', 'frame_rate', 'vsync', 'no_tearing', 'sync_interval', 'background_fps']]],
  controls: [['Keyboard and mouse', ['kbm_enabled', 'preset', 'keyboard_driving', 'mixed_input', 'prompts', 'sensitivity', 'invert_y', 'native_aim', 'menu_mouse', 'first_person', 'first_person_fov', 'pad_first_person']]],
  experimental: [['DLSS 5 Neural Rendering', ['dlss_nr', 'dlss_nr_intensity', 'dlss_nr_structure', 'dlss_nr_tone', 'dlss_nr_skin', 'dlss_nr_build']]],
  prelaunch: [
    ['Start', ['console', 'monitor', 'movies']],
    ['Add-ons', ['ultimate_edition', 'vice_city_pack', 'extra_ids']],
    ['Memory and shaders', ['low_memory', 'stream_budget', 'vram_limit', 'prewarm_tier', 'shader_replace', 'ui_half']],
    ['Updates', ['check_on_startup', 'channel']],
  ],
}
const REST = { graphics: 'Shadows, water and detail', display: 'HDR', controls: 'DualSense', overlay: 'HUD and overlay', experimental: 'Rendering and fixes', raw: 'Raw Engine Tweaks' }

const [VALUE, LABEL, ENABLED, NOTE] = [0, 1, 2, 3]
export const shown = rows => rows.filter(row => row.kind !== 'preset')
export const isChanged = (row, now) => String(now?.[VALUE]).toLowerCase() !== String(row.default).toLowerCase()

/** The text beside a slider, as larp-more-better words it. */
export function sliderText(row, value) {
  const n = Number(value)
  if (n === 0 && row.key === 'frame_rate') return 'Uncapped'
  if (n === 0 && row.key === 'hdr_peak_nits') return 'Auto (EDID)'
  if (row.key === 'first_person_fov' && (n === 0 || n === row.range.min)) return 'Default'
  return row.range.unit ? `${n} ${row.range.unit}` : String(n)
}

function control(row, now, state) {
  const [value, label, enabled] = now, off = enabled ? '' : ' disabled', key = `data-set="${row.key}"`, name = esc(row.title)
  if (row.kind === 'toggle') return toggle(value === 'on', `${key} data-toggle`, row.title, !enabled)
  if (row.kind === 'slider') {
    const { min, max, step } = row.range, n = Math.min(max, Math.max(min, row.key === 'first_person_fov' && Number(value) === 0 ? min : Number(value) || 0))
    return `<div class="slider-control"><input type="range" class="slider-input" id="set-${row.key}" ${key} min="${min}" max="${max}" step="${step}" value="${n}" style="--fill:${(n - min) / (max - min) * 100}%" aria-label="${name}" aria-valuetext="${esc(label)}"${off}><span class="slider-readout">${esc(label)}</span></div>`
  }
  if (row.kind === 'text') {
    return `<input type="text" class="input lm-text" id="set-${row.key}" ${key} value="${esc(value)}" placeholder="None" spellcheck="false" autocomplete="off" aria-label="${name}"${off}>`
  }
  const choices = row.kind === 'monitor' ? state.settings.monitors : row.choices
  const at = choices.findIndex(([v]) => v.toLowerCase() === value.toLowerCase())
  if (choices.length > 7 || row.kind === 'monitor' || choices.some(([, text]) => text.length > 24)) {
    return `<div class="lm-select"><select id="set-${row.key}" ${key} aria-label="${name}"${off}>${at < 0 ? `<option selected>${esc(label)}</option>` : ''}${choices.map(([v, text], i) =>
      `<option value="${esc(v)}"${i === at ? ' selected' : ''}>${esc(text)}</option>`).join('')}</select>${icons.chevron}</div>`
  }
  const step = by => {
    const next = choices[at < 0 ? 0 : at + by]
    return `<button type="button" class="step" ${key} data-value="${esc(next?.[0])}" data-step="${by}" aria-label="${by < 0 ? 'Previous' : 'Next'}: ${name}"${next && enabled ? '' : ' disabled'}>${icons.chevron}</button>`
  }
  return `<div class="picker" role="group" aria-label="${name}">${step(-1)}<div class="choice"><span aria-live="polite">${esc(label)}</span><div class="pips" aria-hidden="true">${choices.map((_, i) => `<i${i === at ? ' class="on"' : ''}></i>`).join('')}</div></div>${step(1)}</div>`
}

function rowHtml(row, state) {
  const now = state.settings.rows[row.key]
  if (!now) return ''
  const guards = state.guards.filter(g => g.row === row.key), moved = isChanged(row, now)
  return `<div class="setting-row${moved ? ' is-modified' : ''}" data-key="${row.key}" data-row="${row.key}">
    <div class="setting-info"><div class="setting-label-row"><span class="setting-label">${esc(row.title)}</span>${moved ? '<span class="mod-dot" title="Changed from its default"></span>' : ''}${now[NOTE] ? `<span class="lm-tag">${esc(now[NOTE])}</span>` : ''}</div></div>
    <div class="setting-control-cell">${control(row, now, state)}</div></div>${guards.map(guard).join('')}`
}

export const guard = g => `<div class="lm-guard ${esc(g.severity)}" role="note"><div><b>${esc(g.title)}</b><span>${esc(g.detail)}</span></div><div class="lm-row">${sent(g.buttons)}</div></div>`
const group = (title, rows, state) => rows.length ? `<section class="settings-group" data-key="${esc(title)}"><div class="adv-section"><h3 class="adv-section-title">${esc(title)}</h3><div class="flat-rows">${rows.map(row => rowHtml(row, state)).join('')}</div></div></section>` : ''

/** What the side shows about a setting. It is filled in without drawing the page again. */
export function aboutRow(row, state) {
  if (!row) return ''
  const now = state.settings.rows[row.key]
  return `<h2>${esc(row.title)}</h2>${row.about ? `<p>${esc(row.about)}</p>` : ''}<p>${esc(row.help)}</p>
    ${isChanged(row, now) && now[ENABLED] && row.kind !== 'text' ? button(`${icons.revert}<span>Back to default</span>`, `data-reset="${row.key}"`, 'ghost') : ''}`
}

const search = query => `<div class="search-wrap"><span class="search-icon">${icons.search}</span><input type="text" class="input" id="find" value="${esc(query)}" placeholder="Search settings (/)" aria-label="Search settings" spellcheck="false" autocomplete="off"></div>`

function mfg(state) {
  if (!state.mfg) return ''
  const { installed, download, enabled } = state.mfg, off = enabled ? '' : ' disabled'
  return `<div class="lm-guard tip"><div><b>MFG Unlocker</b><span>${installed.length ? `Installed: ${esc(installed.join(', '))}` : 'Streamline frame generation on RTX 20 and 30, and 3× to 6× on RTX 40, need it.'}</span></div><div class="lm-row">
    ${installed.length ? button('Remove', `data-do="mfgRemove"${off}`) : button(esc(download), `data-do="mfgDownload"${off}`, 'primary')}${button('Choose a file…', `data-do="mfgInstall"${off}`)}</div></div>`
}

function sm86(state) {
  if (!state.sm86) return ''
  const { installed, enabled } = state.sm86, off = enabled ? '' : ' disabled'
  return `<div class="lm-guard tip"><div><b>SM86 frame generation</b><span>${installed ? 'Installed. Turn it on below, under its own settings.' : 'Frame generation for RTX 20 and 30 cards. It is downloaded from its own project.'}</span></div><div class="lm-row">
    ${installed ? button('Remove', `data-do="sm86Remove"${off}`) : button('Download', `data-do="sm86Download"${off}`, 'primary')}${button('Choose a file…', `data-do="sm86Install"${off}`)}</div></div>`
}

function sideCards(page, state) {
  if (page === 'experimental' && state.largePages) {
    const { state: on, text } = state.largePages
    return `<div class="lm-card"><h2>2 MB Large Pages</h2><p>${esc(text)}</p>${on === 'offer' ? button('Enable (asks for administrator)', 'data-do="largePages"') : ''}</div>`
  }
  if (page !== 'prelaunch') return ''
  const { status, checking, update, rollback } = state.updates
  return `<div class="lm-card"><h2>Updates</h2><p>${esc(status)}</p><div class="lm-stack">${button(checking ? 'Checking…' : 'Check for updates', 'data-do="updateCheck"', '', checking)}
    ${update ? button(`Update to ${esc(update.tag.replace(/^larp-/, ''))}`, 'data-do="updateApply"', 'primary', !update.download) + button('Release notes', 'data-do="updateOpen"', 'ghost') + button('Skip this version', 'data-do="updateSkip"', 'ghost') : ''}
    ${rollback ? button(esc(rollback), 'data-do="updateRollback"', 'ghost') : ''}</div></div>`
}

/** `view`: the search text and its matches, whether raw values are shown, and the setting the side is about. */
export function settingsPage(page, title, catalogue, state, view) {
  const all = shown(catalogue.rows), parts = []
  if (view.query) {
    const found = all.filter(row => view.matches.includes(row.key) && (row.page !== 'raw' || view.raw))
    for (const { name, title } of [...catalogue.pages, { name: 'raw', title: REST.raw }]) parts.push(group(title, found.filter(row => row.page === name), state))
  } else {
    const rows = all.filter(row => row.page === page), used = new Set()
    for (const [name, keys] of GROUPS[page] ?? []) {
      const list = keys.map(key => rows.find(row => row.key === key)).filter(Boolean)
      list.forEach(row => used.add(row))
      parts.push(group(name, list, state))
    }
    parts.push(group(REST[page] ?? 'More', rows.filter(row => !used.has(row)), state))
    if (page === 'graphics') parts.unshift(mfg(state), sm86(state))
    if (page === 'experimental') {
      const raw = all.filter(row => row.page === 'raw')
      parts.push(`<div class="lm-raw"><div><b>Raw Engine Tweaks</b><span>${raw.length} engine values for testing. Leave them alone unless you know what one does.</span></div>${button(view.raw ? 'Hide' : 'Show', `data-cmd="raw" aria-expanded="${view.raw}"`)}</div>`)
      if (view.raw) parts.push(group(REST.raw, raw, state))
    }
  }
  // Advice that belongs to no single setting.
  const loose = view.query ? [] : state.guards.filter(g => page === 'graphics' && !g.row)
  const body = loose.map(guard).join('') + parts.join('')
  const count = all.filter(row => row.page === page && isChanged(row, state.settings.rows[row.key]) && state.settings.rows[row.key][ENABLED]).length
  const focus = all.find(row => row.key === view.focus)
  const layout = page === 'controls' && !view.query ? `<div class="segmented" role="tablist" aria-label="Controls"><button type="button" class="seg-btn" role="tab" aria-selected="${!view.layout}" aria-checked="${!view.layout}" data-cmd="layout-off">Settings</button><button type="button" class="seg-btn" role="tab" aria-selected="${view.layout}" aria-checked="${view.layout}" data-cmd="layout-on">Button layout</button></div>` : ''
  const head = `<div class="lm-head"><h1>${esc(title)}</h1>${layout}<div class="grow"></div>${view.layout && page === 'controls' ? '' : search(view.query)}${['graphics', 'display'].includes(page) ? button('Import preset', 'data-do="presetImport"') + button('Export preset', 'data-do="presetExport"') : ''}</div>`
  return { head, body: `<div class="lm-cols"><div class="lm-list">${body || `<p class="lm-empty">No setting matches “${esc(view.query)}”.</p>`}</div>
    <div class="lm-side"><div class="lm-card" id="about">${aboutRow(focus, state) || `<h2>${esc(title)}</h2><p>Point at a setting to read what it does. Changes are saved at once.</p>`}</div>
    ${sideCards(page, state)}${count && !view.query ? `<div class="lm-row">${button(`Reset this page (${count})`, 'data-cmd="reset-page"', 'ghost')}</div>` : ''}</div></div>` }
}
