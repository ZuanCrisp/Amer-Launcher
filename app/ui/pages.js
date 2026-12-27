// Home, Mods, Tools and the smaller pages, with larp-more-better's buttons.
import { bytes, button, esc, icons, sent, toggle } from './lib.js'
import { lookSection } from './look.js'

const page = (head, body) => ({ head, body })
const back = (title, to = 'tools', more = '') => `<div class="lm-head">${button(icons.back, `data-page="${to}" aria-label="Back" title="Back"`, 'icon-only')}<h1>${esc(title)}</h1><div class="grow"></div>${more}</div>`
const what = (state, rows) => key => state.settings.rows[key]?.[1] ?? rows[key] ?? ''

/** "PS5 Pro, DLSS Balanced, 2× FG, 2560×1440", for the bar at the bottom. */
export function summary(state) {
  const label = key => state.settings.rows[key]?.[1] ?? '', on = key => !['off', ''].includes(state.settings.rows[key]?.[0] ?? '')
  return [state.home.preset, on('upscaler') ? `${label('upscaler')} ${label('upscaler_mode')}` : '', on('fg_multiplier') ? `${label('fg_multiplier')} FG` : '', label('resolution')].filter(Boolean).join(', ')
}

export const banners = state => state.banners.map((b, i) => `<div class="lm-banner${b.alert ? ' alert' : ''}" data-key="b${i}" role="${b.alert ? 'alert' : 'status'}"><span>${esc(b.text)}</span><div class="lm-row">${sent(b.buttons)}</div></div>`).join('')

/** The trophy button: progress at a glance, and the way to all achievements. */
export function trophies({ enabled, unlocked, total, score, maxScore, percent }) {
  if (!enabled) return ''
  return `<button type="button" class="lm-trophy" data-page="achievements" aria-label="${esc(`Trophies: ${unlocked} of ${total}, ${score} of ${maxScore} G, ${percent}%. Show all`)}">
    <span class="lm-trophy-icon">${icons.trophy}</span><span class="lm-trophy-text"><b>Trophies: ${unlocked} / ${total}</b><span><em>${score} / ${maxScore} G</em><i>${percent}%</i></span></span>
    <span class="lm-trophy-bar" aria-hidden="true"><span style="width:${percent}%"></span></span></button>`
}

function health({ checking, issues, checks }) {
  if (!checks) return `<div class="lm-card lm-health"><div class="hd"><h2>System health</h2></div><p>${checking ? 'Checking your PC…' : 'Your PC is checked when the launcher opens.'}</p></div>`
  const pill = issues ? `<span class="lm-pill">${issues} issue${issues > 1 ? 's' : ''}</span>` : '<span class="lm-pill good">All good</span>'
  return `<div class="lm-card lm-health"><div class="hd"><h2>System health</h2>${pill}</div><div class="lm-checks">${checks.map(c => `<div class="lm-check ${c.severity.toLowerCase()}" data-key="${esc(c.id)}"><i></i>
    <div title="${esc(c.detail)}"><b>${esc(c.title)}</b><small>${esc(c.detail)}</small></div><div class="lm-row">${sent(c.buttons)}</div></div>`).join('')}</div></div>`
}

