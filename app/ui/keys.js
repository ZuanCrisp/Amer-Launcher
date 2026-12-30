// The controller layout: what each button does, as Amer showed it, with the keyboard key for the same action.
// larp.exe reads its controller buttons as they are, so the buttons are shown and the keys can be changed.
import { $$, button, esc, icons, invoke, note } from './lib.js'

// Buttons 0 to 15: A B X Y, LB RB LT RT, LS RS, D-pad up down left right, Menu, View. 16 and 17: the sticks.
// Each action: name, button(s), the runner's key names, keys that always work beside them.
const GROUPS = [
  ['Moving and camera', '', [
    ['Move forward', [16], 'move_up'], ['Move back', [16], 'move_down'], ['Move left', [16], 'move_left'], ['Move right', [16], 'move_right'],
    ['Look around', [17], '', 'Mouse'], ['Walk slowly', [16], 'walk'],
  ]],
  ['On foot', '', [
    ['Sprint', [0], 'sprint'], ['Jump and climb', [2], 'jump'], ['Crouch', [8], 'crouch'], ['Look behind', [9], 'look_behind', 'Middle mouse'],
    ['Get into a vehicle', [3], 'enter_vehicle'], ['Interact', [13], 'interact'], ['Focus', [8, 9], 'focus'],
  ]],
  ['Combat', '', [
    ['Fire', [7], 'shoot_key', 'Left mouse'], ['Aim', [6], 'aim_key', 'Right mouse'], ['Reload, cancel and melee', [1], 'reload'],
    ['Weapon wheel', [4], 'weapon_wheel'], ['Take cover', [5], 'cover'],
  ]],
  ['Driving', 'Horn, radio and headlights need Keyboard driving, in Controls.', [
    ['Accelerate', [7], 'shoot_key', 'Left mouse'], ['Brake and reverse', [6], 'aim_key', 'Right mouse'], ['Handbrake', [0], 'handbrake'],
    ['Fire from the vehicle', [5], 'cover'], ['Horn', [8], 'horn'], ['Radio', [12], 'radio_wheel'], ['Headlights', [13], 'headlights'],
    ['Get out', [3], 'enter_vehicle'],
  ]],
  ['Flying', 'These keys work only in the pilot\'s seat.', [
    ['Throttle up', [7], 'flight_throttle_up'], ['Throttle down', [6], 'flight_throttle_down'], ['Yaw left', [2], 'flight_yaw_left'],
    ['Yaw right', [1], 'flight_yaw_right'], ['Nose down', [16], 'flight_pitch_down'], ['Nose up', [16], 'flight_pitch_up'],
    ['Roll left', [16], 'flight_roll_left'], ['Roll right', [16], 'flight_roll_right'], ['Fire', [5], 'flight_fire'], ['Landing gear', [8], 'flight_gear'],
  ]],
  ['Phone and menus', '', [
    ['Phone, and up in menus', [10], 'dpad_up'], ['Quick navigation, and down in menus', [11], 'dpad_down'], ['Left', [12], 'dpad_left'],
    ['Right', [13], 'dpad_right'], ['Confirm', [0], 'confirm'], ['Cancel', [1], 'cancel'], ['Camera view', [15], 'view'], ['Map', [15], 'map'],
    ['Pause menu', [14], 'menu'], ['Pause menu, second key', [14], 'pause'],
  ]],
  ['Puzzles', 'Hold the key and move the mouse: the stick follows it.', [
    ['Left stick with the mouse', [16], 'left_stick_drag'], ['Right stick with the mouse', [17], 'right_stick_drag'],
  ]],
]
export const ACTIONS = GROUPS.flatMap(([, , rows]) => rows.map(row => row[2])).filter(Boolean)
const LAYOUTS = [['default', 'Modern PC'], ['classic', 'Classic PC'], ['vodka', 'VODKA']]

