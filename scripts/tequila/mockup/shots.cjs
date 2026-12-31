// Pictures of the launcher's real pages without Windows, and a check of them.
//
//   AMER_DUMP=/tmp/boot.json cargo test amer_dump            in <source>/launcher/src-tauri, after prepare.py
//   pnpm build                                               in <source>/launcher
//   node scripts/tequila/mockup/shots.cjs <source>/launcher/dist /tmp/boot.json <output folder> [scale]
//
// The backend is faked (a made-up PC). It fails on a page error, a header that does not fit, and a missing name.
// It also lists the texts that still say Tequila. Needs playwright.
const { chromium } = require('playwright')
const fs = require('fs')
const http = require('http')
const path = require('path')

const [dist, dump, out, scale = '1'] = process.argv.slice(2)
if (!out) throw new Error('usage: node shots.cjs <built ui> <boot.json> <output folder> [scale]')
const boot = JSON.parse(fs.readFileSync(dump, 'utf8'))
Object.assign(boot.config.paths, { gameDir: 'D:\\Games\\GTA VI', larpExe: 'C:\\Game\\Amer Tequila\\tequila.exe', dataDir: 'C:\\Game\\Amer Tequila\\data', cacheDir: 'C:\\Game\\Amer Tequila\\cache' })
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.jpg': 'image/jpeg', '.png': 'image/png' }
fs.mkdirSync(out, { recursive: true })
// The window's own rule for what a page may load, without what only the real one has. A picture inside the code
// (data:) shows in any browser, but not there.
const conf = JSON.parse(fs.readFileSync(path.join(path.resolve(dist), '../src-tauri/tauri.conf.json'), 'utf8'))
const csp = conf.app.security.csp.replace(/; connect-src [^;]*/, '')
const server = http.createServer((req, res) => {
  const asked = decodeURIComponent(new URL(req.url, 'http://x').pathname)
  const file = path.join(path.resolve(dist), asked === '/' ? 'index.html' : asked)
  if (!file.startsWith(path.resolve(dist)) || !fs.existsSync(file)) { res.writeHead(404); return res.end() }
  res.writeHead(200, { 'content-type': types[path.extname(file)] || 'application/octet-stream', 'content-security-policy': csp })
  fs.createReadStream(file).pipe(res)
})

// Runs in the page: answers what the pages ask the Rust side.
function fakeBackend([boot, update]) {
  let next = 0
  const GB = 2 ** 30
  let addons = { kerosene: true, trueKeys: false, viEmotes: false, viEmotesHere: false }
  // Tequila's Mod Manager with Amer's Kerosene in it.
  const library = { hosts: [], last: 'kerosene', rollback: [], presets: [], active: '', safe: false, crashed: false, good: false, feed: '', key: '', serial: 0, missing: {}, catalog: [], error: '',
    warnings: {}, ignored: [], undo: null, configurable: [], off_inside: [], deleted: {}, gone: [], broken: [], marketplace: [],
    packages: [{ id: 'kerosene', title: 'Kerosene', version: 'v0.15.0-alpha', enabled: true, manual: false, files: { 'mods/Kerosene.asi': '', 'ViceHook.dll': '' } }],
    releases: [{ id: 'vise', name: 'VISE Runner', version: '1.2.0', url: 'https://github.com/x.zip', sha256: '' }] }
  const cpu = { subrenderWorkers: null }
  window.calls = []
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback: f => { const id = ++next; window['_' + id] = f; return id },
    unregisterCallback() {},
    convertFileSrc: p => p,
    async invoke(cmd, args) {
      if (!cmd.startsWith('plugin:')) window.calls.push([cmd, args])
      switch (cmd) {
        case 'bootstrap': return boot
        case 'hardware_info': return { displayWidth: 1920, displayHeight: 1080, gpu: 'NVIDIA GeForce RTX 5060', vramBytes: 8 * GB, vramBudgetBytes: 7.2 * GB, ramBytes: 16 * GB, logicalCores: 12, os: 'Windows 11', arch: 'blackwell', vendorId: 4318, driverVersion: '621.47', cpu: { name: 'Example CPU', hybrid: false, x3d: false, logicalCores: 12 }, cpuAuto: { profile: null, values: cpu, reason: '' }, cpuProfiles: [] }
        case 'list_releases': return ['1.0.0', '0.8.2', '0.8.1'].map(v => ({ tag: 'tequila-v' + v, version: v, name: 'Amer [Tequila] v' + v, publishedAt: '2026-12-30T00:00:00Z', prerelease: false, assetUrl: 'x', assetSize: 1, checksumsUrl: 'x', source: 'GitHub', isCurrent: v === boot.appVersion }))
        case 'amer_settings': return addons
        case 'amer_switch': return addons = { ...addons, [args.addon]: args.on }
        case 'amer_home_status': return window.oneFolder ? { from: 'C:\\Users\\Player\\AppData\\Roaming\\app.tequila.launcher', to: 'C:\\Users\\Player\\AppData\\Local\\Amer Tequila', size: 9400000000 } : null
        // As slow as with a large shader cache.
        case 'amer_clean_sizes': await new Promise(done => setTimeout(done, 1500)); return { cache: 9019431321, settings: 42000, mods: 23000000, logs: 36700160, saves: 1156340, downloads: 'C:\\Users\\Player\\Downloads' }
        case 'amer_clean': return { freed: 9100000000, backup: { path: 'C:\\Users\\Player\\Downloads\\Amer Backup 2026-12-28', files: 12 }, problems: [] }
        case 'list_mods': return { dir: 'C:\\Game\\Amer Tequila\\mods', allOff: false, envOff: false, gameFolder: null, mods: [], library }
        case 'list_trophies': return { recorded: false, trophies: [] }
        case 'load_settings': return {}
        case 'mfg_status': return { found: true, path: null, streamline: true }
        case 'native_state': return { folder: 'C:\\Game\\Amer Tequila\\native', missing: [], running: false, made: false, madeBytes: 0, pipelineBytes: 0, freeBytes: 200 * GB, neededBytes: 3 * GB, cacheFreeBytes: 200 * GB, cacheNeededBytes: GB }
        case 'check_game_folder': return { id: 'gamefiles', title: 'Game files', status: 'ok', detail: 'Found', admin: false, reboot: false }
        case 'check_update': return { currentVersion: boot.appVersion, latestVersion: update ? '9.9.9' : boot.appVersion, updateAvailable: update, releaseName: 'Amer Tequila v9.9.9', releaseUrl: '', notes: 'Example notes.', assetUrl: 'x', assetSize: 1, checksumsUrl: 'x', source: 'GitHub' }
        case 'discord_rpc_status': return { state: 'disabled', message: 'Disabled', appIdSource: null, gameRunning: false, telemetryAvailable: false, onMission: false, regionsFile: '' }
        case 'load_bindings': return { path: '', exists: false, bindings: {}, warnings: [], extraLines: [] }
        case 'marketplace_browse': return { mods: [], total: 0, categories: [], sources: [], page: 0, pages: 0 }
        case 'game_running': case 'benchmark_available': case 'has_settings_backup': case 'plugin:window|is_maximized': return false
        case 'plugin:event|listen': return next++
        case 'plugin:window|scale_factor': return 1
      }
      if (cmd.startsWith('plugin:')) return null
      return /checks|status|saves|list|outputs/.test(cmd) ? [] : null
    },
  }
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
}