export function home(state) {
  const { home: h, mods, writable } = state, own = h.presets.filter(p => !p.builtIn)
  const setup = !!state.native?.needed
  const ready = setup ? 'Finish the setup to play' : !state.live ? 'Larp files not found' : state.gameRunning ? 'Game running' : state.game ? 'Ready to play' : 'Choose your game'
  const chip = (label, attrs, on) => `<button type="button" class="btn${on ? ' on' : ''}" ${attrs}${on === undefined ? '' : ` aria-pressed="${on}"`}>${label}</button>`
  const modText = mods.clean ? 'Clean Session: mods off' : mods.anyActive ? `Mods: ${mods.vise.state === 'active' ? 'VISE + ' : ''}${mods.active} active` : 'Mods'
  const card = p => `<button type="button" class="lm-preset" role="radio" aria-checked="${p.selected}" data-act="${p.id}" data-key="${p.id}"${writable ? '' : ' disabled'}><em>${p.recommended ? 'RECOMMENDED' : ''}</em><b>${esc(p.name)}</b><span>${esc(p.about)}</span></button>`
  return page('', `${banners(state)}<div class="lm-hero"><div><h1>${ready}</h1><p class="sub">${esc(summary(state))}</p><p class="path">${esc(state.game ?? 'No game folder yet')}</p>
    ${trophies(state.achievements)}
    <div class="lm-chips">${state.native ? chip('Native Setup', 'data-page="native"', !state.native.ready || undefined) : ''}${setup ? '' : chip(state.game ? 'Change game' : 'Choose game', 'data-do="browse"')}${chip(h.inSteam ? 'In Steam' : 'Add to Steam', 'data-page="tools"')}${chip('Saves', 'data-page="saves"')}${chip(esc(modText), 'data-page="mods"')}</div></div>${health(state.health)}</div>
    <div class="lm-label">Quality preset</div>
    <div class="lm-presets" role="radiogroup" aria-label="Quality preset">${h.presets.filter(p => p.builtIn).map(card).join('')}</div>
    ${own.length ? `<div class="lm-label">Your presets</div><div class="lm-presets">${own.map(card).join('')}</div>` : ''}${h.presetNotice ? `<p class="lm-hint">${esc(h.presetNotice)}</p>` : ''}`)
}

const ADDONS = [
  ['richPresence', 'Discord Rich Presence', 'Shows your region, vehicle and radio station on your Discord profile.', 'discord-rpc'],
  ['kerosene', 'Kerosene trainer', 'Story-mode mod menu. Press F4, or RB + D-pad left.', 'kerosene'],
  ['trueKeys', 'TrueKeys', "The game's own keyboard and mouse controls, with key icons.", 'truekeys'],
  ['viEmotes', 'VI Emotes', '157 dances and emotes on a wheel: hold B in the game. Runs on VISE.', 'vi-emotes'],
]

function addons({ amer, writable }) {
  const { settings, emotes } = amer
  const extra = {
    trueKeys: settings.trueKeys ? button('Key bindings', 'data-cmd="truekeys"') : '',
    viEmotes: emotes.job.step
      ? `<div class="lm-progress" role="progressbar" aria-label="VI Emotes" aria-valuenow="${Math.round((emotes.job.fraction ?? 0) * 100)}"><span style="width:${(emotes.job.fraction ?? 0.04) * 100}%"></span></div><small>${esc(emotes.job.step)}</small>`
      : emotes.job.error ? `<small class="bad">${esc(emotes.job.error)}</small>${button('Try again', 'data-addon-retry')}`
        : settings.viEmotes && !emotes.ready ? button(`Download (${bytes(emotes.size)})`, 'data-addon-retry') : settings.viEmotes ? '' : `<small>Turning it on downloads ${bytes(emotes.size)} once.</small>`,
  }
  return `<div class="lm-label">Amer add-ons</div><div class="lm-addons">${ADDONS.map(([key, name, about, link]) => `<div class="lm-addon${settings[key] ? ' on' : ''}" data-key="${key}"><div class="lm-addon-top"><b>${name}</b>${toggle(settings[key], `data-addon="${key}"`, name, !writable || (key === 'viEmotes' && !!emotes.job.step))}</div>
    <p>${about}</p>${extra[key] ?? ''}<button type="button" class="lm-link" data-link="${link}">Project page</button></div>`).join('')}</div>`
}