const DARK = '#1b1b21', RIM = '#5a5a66', LIGHT = '#f2f2f5', DIM = '#3e3e48'
const FACE = { playstation: ['#7cb2f0', '#f06a78', '#e096d8', '#52d1a8'], xbox: ['#6cc24a', '#f0554a', '#4a96f0', '#f2c23a'] }
const NAMES = {
  playstation: ['Cross', 'Circle', 'Square', 'Triangle', 'L1', 'R1', 'L2', 'R2', 'L3', 'R3'],
  xbox: ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'LS', 'RS'],
}
const REST = ['D-pad up', 'D-pad down', 'D-pad left', 'D-pad right', 'Options / Menu', 'Touchpad / View', 'Left stick', 'Right stick']
const name = (at, look) => at < 10 ? NAMES[look][at] : REST[at - 10]
const svg = (width, body) => `<svg class="pad-icon" viewBox="0 0 ${width} 24" width="${width}" height="24" aria-hidden="true">${body}</svg>`
const disc = `<circle cx="12" cy="12" r="11.2" fill="${DARK}" stroke="${RIM}" stroke-width="1.2"/>`
const plate = width => `<rect x="0.6" y="0.6" width="${width - 1.2}" height="22.8" rx="7" fill="${DARK}" stroke="${RIM}" stroke-width="1.2"/>`
const word = (x, text, size, fill = LIGHT) => `<text x="${x}" y="12" dy="0.36em" text-anchor="middle" font-size="${size}" font-weight="700" font-family="system-ui, sans-serif" fill="${fill}">${text}</text>`
const bars = (from, to) => [8, 12, 16].map(y => `<path d="M${from} ${y}H${to}" stroke="${LIGHT}" stroke-width="1.8" stroke-linecap="round"/>`).join('')

function picture(at, look) {
  const ps = look === 'playstation'
  if (at < 4) {
    const colour = FACE[look][at]
    if (!ps) return svg(24, disc + word(12, 'ABXY'[at], 13, colour))
    const pen = `fill="none" stroke="${colour}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"`
    return svg(24, disc + [`<path d="M7.6 7.6l8.8 8.8M16.4 7.6l-8.8 8.8" ${pen}/>`, `<circle cx="12" cy="12" r="5" ${pen}/>`,
      `<rect x="7.6" y="7.6" width="8.8" height="8.8" ${pen}/>`, `<path d="M12 6.6 17.3 15.8H6.7Z" ${pen}/>`][at])
  }
  if (at < 8) return svg(34, plate(34) + word(17, NAMES[look][at], 11))
  if (at < 10) return svg(24, disc + word(12, NAMES[look][at], 10))
  if (at < 14) {
    const arms = ['M10.3 4.8h3.4V12h-3.4z', 'M10.3 12h3.4v7.2h-3.4z', 'M4.8 10.3H12v3.4H4.8z', 'M12 10.3h7.2v3.4H12z']
    return svg(24, disc + arms.map((d, arm) => `<path d="${d}" fill="${arm === at - 10 ? LIGHT : DIM}"/>`).join(''))
  }
  if (at === 14) return ps ? svg(28, plate(28) + bars(9, 19)) : svg(24, disc + bars(7.5, 16.5))
  if (at === 15) {
    return ps ? svg(40, plate(40) + `<rect x="7" y="5.5" width="26" height="13" rx="3" fill="none" stroke="${LIGHT}" stroke-width="1.6"/>`)
      : svg(24, disc + `<rect x="6.2" y="7.2" width="8" height="6.2" rx="1" fill="none" stroke="${LIGHT}" stroke-width="1.5"/><rect x="9.8" y="10.6" width="8" height="6.2" rx="1" fill="${DARK}" stroke="${LIGHT}" stroke-width="1.5"/>`)
  }
  return svg(24, disc + `<circle cx="12" cy="12" r="5.6" fill="${DIM}" stroke="${LIGHT}" stroke-width="1.4"/>` + word(12, at === 16 ? 'L' : 'R', 9))
}

const isPlayStation = pad => /\b054c\b|dualsense|dualshock|wireless controller|playstation/i.test(pad.id)
let chosen = ''
/** As the game's own prompts: the connected controller used last, else PlayStation. */
export function padLook(pads = navigator.getGamepads?.() ?? []) {
  if (chosen) return chosen
  const last = pads.filter(p => p?.connected).reduce((used, pad) => !used || pad.timestamp > used.timestamp ? pad : used, null)
  return last && !isPlayStation(last) ? 'xbox' : 'playstation'
}

