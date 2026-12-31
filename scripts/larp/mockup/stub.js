// Stands in for the launcher, so the window opens in a normal browser with data from a real run
// (AMER_DUMP in app/src-tauri/src/gui/amer.rs). Buttons that change data only change what is shown.
(() => {
  const { catalogue, state, native } = window.DUMP
  const GB = 'D:\\Games\\'
  // Native Setup half way, as a player sees it.
  window.NATIVE = {
    ...native, phase: 'running', running: true, ready: false, needed: true, source: GB + 'GTA VI', sourceReady: true, install: GB + 'Amer LARP', space: '212 GB free', spaceOk: true, disk: 'NTFS', insideSource: false,
    sourceText: 'Title files found', now: 'Texture pack 24 of 57', elapsed: '18 min', packs: [24, 57], packsText: '24 / 57 texture packs ready — 33 remaining', error: null, blocked: null,
    stages: native.stages.map((s, i) => ({ ...s, ...[{ state: 'done', badge: 'Done' }, { state: 'done', badge: 'Done' }, { state: 'running', badge: '41%', fraction: 0.41 }, { state: 'waiting', badge: 'Waiting' }][i] })),
    checks: [['Graphics card', 'NVIDIA GeForce RTX 5060'], ['Windows', 'Windows 11'], ['DirectStorage', 'Ready'], ['Free space', '212 GB on D:']].map(([title, text]) => ({ title, text, level: 'ready' })),
    action: { do: 'nativeCancel', label: 'Pause' }, canLeave: false,
  }
  const on = {}
  const items = state.achievements.items
  // A player who has started: the dump comes from an empty installation.
  items.slice(0, 7).forEach(item => Object.assign(item, { unlocked: true, percent: 100, status: 'Unlocked · 23 Dec 2026' }))
  Object.assign(state.achievements, { unlocked: 7, score: 80, percent: 12 })
  Object.assign(state, { page: 'home', live: true, writable: true, version: 'v0.9.1', native: null, game: 'D:\\Games\\GTA VI', titles: ['D:\\Games\\GTA VI', 'E:\\XboxGames\\GTA VI\\Content'], toast: null, banners: [] })
  state.home.presets.forEach(p => { p.selected = p.name === 'PS5 Pro' })
  state.home.preset = 'PS5 Pro'
  state.updates = { status: 'Up to date (v0.9.1)', checking: false, update: null, rollback: null }
  Object.assign(state.tools, { heap: 'Raise to 2048 MB · now 512 MB', steam: 'Shortcut with artwork', lastReport: null })
  Object.assign(state.shader, { dir: 'C:\\Users\\Player\\AppData\\Local\\larp-more-better\\cache-v080-a', size: '6.4 GB', old: null })
  state.mods.vise = { state: 'active', version: '0.9.9', newer: null, menu: true, rollback: null }
  state.mods.conflicts = []
  state.mods.anyActive = true
  state.largePages = { state: 'offer', text: 'A small CPU gain (about 1 to 2% FPS, steadier lows) from 2 MB memory pages. Windows asks for permission once, then sign out or restart.' }
  state.amer = { settings: { richPresence: true, kerosene: true, trueKeys: false, viEmotes: false, look: null }, emotes: { job: { step: null }, ready: false, size: 594091764, vise: true } }
  const day = 86400, now = 1798092000
  const id = 'saves-backup-v1-' + now + '000000000'
  const saves = {
    saves_now: { current: { slots: 4, otherProfiles: 0, newest: now - 3600, label: 'Ocean View, 31%' }, backups: [{ id, created: now - day, slots: 4, reason: 'Manual backup' }, { id: id + '1', created: now - 3 * day, slots: 3, reason: 'Before import from Amer or VODKA' }], others: [{ path: 'x', name: 'pre-mods-20261221-201500', slots: 3, newest: now - 4 * day }] },
    saves_find: [{ path: 'C:\\Users\\Player\\AppData\\Roaming\\app.skuza.vodka\\data\\7952987A\\saves', label: 'Amer or VODKA', chosen: false, slots: 6, otherProfiles: 0, newest: now - 2 * day }, { path: 'C:\\Users\\Player\\Downloads\\Amer Backup 2026-12-22\\7952987A\\saves', label: 'Amer Backup 2026-12-22', chosen: false, slots: 5, otherProfiles: 0, newest: now - 5 * day }],
    clean_sizes: { cache: 6.4e9, settings: 48e3, mods: 21e6, logs: 3.1e6, saves: 12e6, downloads: 'C:\\Users\\Player\\Downloads' },
    saves_preview: { source: 'C:\\old\\saves', slots: 6, newest: now - 2 * day, currentNewest: now, older: true, replacedSlots: [{ name: 'SARC0001' }, { name: 'SARC0002' }] },
    find_settings: [],
  }
  window.CALLS = []
  const run = (name, args) => {
    window.CALLS.push([name, args])
    if (name === 'boot') return { ...catalogue, state }
    if (name === 'find_settings') return catalogue.rows.filter(r => r.title.toLowerCase().includes(args.query.toLowerCase())).map(r => r.key)
    if (name in saves) return saves[name]
    if (name === 'page') state.page = args.name
    if (name === 'set') {
      const row = catalogue.rows.find(r => r.key === args.key)
      state.settings.rows[args.key] = [args.value, row.choices.find(c => c[0] === args.value)?.[1] ?? args.value, true, null]
    }
    if (name === 'bind') { state.settings.keysPreset = 'custom'; args.keys ? state.settings.bindings[args.action] = args.keys : delete state.settings.bindings[args.action] }
    if (name === 'addon') state.amer.settings[args.name] = args.on
    if (name === 'amer_look') state.amer.settings.look = args.look
    if (name === 'window_zoom') throw 'no zoom here'
    return structuredClone(state)
  }
  window.__TAURI__ = {
    core: { invoke: async (name, args) => {
      if (name === 'clean_sizes') await new Promise(done => setTimeout(done, 1500)) // As slow as with a large shader cache.
      return structuredClone(run(name, args))
    } },
    event: { listen: async (name, handler) => { on[name] = handler } },
  }
  window.PUSH = change => { Object.assign(state, change); on.state({ payload: structuredClone(state) }) }
})()