function vise({ vise: v }) {
  const text = { none: 'Loads .luau scripts, .asi plugins and stream files. Not installed yet.', active: `Version ${v.version} is on. Press F4 or Insert in the game for its menu.`, paused: `Version ${v.version} is off: scripts and plugins do not load.`, foreign: 'Another xinput1_4.dll is in bin. Installing VISE backs it up first.' }[v.state]
  const installed = ['active', 'paused'].includes(v.state)
  return `<div class="lm-card"><h2>VISE mod loader</h2><p>${esc(v.newer ? `Version ${v.newer} is out. You have ${v.version}.` : text)}</p>
    ${installed ? `<div class="lm-line"><span>VISE</span>${toggle(v.state === 'active', 'data-do="viseMaster"', 'VISE')}</div>${v.menu === null ? '' : `<div class="lm-line"><span>Trainer menu (F4)</span>${toggle(v.menu, 'data-do="viseMenu"', 'Trainer menu')}</div>`}` : ''}
    <div class="lm-row">${button(v.newer ? `Update to ${esc(v.newer)}` : installed ? 'Check for updates' : 'Install VISE', 'data-do="viseInstall"', installed && !v.newer ? '' : 'primary')}${button('From a ZIP…', 'data-do="viseZip"', 'ghost')}${v.rollback ? button(`Back to ${esc(v.rollback)}`, 'data-do="viseRollback"', 'ghost') : ''}</div></div>`
}

export function mods(state, view) {
  const { mods: m, writable } = state, items = m.items.filter(i => view.filter === 'All' || i.filter === view.filter)
  const item = i => `<div class="lm-mod${i.enabled ? '' : ' off'}" data-key="${esc(i.folder + i.name)}"><div><b>${esc(i.name)}</b><small>${esc([i.kind, i.folder, bytes(i.size), i.shadowed ? 'another copy is used' : ''].filter(Boolean).join(' · '))}</small><small>${esc(i.about)}</small></div>
    ${button('Show', `data-act="${i.id + 2}"`, 'ghost')}${button('Delete', `data-act="${i.id + 3}"`, 'ghost', !writable || i.protected)}${toggle(i.enabled, `data-act="${i.id + 1}"`, i.name, !writable || i.protected)}</div>`
  const conflicts = m.conflicts.map(c => `<div class="lm-guard ${esc(c.severity)}"><div><b>${esc(c.title)}</b><span>${esc(c.detail)}</span></div><div class="lm-row">${sent(c.buttons)}</div></div>`).join('')
  return page(`<div class="lm-head"><h1>Mods</h1><div class="grow"></div>${button('Add mod…', 'data-do="modAdd"', 'primary', !writable)}</div>`, `${addons(state)}
    <div class="lm-cols"><div><div class="lm-label">Your own mods <div class="segmented" role="radiogroup" aria-label="Kind of mod">${m.filters.map(f => `<button type="button" class="seg-btn" role="radio" aria-checked="${f === view.filter}" data-filter="${f}">${f}</button>`).join('')}</div></div>
      ${conflicts}${items.map(item).join('') || `<p class="lm-empty">${m.items.length ? 'No mod of this kind.' : 'No mods yet. Drop a ZIP, script, plugin or DLL anywhere in this window.'}</p>`}
      <div class="lm-row">${button('Mods folder', 'data-do="modOpenRoot"')}${button('Scripts', 'data-do="modDirScripts"', 'ghost')}${button('Plugins', 'data-do="modDirPlugins"', 'ghost')}${button('Stream', 'data-do="modDirStream"', 'ghost')}</div></div>
    <div class="lm-side">${vise(m)}<div class="lm-card"><div class="lm-addon-top"><h2>Clean Session</h2>${toggle(m.clean, 'data-do="modClean"', 'Clean Session', !writable)}</div><p>Starts the game without any mod or add-on, to find out what causes a problem.</p></div></div></div>`)
}