const PRETTY = {
  SHIFT: 'Shift', CTRL: 'Ctrl', ALT: 'Alt', SPACE: 'Space', ENTER: 'Enter', ESC: 'Esc', TAB: 'Tab', CAPSLOCK: 'Caps Lock', BACKSPACE: 'Backspace',
  UP: 'Up', DOWN: 'Down', LEFT: 'Left', RIGHT: 'Right', MOUSE1: 'Left mouse', MOUSE2: 'Right mouse', MOUSE3: 'Middle mouse', MOUSE4: 'Mouse 4', MOUSE5: 'Mouse 5',
  NUMADD: 'Num +', NUMSUBTRACT: 'Num −', NUMMULTIPLY: 'Num ×', NUMDIVIDE: 'Num ÷', NUMDECIMAL: 'Num .', PAGEUP: 'Page Up', PAGEDOWN: 'Page Down',
}
const pretty = key => PRETTY[key] ?? (/^NUM\d$/.test(key) ? 'Num ' + key.slice(3) : key.length > 1 && !/^F\d+$/.test(key) ? key[0] + key.slice(1).toLowerCase() : key)

/** The runner's name of a pressed key, or '' for one it cannot use. */
export function keyName(code) {
  const direct = /^Key([A-Z])$/.exec(code) ?? /^Digit(\d)$/.exec(code) ?? /^(F\d{1,2})$/.exec(code)
  if (direct) return direct[1]
  const pad = /^Numpad(\d)$/.exec(code)
  if (pad) return 'NUM' + pad[1]
  return {
    ShiftLeft: 'SHIFT', ShiftRight: 'RSHIFT', ControlLeft: 'CTRL', ControlRight: 'RCTRL', AltLeft: 'ALT', AltRight: 'RALT', Space: 'SPACE', Enter: 'ENTER',
    Tab: 'TAB', CapsLock: 'CAPSLOCK', Backspace: 'BACKSPACE', ArrowUp: 'UP', ArrowDown: 'DOWN', ArrowLeft: 'LEFT', ArrowRight: 'RIGHT', Insert: 'INSERT',
    Delete: 'DELETE', Home: 'HOME', End: 'END', PageUp: 'PAGEUP', PageDown: 'PAGEDOWN', NumpadAdd: 'NUMADD', NumpadSubtract: 'NUMSUBTRACT',
    NumpadMultiply: 'NUMMULTIPLY', NumpadDivide: 'NUMDIVIDE', NumpadDecimal: 'NUMDECIMAL', NumpadEnter: 'ENTER', Minus: 'MINUS', Equal: 'EQUALS', Comma: 'COMMA',
    Period: 'PERIOD', Slash: 'SLASH', Semicolon: 'SEMICOLON', BracketLeft: 'LBRACKET', BracketRight: 'RBRACKET', Backslash: 'BACKSLASH', Backquote: 'GRAVE', Quote: 'QUOTE',
  }[code] ?? ''
}

let waiting = ''
const redraw = () => window.dispatchEvent(new Event('look'))

