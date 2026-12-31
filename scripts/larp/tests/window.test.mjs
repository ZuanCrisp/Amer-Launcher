// Amer's window without a browser: the parts that decide something, and that every button is known.
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import test from 'node:test'

const ui = new URL('../../../app/ui/', import.meta.url)
const text = name => readFileSync(new URL(name, ui), 'utf8')
globalThis.window = { __TAURI__: { core: { invoke: async () => ({}) }, event: { listen() {} } }, addEventListener() {}, dispatchEvent() {} }
globalThis.document = { addEventListener() {}, documentElement: { style: { setProperty() {} }, dataset: {} } }
globalThis.addEventListener = () => {}
const { keyName, padLook, ACTIONS } = await import(new URL('keys.js', ui))
const { inkFor } = await import(new URL('look.js', ui))
const { bytes, esc } = await import(new URL('lib.js', ui))
const { isChanged, sliderText } = await import(new URL('settings.js', ui))
const { trophies, summary } = await import(new URL('pages.js', ui))

test('every button that the pages name exists in the launcher', () => {
  const bridge = readFileSync(new URL('../src-tauri/src/gui/amer.rs', ui), 'utf8')
  const known = new Set([...bridge.matchAll(/^ {4}\("(\w+)", [A-Z0-9_]+\),$/gm)].map(m => m[1]))
  assert.ok(known.size > 50)
  for (const file of readdirSync(ui).filter(f => f.endsWith('.js'))) {
    for (const [, name] of text(file).matchAll(/data-do="(\w+)"/g)) assert.ok(known.has(name), `${file}: ${name}`)
    for (const [, name] of text(file).matchAll(/pick\([^)]*'(ach\w+)'\)/g)) assert.ok(known.has(name), `${file}: ${name}`)
  }
})

test('every call of the pages is a command of the window', () => {
  const commands = new Set([...readFileSync(new URL('../src-tauri/src/window.rs', ui), 'utf8').matchAll(/#\[tauri::command\]\s*(?:async )?fn (\w+)/g)].map(m => m[1]))
  for (const file of readdirSync(ui).filter(f => f.endsWith('.js'))) {
    for (const [, name] of text(file).matchAll(/\b(?:invoke|send)\('(\w+)'/g)) assert.ok(commands.has(name), `${file}: ${name}`)
  }
})

test('keys get the names larp.exe reads', () => {
  for (const [code, name] of [['KeyW', 'W'], ['Digit1', '1'], ['F5', 'F5'], ['ShiftLeft', 'SHIFT'], ['ShiftRight', 'RSHIFT'], ['Numpad7', 'NUM7'], ['NumpadAdd', 'NUMADD'], ['Backquote', 'GRAVE'], ['MediaPlayPause', '']]) assert.equal(keyName(code), name)
  assert.equal(new Set(['flight_yaw_left', 'horn', 'jump', 'move_up'].filter(a => ACTIONS.includes(a))).size, 4)
})

test('the pictures follow the controller used last', () => {
  const pad = (id, timestamp) => ({ id, timestamp, connected: true })
  assert.equal(padLook([]), 'playstation')
  assert.equal(padLook([null, pad('Xbox 360 Controller (XInput)', 5)]), 'xbox')
  assert.equal(padLook([pad('Xbox', 5), pad('DualSense Wireless Controller (Vendor: 054c)', 9)]), 'playstation')
})

test('text is safe and numbers read well', () => {
  assert.equal(esc('<b a="1">&\''), '&lt;b a=&quot;1&quot;&gt;&amp;&#39;')
  assert.deepEqual([0, 12, 48e3, 21e6, 594091764, 6.4e9].map(bytes), ['0 MB', '1 KB', '48.0 KB', '21.0 MB', '594 MB', '6.4 GB'])
  assert.equal(inkFor('#ffffff'), '#0c0c0c')
  assert.equal(inkFor('#8b3df0'), '#ffffff')
})

test('settings say what they are', () => {
  assert.equal(sliderText({ key: 'frame_rate', range: { unit: 'fps' } }, '0'), 'Uncapped')
  assert.equal(sliderText({ key: 'x', range: { unit: '%' } }, '50'), '50 %')
  assert.ok(isChanged({ default: 'on' }, ['off']) && !isChanged({ default: 'On' }, ['on']))
  const rows = { upscaler: ['dlss', 'DLSS'], upscaler_mode: ['balanced', 'Balanced'], fg_multiplier: ['off', 'Off'], resolution: ['1920x1080', '1920×1080'] }
  assert.equal(summary({ home: { preset: 'PS5 Pro' }, settings: { rows } }), 'PS5 Pro, DLSS Balanced, 1920×1080')
})

test('the trophy button shows the progress, and nothing when achievements are off', () => {
  const html = trophies({ enabled: true, unlocked: 7, total: 54, score: 80, maxScore: 1000, percent: 12 })
  for (const part of ['Trophies: 7 / 54', '80 / 1000 G', '12%', 'width:12%']) assert.ok(html.includes(part), part)
  assert.equal(trophies({ enabled: false }), '')
})
