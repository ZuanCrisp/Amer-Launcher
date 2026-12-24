// Theme, Palette Studio and interface size. Saved with Amer's settings, so an update keeps them.
import { $, button, draw, esc, icons, invoke, note } from './lib.js'

const TOKENS = [
  ['bg', 'Base'], ['surface', 'Surface'], ['fg', 'Text'], ['accent', 'Accent'], ['bg-elevated', 'Panel'],
  ['surface-hover', 'Surface hover'], ['border', 'Hairline'], ['border-strong', 'Strong border'], ['fg-muted', 'Muted text'],
  ['fg-subtle', 'Subtle text'], ['accent-fg', 'Accent text'], ['ok', 'Ready'], ['warn', 'Caution'], ['danger', 'Error'],
]
const THEMES = [
  ['amer', 'Amer', 'Midnight & violet', 'dark', '#090714 #1a1433 #f8f1fc #8b3df0 #110d22 #251d47 #2c2354 #473a80 #b8a6c9 #8b7a9e #ffffff #4ade80 #fbbf24 #ff8a7a'],
  ['maroon', 'Maroon', 'Black & deep maroon', 'dark', '#0b0708 #1d1114 #f7efed #b91c3f #140c0e #28171b #2e1b20 #4a2a32 #b5a0a1 #7d6668 #fff4f2 #4ade80 #fbbf24 #ff8a5c'],
  ['obsidian', 'Obsidian', 'Deep matte black', 'dark', '#0c0c0c #181818 #f2f2f2 #f5f5f5 #121212 #222222 #262626 #3e3e3e #a3a3a3 #6e6e6e #0c0c0c #7fa68a #bfa06c #bf7575'],
  ['paper', 'Paper', 'Warm editorial white', 'light', '#f7f6f3 #efede8 #141413 #141413 #fdfdfc #e5e2db #dedbd4 #b5b0a6 #52504c #827f78 #fdfdfc #3f6b4b #7e5b20 #943d3d'],
  ['vice', 'Vice', 'Midnight plum & sunset pink', 'dark', '#0b0714 #1d132e #fff6fb #ff4d8d #140d21 #291c40 #32224c #5a3880 #c4b1d8 #8771a1 #160510 #2ee6c5 #ffb454 #ff5c6c'],
  ['ocean', 'Ocean', 'Deep navy & neon aqua', 'dark', '#06111a #112638 #eef9ff #18e0d0 #0b1b29 #19354d #1f3f59 #32688f #9dc3d8 #6289a1 #04151a #3ef0a8 #ffc266 #ff667a'],
  ['leonida', 'Leonida', 'Tropical dusk & amber gold', 'dark', '#120a0d #28171e #fff5ee #ff9442 #1c1015 #362029 #472a36 #754356 #d1aeb9 #966e7b #1a0a04 #34e0b8 #ffd166 #ff4f79'],
  ['zinc', 'Zinc', 'Cool neutral dark', 'dark', '#18181b #27272c #f4f4f6 #f4f4f6 #1f1f23 #313138 #32323a #4d4d59 #a1a1aa #71717a #18181b #7ea68d #c2a46e #c67d81'],
  ['chalk', 'Chalk', 'Crisp studio gray', 'light', '#e6e6e4 #dcdcd9 #171717 #1a1a1a #f0f0ee #d0d0cc #c4c4c0 #92928d #4a4a48 #72726f #f5f5f3 #386144 #755318 #8c3838'],
  ['ink', 'Ink', 'Pure high-contrast B&W', 'dark', '#000000 #111111 #ffffff #ffffff #080808 #1d1d1d #2c2c2c #686868 #c2c2c2 #808080 #000000 #ffffff #b8b8b8 #ffffff'],
].map(([id, name, tagline, scheme, colours]) => {
  const list = colours.split(' ')
  return { id, name, tagline, scheme, tokens: Object.fromEntries(TOKENS.map(([key], i) => [key, list[i]])) }
})
const SIZES = [['auto', 'Auto'], ['0.9', '90%'], ['1', '100%'], ['1.15', '115%'], ['1.3', '130%'], ['1.5', '150%']]
const HEX = /^#[\da-f]{6}$/i

let look = { theme: 'amer', colours: {}, size: 'auto' }

const theme = () => THEMES.find(t => t.id === look.theme) ?? THEMES[0]
const colour = key => HEX.test(look.colours[key] ?? '') ? look.colours[key].toLowerCase() : theme().tokens[key]
const changed = () => Object.keys(look.colours).length > 0