export function layoutPage(state, catalogue) {
  const look = padLook(), own = state.settings.bindings, preset = state.settings.keysPreset
  const usual = Object.fromEntries(catalogue.defaultKeys)
  const pads = at => `<span class="pad-icons" data-pads="${at.join(' ')}">${at.map(a => picture(a, look)).join('')}</span><span class="pad-names">${at.map(a => name(a, look)).join(' + ')}</span>`
  const row = ([label, at, action, also]) => {
    const keys = (own[action] ?? usual[action] ?? '').toUpperCase()
    const list = keys && keys !== 'NONE' ? keys.split(',').map(k => `<kbd>${esc(pretty(k.trim()))}</kbd>`).join('') : ''
    const moved = action && own[action] !== undefined && preset === 'custom' && own[action].toUpperCase() !== (usual[action] ?? '')
    const cell = !action ? '' : waiting === action
      ? `<span class="kb-capture-prompt" role="status">Press a key or mouse button. Esc cancels.</span>`
      : `${moved ? `<button type="button" class="btn sm icon-only ghost" data-unbind="${action}" title="Reset ${esc(label)}" aria-label="Reset ${esc(label)}">${icons.revert}</button>` : ''}
        <button type="button" class="lm-keys" data-bind="${action}" title="Change the key" aria-label="${esc(`${label}: ${keys || 'no key'}. Change`)}"${state.writable ? '' : ' disabled'}>${list || '<i>Set a key</i>'}</button>`
    return `<div class="lm-pad" data-key="${esc(label)}"><span class="lm-pad-name">${esc(label)}</span><span class="lm-pad-button">${pads(at)}</span>
      <span class="lm-pad-keys">${also ? `<small>${also}</small>` : ''}${cell}</span></div>`
  }
  const groups = GROUPS.map(([title, hint, rows]) => `<section class="settings-group" data-key="${title}"><div class="adv-section"><h3 class="adv-section-title">${title}</h3>
    ${hint ? `<p class="lm-hint">${hint}</p>` : ''}<div class="flat-rows">${rows.map(row).join('')}</div></div></section>`).join('')
  return `<div class="lm-cols"><div class="lm-list"><div class="lm-pad lm-pad-head"><span>Action</span><span>Controller</span><span>Keyboard and mouse</span></div>${groups}</div>
    <div class="lm-side"><div class="lm-card"><h2>Keyboard layout</h2><p>Start from a ready layout, then click any key to change it.</p>
      <div class="lm-stack">${LAYOUTS.map(([id, title]) => button(title, `data-layout="${id}" aria-pressed="${preset === id}"`, preset === id ? 'primary' : '', !state.writable)).join('')}</div>
      ${preset === 'custom' ? '<p>You changed some keys. Choosing a layout replaces them.</p>' : ''}</div>
    <div class="lm-card"><h2>Button pictures</h2><div class="segmented" role="radiogroup" aria-label="Button pictures">${[['', 'Auto'], ['playstation', 'PlayStation'], ['xbox', 'Xbox']].map(([id, title]) =>
      `<button type="button" class="seg-btn" role="radio" aria-checked="${chosen === id}" data-pad-look="${id}">${title}</button>`).join('')}</div>
      <p>The game uses the controller's buttons as shown. To swap buttons on the controller itself, use Steam Input or its own app.</p></div></div></div>`
}

function finish(action, keys) {
  waiting = ''
  invoke('bind', { action, keys }).then(state => window.dispatchEvent(new CustomEvent('state', { detail: state }))).catch(error => { note(error, true); redraw() })
}

document.addEventListener('click', event => {
  const target = event.target.closest?.('[data-bind],[data-unbind],[data-layout],[data-pad-look]')
  if (!target || waiting) return
  const { bind, unbind, layout, padLook: look } = target.dataset
  if (bind) { waiting = bind; redraw() }
  else if (unbind) finish(unbind, '')
  else if (layout) invoke('keys_preset', { name: layout }).then(state => window.dispatchEvent(new CustomEvent('state', { detail: state }))).catch(error => note(error, true))
  else { chosen = look; redraw() }
})
// While a row waits, every key and mouse button is its answer.
addEventListener('keydown', event => {
  if (!waiting) return
  event.preventDefault()
  event.stopImmediatePropagation()
  if (event.repeat) return
  if (event.code === 'Escape') { waiting = ''; return redraw() }
  const key = keyName(event.code)
  if (key) finish(waiting, key)
  else note('The game cannot use that key. Press another one.', true)
}, true)
addEventListener('mousedown', event => {
  if (!waiting) return
  event.preventDefault()
  event.stopImmediatePropagation()
  finish(waiting, 'MOUSE' + [1, 3, 2, 4, 5][event.button])
}, true)
for (const kind of ['mouseup', 'auxclick', 'contextmenu']) {
  addEventListener(kind, event => { if (waiting || event.button > 2) event.preventDefault() }, true)
}
addEventListener('blur', () => { if (waiting) { waiting = ''; redraw() } })
/** The pictures follow a controller that is plugged in or picked up. */
export const followPads = () => {
  let look = padLook()
  setInterval(() => {
    if (document.hidden || !$$('[data-pads]').length || padLook() === look) return
    look = padLook()
    redraw()
  }, 500)
}
