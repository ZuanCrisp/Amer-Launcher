// Screenshots of the real launcher UI without Windows: mockups before a change, and a check after one.
//
//   cd <dir>/launcher && pnpm exec vite build --outDir /tmp/ui --emptyOutDir
//   node scripts/amer/mockup/shots.cjs /tmp/ui <output folder>
//
// The backend is faked: boot.json is what it sends at start (a made-up PC). It also lists every text that
// still says VODKA or Arak. Expected: the badge VODKA, "VODKA core" and its path, nothing else.
// Needs playwright (npm i -g playwright && npx playwright install chromium).
const { chromium } = require('playwright')
const fs = require('fs')
const http = require('http')
const path = require('path')

const [dist, out] = process.argv.slice(2)
if (!dist || !out) throw new Error('usage: node shots.cjs <built ui folder> <output folder>')
const boot = JSON.parse(fs.readFileSync(path.join(__dirname, 'boot.json'), 'utf8'))
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' }
fs.mkdirSync(out, { recursive: true })

const server = http.createServer((req, res) => {
  const file = path.join(dist, decodeURIComponent(new URL(req.url, 'http://x').pathname))
  const full = fs.existsSync(file) && fs.statSync(file).isDirectory() ? path.join(file, 'index.html') : file
  if (!full.startsWith(path.resolve(dist)) && !full.startsWith(dist) || !fs.existsSync(full)) { res.writeHead(404); return res.end() }
  res.writeHead(200, { 'content-type': types[path.extname(full)] || 'application/octet-stream' })
  fs.createReadStream(full).pipe(res)
})

// Runs in the page: answers the commands the UI sends to the Tauri backend.
function fakeBackend(boot) {
  let next = 0
  let channel = 'stable'
  const release = extra => ({
    channel, prerelease: false,
    currentVersion: boot.appVersion, latestVersion: boot.appVersion, updateAvailable: false, rebuild: false, build: null,
    releaseName: 'Amer v' + boot.appVersion, releaseUrl: '', notes: 'Example notes.', assetUrl: null, assetSize: 1,
    checksumsUrl: null, source: 'GitHub', ...extra,
  })
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback: f => { const id = ++next; window['_' + id] = f; return id },
    unregisterCallback() {},
    convertFileSrc: p => p,
    async invoke(cmd, args) {
      switch (cmd) {
        case 'bootstrap': return boot
        case 'get_update_channel': return channel
        case 'set_update_channel': return channel = args.channel
        case 'hardware_info': return { arch: 'blackwell', gpu: 'NVIDIA GeForce RTX 5060', vendorId: 4318, vramBytes: 8589934592, driverVersion: '621.47' }
        case 'check_update': return channel === 'beta' ? release({ updateAvailable: true, prerelease: true, latestVersion: '1.2.0-beta.1', releaseName: 'Amer [Vodka] v1.2.0 Beta 1' }) : release()
        case 'home_status': return { from: 'C:\\Users\\Player\\AppData\\Roaming\\app.skuza.vodka', to: 'C:\\Users\\Player\\AppData\\Local\\Amer', size: 9400000000 }
        case 'save_config': window.savedLaunch = args.config.launch; return null
        case 'iron_man_buttons': {
          const defaults = { 'pc.ToggleSuit': 'U', 'pc.ToggleFlight': 'O', 'pc.ToggleScanner': 'P', 'pc.ToggleHUD': 'F7', 'pad.ToggleSuit': 'DPadDown+R3', 'pad.ToggleFlight': 'RB+DPadDown', 'pad.ToggleScanner': 'DPadRight+R3', 'pad.ToggleHUD': 'None' }
          return { buttons: { ...defaults }, defaults, last: 'noReactor' }
        }
        case 'iron_man_save': return window.savedButtons = args.buttons
        // As slow as with a large shader cache.
        case 'clean_sizes': await new Promise(done => setTimeout(done, 1500)); return { cache: 9019431321, settings: 42000, mods: 696254464, logs: 36700160, saves: 1156340, backupDir: 'C:\\Users\\Player\\Downloads' }
        case 'current_saves': return { dataDir: '', path: '', slots: 3, newest: 1798009140, label: 'Example save' }
        case 'list_save_backups': return []
        case 'list_mods': return { folders: [{ path: boot.platform.runtimeDir + '\\mods', exists: true, default: true, fromEnv: false }], mods: [], noMods: false, warnings: [], vise: null }
        case 'list_mod_profiles': return { active: 'Default', saved: [], pending: false }
        case 'game_displays': return { displays: [], width: 1920, height: 1080 }
        case 'playtime_seconds': return 45296
        case 'load_settings': return {}
        case 'runtime_status': return { packages: [], auto: null, scanned: true }
        case 'load_bindings': return { source: { path: '', digest: null }, bindings: null, error: null }
        case 'plugin:event|listen': return next++
        case 'plugin:window|is_maximized': return false
        case 'plugin:window|scale_factor': return 1
      }
      if (cmd.startsWith('plugin:') || cmd === 'inspect_game_dir') return null
      return /check|runtime|saves|mods|packages|releases/.test(cmd) ? [] : null
    },
  }
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
}