/** Black or white, whichever reads better on `hex`. */
export function inkFor(hex) {
  const channel = at => {
    const c = parseInt(hex.slice(at, at + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  const light = 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
  return (light + 0.05) / 0.0533 > 1.05 / (light + 0.05) ? '#0c0c0c' : '#ffffff'
}

let zoom = 1
/** The window's pages are drawn for 1280 x 800; a larger window gets a little larger text, not twice the size. */
export function applySize() {
  const fit = Math.min(innerWidth * zoom / 1280, innerHeight * zoom / 800)
  const auto = Math.min(1.35, Math.max(0.8, fit < 1 ? fit : 1 + (fit - 1) * 0.3))
  const next = look.size === 'auto' ? Math.round(auto * 20) / 20 : Number(look.size)
  if (next === zoom || !(innerWidth > 0)) return
  invoke('window_zoom', { factor: next }).then(() => { zoom = next }).catch(() => {})
}

export function applyLook(saved) {
  look = {
    theme: THEMES.some(t => t.id === saved?.theme) ? saved.theme : 'amer',
    colours: Object.fromEntries(Object.entries(saved?.colours ?? {}).filter(([k, v]) => TOKENS.some(([key]) => key === k) && HEX.test(v))),
    size: SIZES.some(([id]) => id === saved?.size) ? saved.size : 'auto',
  }
  const root = document.documentElement
  root.dataset.theme = look.theme
  root.style.colorScheme = theme().scheme
  for (const [key] of TOKENS) root.style.setProperty('--' + key, colour(key))
  applySize()
}

function save(next) {
  applyLook({ ...look, ...next })
  drawPalette()
  window.dispatchEvent(new Event('look'))
  invoke('amer_look', { look }).catch(error => note(error, true))
}

export function lookSection() {
  const chips = THEMES.map(t => `<button type="button" class="theme-chip" data-theme-id="${t.id}" aria-pressed="${t.id === look.theme && !changed()}" title="${esc(`${t.name} · ${t.tagline}`)}">
    <span class="theme-chip-dots" aria-hidden="true">${['bg', 'surface', 'accent'].map(k => `<span style="background:${t.tokens[k]}"></span>`).join('')}</span>
    <span class="theme-chip-name">${t.name}</span></button>`).join('')
  return `<section class="lm-sec" aria-labelledby="look-title"><h2 class="lm-label" id="look-title">Appearance</h2>
    <div class="lm-line"><b>Theme</b><div class="theme-presets-inline" role="group" aria-label="Theme">${chips}</div></div>
    <div class="lm-line"><b>Palette Studio</b>${button(changed() ? `${esc(theme().name)}, your colours` : 'Edit colours', 'data-cmd="palette"')}</div>
    <div class="lm-line"><b>Interface size</b><div class="segmented" role="radiogroup" aria-label="Interface size">${SIZES.map(([id, name]) =>
      `<button type="button" class="seg-btn" role="radio" aria-checked="${id === look.size}" data-size="${id}">${name}</button>`).join('')}</div></div></section>`
}

function drawPalette() {
  const field = ([key, name]) => `<div class="swatch-field" data-key="${key}"><span class="swatch-field-label">${name}</span><div class="swatch-input-row">
    <input type="color" class="swatch-picker" data-colour="${key}" value="${colour(key)}" aria-label="${name}">
    <input type="text" class="swatch-hex" data-colour="${key}" value="${colour(key)}" maxlength="7" spellcheck="false" aria-label="${name}, as a hex number"></div></div>`
  draw($('#palette-body'), `<h3 class="lm-label">Main colours</h3><div class="lm-swatches">${TOKENS.slice(0, 4).map(field).join('')}</div>
    <h3 class="lm-label">Details</h3><div class="lm-swatches">${TOKENS.slice(4).map(field).join('')}</div>`)
}

export function openPalette(open) {
  if (open) drawPalette()
  $('#palette').classList.toggle('open', open)
  $('#palette').inert = !open
  $('#palette-back').classList.toggle('open', open)
  $('#app-frame').inert = open
  if (open) $('#palette input')?.focus()
}

document.addEventListener('click', event => {
  const target = event.target.closest?.('[data-theme-id],[data-size],[data-palette],#palette-back')
  if (!target) return
  if (target.dataset.themeId) save({ theme: target.dataset.themeId, colours: {} })
  else if (target.dataset.size) save({ size: target.dataset.size })
  else if (target.dataset.palette === 'reset') save({ colours: {} })
  else openPalette(false)
})
document.addEventListener('change', event => {
  const key = event.target.dataset?.colour
  if (!key) return
  const value = event.target.value.trim().toLowerCase()
  if (!HEX.test(value)) return note('Use a colour like #8b3df0', true)
  const colours = { ...look.colours, [key]: value }
  if (key === 'accent' && !look.colours['accent-fg']) colours['accent-fg'] = inkFor(value)
  event.target.blur()
  save({ colours })
})
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && $('#palette').classList.contains('open')) openPalette(false)
})