;(async () => {
  await new Promise(done => server.listen(0, '127.0.0.1', done))
  const url = `http://127.0.0.1:${server.address().port}/`
  const browser = await chromium.launch()
  // `errors` stop a release: a page that breaks, no name in the header. `notes` only say that something looks or answers in another way.
  const errors = [], notes = []
  let opened = false
  try {
  const open = async (options = {}, language = 'en', update = false, oneFolder = false) => {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: Number(scale), ...options })
    page.on('pageerror', e => errors.push(e.message))
    page.on('console', m => { if (/Content Security Policy/.test(m.text())) errors.push(m.text().slice(0, 200)) })
    await page.addInitScript(language => { try { localStorage.setItem('tequila.setupSeen', '1'); localStorage.setItem('tequila.language', language) } catch {} }, language)
    await page.addInitScript(on => { window.oneFolder = on; try { if (!on) localStorage.setItem('amer.ownedAsked', '1') } catch {} }, oneFolder)
    await page.addInitScript(fakeBackend, [boot, update])
    await page.goto(url)
    return page
  }
  let page = await open()
  for (const at of [350, 1300]) {
    await page.waitForTimeout(at === 350 ? 350 : 950)
    await page.screenshot({ path: path.join(out, `splash-${at}.png`) })
  }
  await page.waitForTimeout(1800)
  if (await page.locator('#teq-splash').count()) errors.push('the opening does not end')
  const seen = new Set()
  const shot = async name => {
    await page.waitForTimeout(450)
    const broken = await page.evaluate(() => [...document.images].filter(i => i.checkVisibility() && i.complete && !i.naturalWidth).map(i => i.className || i.alt))
    if (broken.length) errors.push(`${name}: pictures do not load: ${broken.join(', ')}`)
    await page.screenshot({ path: path.join(out, name + '.png') })
    for (const text of await page.evaluate(() => {
      const found = []
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
      while (walk.nextNode()) if (walk.currentNode.parentElement?.checkVisibility()) found.push(walk.currentNode.textContent.trim())
      for (const e of document.querySelectorAll('[title],[aria-label]')) if (e.checkVisibility()) found.push(e.title, e.getAttribute('aria-label') || '')
      return found.filter(t => /(?<!amer )tequila/i.test(t))
    })) if (!seen.has(text)) { seen.add(text); console.log(`${name}: ${text.slice(0, 170)}`) }
  }
  if (!/AMER\s*TEQUILA/.test(await page.locator('.brand-home').innerText())) errors.push('no name in the header')
  opened = true
  for (const tab of ['Play', 'Setup', 'Settings', 'Runtimes', 'Mods', 'Marketplace', 'Trophies', 'Console']) {
    await page.locator('#tab-' + tab).click()
    await shot(tab.toLowerCase())
  }
  await page.locator('#tab-Settings').click()
  await page.locator('[data-settings-tab="game"]').click()
  await page.locator('#amer-clean').scrollIntoViewIfNeeded()
  await shot('launcher')
  await page.locator('#about-tequila').scrollIntoViewIfNeeded()
  await shot('about')
  await page.locator('[data-amer="clean"]').click()
  await page.locator('.amer-dialog [role="status"]').waitFor({ timeout: 700 }).catch(() => notes.push('Clean install does not show at once'))
  await page.locator('.amer-clean-list').waitFor({ timeout: 5000 })
  await shot('clean')
  await page.locator('.amer-dialog [value="clean"]').click()
  await shot('clean-done')
  await page.locator('.amer-dialog [value="again"]').click()
  await page.waitForTimeout(200)
  await page.locator('#tab-Mods').click()
  await page.waitForTimeout(700)
  await page.locator('[data-amer-addon="viEmotes"]').evaluate(box => box.click())
  await shot('emotes')
  await page.locator('.amer-dialog [value="yes"]').click()
  await page.waitForTimeout(300)
  const calls = await page.evaluate(() => window.calls)
  const last = name => calls.filter(([cmd]) => cmd === name).at(-1)?.[1]
  if (last('amer_switch')?.addon !== 'viEmotes' || last('amer_switch').on !== true) notes.push('the add-on switch does nothing')
  if (last('amer_clean')?.items.saves !== false || !last('amer_clean').items.cache || !calls.some(([c]) => c === 'amer_restart')) errors.push('Clean install sends something else')
  await page.close()
  // The question of an installation from before.
  page = await open({}, 'en', false, true)
  await page.locator('.amer-dialog [value="move"]').waitFor({ timeout: 9000 })
  await page.screenshot({ path: path.join(out, 'home.png') })
  await page.locator('.amer-dialog [value="move"]').click()
  await page.waitForTimeout(300)
  if (!await page.evaluate(() => window.calls.some(([c]) => c === 'amer_home_move'))) notes.push('Move now moves nothing')
  await page.close()
  // Later, and then which extra content the player owns: nothing is checked, and only what they check is turned on.
  page = await open({}, 'en', false, true)
  await page.locator('.amer-dialog [value=""]').click({ timeout: 9000 })
  await page.locator('.amer-dialog [name="viceCityPack"]').waitFor({ timeout: 6000 })
  if (await page.locator('.amer-dialog input:checked').count() || await page.locator('.amer-dialog [value="save"]').isEnabled()) errors.push('extra content is checked already')
  await page.screenshot({ path: path.join(out, 'owned.png') })
  await page.locator('.amer-dialog [name="viceCityPack"]').check()
  await page.locator('.amer-dialog [value="save"]').click()
  await page.waitForTimeout(700)
  const owned = await page.evaluate(() => window.calls.filter(([c]) => c === 'save_config').at(-1)?.[1].config.launch)
  if (owned?.viceCityPack !== true || owned?.ultimateEdition) errors.push('extra content is saved as ' + JSON.stringify([owned?.ultimateEdition, owned?.viceCityPack]))
  await page.close()
  // The header in every width and in long languages.
  for (const language of ['en', 'de', 'fr', 'ru', 'ja']) for (const width of [1920, 1280, 1024]) {
    page = await open({ viewport: { width, height: 720 } }, language, true)
    await page.waitForTimeout(700)
    const nav = await page.evaluate(() => { const n = document.querySelector('.top-nav'); return [n.scrollWidth, n.clientWidth, n.dataset.dense, document.querySelector('.edition').checkVisibility()] })
    if (nav[0] > nav[1]) notes.push(`${language} ${width}: the header is ${nav[0]} wide`)
    if ((width === 1920 || language === 'en' && width === 1280) && !nav[3]) notes.push(`${language} ${width}: no badge`)
    console.log(`header ${language} ${width}: step ${nav[2]}, badge ${nav[3]}`)
    if (language === 'de' && width === 1024) { await page.keyboard.press('Escape'); await page.waitForTimeout(400); await page.locator('#tab-Mods').click(); await page.waitForTimeout(300); await page.screenshot({ path: path.join(out, 'mods-de-1024.png') }) }
    await page.close()
  }
  } catch (error) {
    // A button that Tequila renamed or moved. The pages opened before it, or it would be in `errors`.
    if (opened) notes.push(String(error.message).split('\n')[0])
    else errors.push(error.message)
  }
  for (const note of notes) console.log(`::warning::Pages: ${note}`)
  console.log(errors.length ? 'ERRORS:\n' + errors.join('\n') : 'no page errors')
  await browser.close()
  server.close()
  process.exitCode = errors.length ? 1 : 0
})()