export function tools(state) {
  const { tools: t, shader, achievements: a, writable, updates } = state
  const tile = (title, about, attrs, extra = '') => `<button type="button" class="lm-tool" ${attrs}><b>${title}</b><span>${esc(about)}</span>${extra}</button>`
  return page(`<div class="lm-head"><h1>Tools</h1><div class="grow"></div><span class="lm-hint">${esc(updates.status)}</span>${button(updates.checking ? 'Checking…' : 'Check for updates', 'data-do="updateCheck"', '', updates.checking)}</div>`, `<div class="lm-tools">
    ${tile('Shader cache', `${shader.size} in ${shader.portable ? 'the launcher folder' : shader.custom ? 'your folder' : 'the default folder'}`, 'data-page="shader"')}${tile('Saves', 'Import, back up and restore', 'data-page="saves"')}${tile('Snapshots', 'Earlier settings', 'data-page="snapshots"')}
    ${tile('Achievements', `${a.unlocked} of ${a.total}, ${a.score} G`, 'data-page="achievements"')}${tile('Add to Steam', t.steam, 'data-do="steam"')}${tile('Desktop shortcut', 'Start the launcher from your desktop', 'data-do="desktop"')}
    ${tile('NVIDIA shader heap', t.heap, 'data-do="heap"')}${tile('Bug report', t.includeSave ? 'ZIP of logs with your newest save' : 'ZIP of logs, kept on your PC', 'data-do="report"')}${tile('Logs', 'Launcher and game logs', 'data-do="logs"')}
    ${tile('Settings file', 'lmb.toml, all settings in one file', 'data-do="lmbFile"')}${state.native ? tile('Native Setup', state.native.packsText, 'data-page="native"') : tile('Bug reports', 'The folder with your reports', 'data-do="bugReports"')}${tile('Overlay & HUD', 'F9 and F10 settings', 'data-page="overlay"')}</div>
    ${t.lastReport ? `<div class="lm-line"><span>Last report: ${esc(t.lastReport)}</span>${button('Show file', 'data-do="reportReveal"')}</div>` : ''}
    <section class="lm-sec"><h2 class="lm-label">Options</h2>
      <div class="lm-line"><span><b>Newest save in bug reports</b></span>${toggle(t.includeSave, 'data-do="includeSave"', 'Newest save in bug reports')}</div>
      <div class="lm-line"><span><b>Close Steam when adding the shortcut</b></span>${toggle(t.closeSteam, 'data-do="consent"', 'Close Steam when adding the shortcut')}</div>
      ${t.steamAccounts > 1 ? `<div class="lm-line"><b>Steam account</b>${button(`${t.steamAccount} of ${t.steamAccounts}`, 'data-do="account"')}</div>` : ''}
      ${state.largePages ? `<div class="lm-line"><span><b>2 MB Large Pages</b> ${esc(state.largePages.text)}</span>${state.largePages.state === 'offer' ? button('Enable', 'data-do="largePages"') : ''}</div>` : ''}
      <div class="lm-line"><span><b>Presets</b> Share your settings as a file.</span><span class="lm-row">${button('Import…', 'data-do="presetImport"', '', !writable)}${button('Export', 'data-do="presetExport"')}</span></div>
      <div class="lm-line"><span><b>Allow a custom larp.exe</b> Turns off the check of the runner's file. Only for developers.</span>${toggle(t.customExe, 'data-cmd="custom-exe"', 'Allow a custom larp.exe')}</div></section>
    ${lookSection()}
    <section class="lm-sec"><h2 class="lm-label">Clean install</h2><div class="lm-line"><span>Delete caches, settings and mods to start fresh. Your saves are backed up to Downloads first.</span><span class="lm-row">${button('Clear shader cache', 'data-cmd="clear-cache"', 'ghost', !writable)}${button('Clean install…', 'data-cmd="clean"', '', !writable)}</span></div></section>
    <p class="lm-foot">Amer LARP runs the game with the official larp.exe of <button type="button" class="lm-link" data-link="larp">larp-more-better</button>. <button type="button" class="lm-link" data-link="amer">Amer on GitHub</button></p>`)
}