;(async () => {
  await new Promise(done => server.listen(0, '127.0.0.1', done))
  const url = `http://127.0.0.1:${server.address().port}/`
  const browser = await chromium.launch()
  const options = { viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 }

  const splash = await browser.newPage(options)
  await splash.route('**/assets/*.js', route => route.abort())
  await splash.goto(url)
  await splash.evaluate(() => document.getElementById('boot-splash').classList.add('is-playing'))
  await splash.waitForTimeout(1500)
  await splash.screenshot({ path: path.join(out, 'splash.png') })

  const page = await browser.newPage(options)
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  await page.addInitScript(fakeBackend, boot)
  await page.goto(url)
  await page.waitForTimeout(1500)
  const seen = new Set()
  const shot = async name => {
    await page.waitForTimeout(500)
    await page.screenshot({ path: path.join(out, name + '.png') })
    for (const text of await page.evaluate(() => {
      const found = []
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
      const visible = e => e?.checkVisibility()
      while (walk.nextNode()) if (visible(walk.currentNode.parentElement)) found.push(walk.currentNode.textContent.trim())
      for (const e of document.querySelectorAll('[title],[aria-label]')) if (visible(e)) found.push(e.title, e.getAttribute('aria-label') || '')
      return found.filter(t => /vodka|\barak\b/i.test(t))
    })) if (!seen.has(text)) { seen.add(text); console.log(`${name}: ${text.slice(0, 160)}`) }
  }
  // Vodka Continued asks once whether to change to Native.
  await page.locator('dialog.save-confirm button').first().click({ timeout: 3000 }).catch(() => {})
  await page.waitForTimeout(400)
  await shot('home')
  await page.locator('dialog.save-confirm button').first().click({ timeout: 3000 }).catch(() => {})
  // Then which extra content the player owns, once: nothing is checked, and only what they check is turned on.
  await page.waitForTimeout(500)
  await page.locator('dialog.save-confirm:not(.owned-dialog) button').first().click({ timeout: 1500 }).catch(() => {})
  await page.locator('.owned-dialog').waitFor({ timeout: 6000 })
  if (await page.locator('dialog[open]').count() !== 1) errors.push('two questions at once')
  if (await page.locator('.owned-dialog input:checked').count() || await page.locator('.owned-dialog [value="save"]').isEnabled()) errors.push('extra content is checked already')
  await shot('owned')
  await page.locator('.owned-dialog [name="viceCityPack"]').check()
  await page.locator('.owned-dialog [value="save"]').click()
  await page.waitForTimeout(700)
  const owned = await page.evaluate(() => window.savedLaunch)
  if (owned?.viceCityPack !== true || owned?.ultimateEdition !== false) errors.push('extra content is saved as ' + JSON.stringify([owned?.ultimateEdition, owned?.viceCityPack]))
  await shot('play')
  await page.locator('#tab-Settings').click()
  await shot('settings-graphics')
  for (const tab of ['Display', 'Controls', 'Game', 'Launcher', 'Advanced']) {
    await page.getByRole('tab', { name: tab, exact: true }).click()
    await page.waitForTimeout(400)
    await page.locator('#tab-Settings').click() // to the top of the settings: all pages are one long page
    await shot('settings-' + tab.toLowerCase())
  }
  // Iron Man: its row, its buttons, and one that the game has.
  await page.getByRole('tab', { name: 'Game', exact: true }).click()
  await page.waitForTimeout(400)
  await page.locator('[data-action="iron-man"]').scrollIntoViewIfNeeded()
  await shot('iron-man-row')
  await page.locator('[data-action="iron-man"]').click()
  await page.locator('.iron-dialog').waitFor()
  await shot('iron-man')
  await page.locator('[data-iron="pc.ToggleSuit"]').selectOption('N')
  await page.locator('[data-iron="pad.ToggleSuit"]').selectOption('L3+R3')
  await shot('iron-man-taken')
  await page.locator('[data-iron-save]').click()
  await page.waitForTimeout(300)
  if ((await page.evaluate(() => window.savedButtons))?.['pc.ToggleSuit'] !== 'N') errors.push('the buttons are not saved')
  for (const tab of ['Saves', 'Mods', 'System']) {
    await page.locator('#tab-' + tab).click()
    await shot(tab.toLowerCase())
  }
  // Clean install answers the click at once.
  await page.locator('#clean-start').click()
  await page.locator('.clean-dialog [role="status"]').waitFor({ timeout: 700 }).catch(() => errors.push('Clean install does not show at once'))
  await shot('clean-wait')
  await page.locator('#clean-word').waitFor({ timeout: 5000 })
  await shot('clean')
  await page.locator('#clean-cancel').click()
  await page.locator('#rail-update-btn').click()
  await page.locator('#channel-beta').click()
  await page.waitForTimeout(300)
  await shot('channel')
  await page.keyboard.press('Escape')
  await page.locator('.update-banner-actions .primary').click()
  await shot('update')
  console.log(errors.length ? 'PAGE ERRORS:\n' + errors.join('\n') : 'no page errors')
  await browser.close()
  server.close()
  process.exitCode = errors.length ? 1 : 0
})()