export function shaderPage(state) {
  const { shader: s, writable } = state
  return page(back('Shader cache'), `<div class="lm-card lm-wide"><p>${s.portable ? 'Launcher folder' : s.custom ? 'Your folder' : 'Default folder'} · ${esc(s.size)}</p><p class="path">${esc(s.dir)}</p>
    <div class="lm-row">${button('Choose folder…', 'data-do="cachePick"', '', !writable)}${button('Keep it beside the launcher', `data-do="cachePortable" aria-pressed="${s.portable}"`, s.portable ? 'primary' : '', !writable)}${button('Default folder', 'data-do="cacheReset"', 'ghost', !writable || !s.custom)}${button('Open folder', 'data-do="cacheOpen"', 'ghost')}</div></div>
    <div class="lm-line"><span>Without it the game compiles its shaders again, and the first session may stutter.</span>${button('Clear shader cache', 'data-cmd="clear-cache"', '', !writable)}</div>
    ${s.old ? `<div class="lm-line"><span>An older version's cache is still on your drive.</span>${sent([s.old])}</div>` : ''}`)
}

export function snapshotsPage(state) {
  const { items, newer, older } = state.snapshots
  return page(back('Snapshots'), `<p class="lm-hint">The launcher keeps your settings before each change. Restoring one can be undone.</p>
    ${items.map(i => `<div class="lm-line" data-key="${esc(i.time)}"><span><b>${esc(i.time)}</b> ${esc(i.summary)}</span>${button('Restore', `data-act="${i.id}"`, '', !state.writable)}</div>`).join('') || '<p class="lm-empty">No saved settings yet.</p>'}
    <div class="lm-row">${newer ? button('Newer', 'data-do="newer"') : ''}${older ? button('Older', 'data-do="older"') : ''}</div>`)
}

export function achievementsPage(state, view) {
  const a = state.achievements, o = a.options, items = (a.items ?? []).filter(i => view.unlocked === 'All' || i.unlocked === (view.unlocked === 'Unlocked'))
  const pick = (label, value, name) => `<div class="lm-line"><span>${label}</span><div class="picker"><button type="button" class="step" data-do="${name}" data-dir="-1" aria-label="Previous: ${label}">${icons.chevron}</button><div class="choice"><span>${esc(value)}</span></div><button type="button" class="step" data-do="${name}" data-dir="1" data-step="1" aria-label="Next: ${label}">${icons.chevron}</button></div></div>`
  return page(back('Achievements', 'home', `<div class="segmented" role="radiogroup" aria-label="Show">${['All', 'Unlocked', 'Locked'].map(f => `<button type="button" class="seg-btn" role="radio" aria-checked="${f === view.unlocked}" data-unlocked="${f}">${f}</button>`).join('')}</div>`), `
    <div class="lm-total"><b>${a.unlocked} of ${a.total}</b><span>${a.score} / ${a.maxScore} G</span><div class="lm-progress" role="progressbar" aria-label="All achievements" aria-valuenow="${a.percent}"><span style="width:${a.percent}%"></span></div><i>${a.percent}%</i></div>
    <div class="lm-cols"><div class="lm-trophies">${items.map((i, n) => `<div class="lm-award ${esc(i.tier.toLowerCase())}${i.unlocked ? ' won' : ''}" data-key="a${n}"><span class="lm-trophy-icon">${icons.trophy}</span><div><b>${esc(i.title)}</b><small>${esc(i.about)}</small></div><div><b>${i.score} G</b><small>${esc(i.status)}</small></div></div>`).join('') || '<p class="lm-empty">Nothing here yet.</p>'}</div>
    <div class="lm-side"><div class="lm-card"><h2>In the game</h2><div class="lm-line"><span>Achievements</span>${toggle(a.enabled, 'data-do="achEnabled"', 'Achievements')}</div>${o ? `${pick('Messages', o.toasts, 'achToasts')}${pick('Position', o.position, 'achPosition')}
      <div class="lm-line"><span>Sound</span>${toggle(o.sound, 'data-do="achSound"', 'Sound')}</div>${pick('Volume', o.volume + '%', 'achVolume')}<div class="lm-line"><span>Hide secrets</span>${toggle(o.secrets, 'data-do="achSecrets"', 'Hide secrets')}</div><div class="lm-line"><span>Progress messages</span>${toggle(o.progress, 'data-do="achProgress"', 'Progress messages')}</div>` : ''}</div>
      <div class="lm-card"><h2>Progress</h2><p>Bring progress over from other launchers on this PC.</p><div class="lm-stack">${button('Import progress', 'data-do="achImport"', '', !state.writable)}${button('Reset progress', 'data-do="achReset"', 'ghost', !state.writable)}</div></div></div></div>`)
}

/** Native Setup: larp-more-better 0.9 makes the game's files on this PC, from the title files the player owns. */
export function nativePage({ native: n }) {
  if (!n) return page(back('Native Setup', 'home'), '<p class="lm-empty">This installation does not need it.</p>')
  const heads = { checking: 'Checking your PC…', ready: 'Ready to play', running: n.canceling ? 'Stopping…' : 'Working', blocked: 'Something needs your attention', failed: 'Setup stopped', resumable: 'Continue where you left off', fresh: 'Ready to start' }
  const folder = (title, path, text, name, label, bad, off = n.running) => `<div class="lm-line lm-folder${bad ? ' bad' : ''}"><span><b>${title}</b><small class="path">${esc(path ?? 'Not chosen yet')}</small><small>${esc(text)}</small></span>${button(label, `data-do="${name}"`, path ? '' : 'primary', off)}</div>`
  const stage = (s, i) => `<li class="lm-stage ${s.state}" data-key="s${i}"><i aria-hidden="true">${s.state === 'done' ? icons.check : s.state === 'failed' ? icons.close : i + 1}</i><div><b>${esc(s.title)}</b><small>${esc(s.text)}</small>
    ${s.state === 'running' || s.state === 'paused' ? `<div class="lm-progress${s.fraction === null ? ' moving' : ''}" role="progressbar" aria-label="${esc(s.title)}"${s.fraction === null ? '' : ` aria-valuenow="${Math.round(s.fraction * 100)}"`}><span style="width:${s.fraction === null ? 25 : s.fraction * 100}%"></span></div>` : ''}</div><em>${esc(s.badge)}</em></li>`
  const go = n.action ? button(esc(n.action.label), `data-do="${n.action.do}"`, n.action.do === 'nativeCancel' ? '' : 'primary lm-go') : ''
  return page(back('Native Setup', 'home', `<span class="lm-pill ${n.phase === 'ready' ? 'good' : ''}">${heads[n.phase] ?? ''}</span>`), `
    <p class="lm-hint">This version makes the game's own files on your PC, from the title files you own. You do it once: the texture packs need about 65 GB and take a while, and you can pause at any time.</p>
    ${n.error ? `<div class="lm-guard critical" role="alert"><div><b>Setup stopped</b><span>${esc(n.error)}</span></div><div class="lm-row">${button('Copy', 'data-do="nativeCopyError"', 'ghost')}${button('Logs', 'data-do="logs"', 'ghost')}</div></div>` : n.blocked ? `<div class="lm-guard warning" role="status"><div><b>Before you can start</b><span>${esc(n.blocked)}</span></div></div>` : ''}
    <div class="lm-cols"><div><div class="lm-card">${folder('Your title files', n.source, n.sourceText, 'nativeSource', n.source ? 'Change…' : 'Choose folder…', n.source && !n.sourceReady && n.phase !== 'checking')}
      ${folder('Install folder', n.install, `${n.space} · ${n.disk}`, 'nativeInstall', 'Change…', n.insideSource || !n.spaceOk)}</div>
      <ol class="lm-stages">${n.stages.map(stage).join('')}</ol></div>
    <div class="lm-side"><div class="lm-card"><h2>${heads[n.phase] ?? ''}</h2><p aria-live="polite">${esc(n.running || n.phase === 'checking' ? n.now : n.packsText)}</p>${n.running ? `<p>${esc(n.elapsed)}</p>` : ''}<div class="lm-stack">${go}</div>
        <div class="lm-line"><span><b>Pre-bake shaders</b><small>${esc(n.shaders.about)}</small></span>${toggle(n.shaders.baked, 'data-do="nativeShaders"', 'Pre-bake shaders', !n.shaders.can)}</div></div>
      <div class="lm-card"><h2>Your PC</h2><div class="lm-checks">${n.checks.map(c => `<div class="lm-check ${{ ready: '', checking: 'tip', advisory: 'warning', required: 'critical' }[c.level] ?? ''}" data-key="${esc(c.title)}"><i></i><div title="${esc(c.text)}"><b>${esc(c.title)}</b><small>${esc(c.text)}</small></div></div>`).join('')}</div></div></div></div>`)
}

export function launchingPage({ launch }) {
  const f = launch?.fraction ?? null
  return page('', `<div class="lm-center"><div class="lm-card"><h1>Starting the game</h1><p>${esc(launch?.phase ?? 'Finishing')}</p>
    <div class="lm-progress${f === null ? ' moving' : ''}" role="progressbar" aria-label="Start of the game"${f === null ? '' : ` aria-valuenow="${Math.round(f * 100)}"`}><span style="width:${f === null ? 25 : f * 100}%"></span></div>
    <p>${esc(launch?.message ?? '')}</p><p class="lm-hint">The launcher steps aside when the game opens, and comes back when you quit.</p>${button(launch?.canceled ? 'Stopping…' : 'Cancel', 'data-do="cancel"', '', !launch || launch.canceled)}</div></div>`)
}

export function crashPage({ crash }) {
  return page('', crash ? `<div class="lm-center"><div class="lm-card lm-wide"><p class="lm-hint">The game closed unexpectedly</p><h1>${esc(crash.title)}</h1><p>${esc(crash.summary)}</p><p class="path">Exit code ${esc(crash.code)}${crash.shaders.length ? ` · Shaders in use: ${esc(crash.shaders.slice(0, 4).join(', '))}` : ''}</p>
    <div class="lm-row">${sent(crash.buttons)}</div></div></div>` : '')
}

export function setupPage(state) {
  const step = Number(state.page.slice(5)), { setup, home: h } = state
  const next = (label, attrs = 'data-do="next"', off = false) => `<div class="lm-row lm-setup-go">${step > 1 || setup.done ? button('Back', 'data-do="back"', 'ghost') : ''}${button(label, attrs, 'primary', off)}</div>`
  const steps = {
    1: () => `<h1>Choose your game</h1><p>The folder that holds the game's own files.</p>
      <div class="lm-stack">${state.titles.map((t, i) => `<button type="button" class="lm-tool" data-do="title" data-plus="${i}" aria-pressed="${t === state.game || t === state.game + '\\'}"><b>${esc(t.split(/[\\/]/).filter(Boolean).pop())}</b><span>${esc(t)}</span></button>`).join('') || '<p class="lm-empty">No game was found by itself.</p>'}</div>
      <div class="lm-row">${button(`${icons.folder}<span>Browse…</span>`, 'data-do="browse"')}</div>${state.game ? `<p class="path">Selected: ${esc(state.game)}</p>` : ''}${next('Next', 'data-do="next"', !state.game)}`,
    2: () => `<h1>Pick a quality preset</h1><p>${setup.vram ? `Recommended for ${esc(setup.gpu ?? 'your graphics card')} (${Math.round(setup.vram / 1024)} GB).` : 'You can change it at any time on Home.'}</p>
      <div class="lm-presets" role="radiogroup" aria-label="Quality preset">${h.presets.filter(p => p.builtIn).map(p => `<button type="button" class="lm-preset" role="radio" aria-checked="${p.selected}" data-act="${p.id}"><em>${p.recommended ? 'RECOMMENDED' : ''}</em><b>${esc(p.name)}</b><span>${esc(p.about)}</span></button>`).join('')}</div>${next('Next')}`,
    3: () => `<h1>Ready to play</h1><p>${esc([setup.gpu, setup.display].filter(Boolean).join(' · '))}</p>
      <div class="lm-line"><span><b>Add to Steam</b> A shortcut with artwork.</span>${toggle(setup.steam, 'data-do="steam"', 'Add to Steam')}</div>
      <div class="lm-line"><span><b>Saves from another launcher</b> Bring them over after this.</span>${button('Find my saves', 'data-cmd="setup-saves"')}</div>${next('Finish', 'data-do="done"')}`,
  }
  return page('', `<div class="lm-center"><div class="lm-card lm-wide"><p class="lm-hint">Setup, step ${step} of 3</p>${steps[step]?.() ?? ''}</div></div>`)
}
