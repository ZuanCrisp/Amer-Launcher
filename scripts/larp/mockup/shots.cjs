// Pictures of the real window without Windows: node shots.cjs <dump.json> <out folder> [scale]
const { chromium } = require('playwright')
const fs = require('fs'), http = require('http'), path = require('path')
const [dump, out, scale = '2'] = process.argv.slice(2), ui = path.join(__dirname, '../../../app/ui')
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.woff2': 'font/woff2', '.png': 'image/png' }
const server = http.createServer((req, res) => {
  const name = req.url === '/' ? 'index.html' : req.url.slice(1).split('?')[0]
  let body = name === 'stub.js' ? `window.DUMP=${fs.readFileSync(dump)};${fs.readFileSync(path.join(__dirname, 'stub.js'))}` : fs.readFileSync(path.join(ui, path.normalize(name)))
  if (name === 'index.html') body = String(body).replace('<script type="module"', '<script src="stub.js"></script><script type="module"')
  res.writeHead(200, { 'content-type': types[path.extname(name)] ?? 'text/plain' }).end(body)
})
;(async () => {
  fs.mkdirSync(out, { recursive: true })
  await new Promise(ready => server.listen(0, '127.0.0.1', ready))
  const browser = await chromium.launch()
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: Number(scale) })
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()) })
  await page.goto(`http://127.0.0.1:${server.address().port}/`)
  await page.waitForSelector('#nav .nv')
  await page.evaluate(() => document.fonts.ready)
  const shot = async name => { await page.waitForTimeout(420); await page.screenshot({ path: path.join(out, name + '.png') }) }
  const open = name => page.evaluate(name => window.PUSH({ page: name }), name)
  for (const name of ['home', 'graphics', 'display', 'controls', 'overlay', 'experimental', 'prelaunch', 'mods', 'tools', 'achievements', 'saves', 'shader', 'snapshots']) {
    await open(name)
    if (name === 'graphics') await page.hover('[data-row=ray_reconstruction]')
    await shot(name)
    const wide = await page.evaluate(() => { const c = document.querySelector('#canvas'); return c.scrollWidth - c.clientWidth })
    if (wide > 1) errors.push(`${name} is ${wide}px too wide`)
  }
  await open('controls'); await page.click('[data-cmd=layout-on]'); await shot('layout')
  await open('tools'); await page.evaluate(() => { document.querySelector('#canvas').scrollTop = 9999 }); await shot('tools-end')
  await page.click('[data-cmd=clean]'); await page.waitForSelector('.clean-dialog [role=status]', { timeout: 700 }).catch(() => errors.push('Clean install does not show at once')); await page.waitForSelector('#clean-word'); await shot('clean'); await page.click('#clean-cancel')
  await page.evaluate(() => window.PUSH({ page: 'launching', launch: { phase: 'Preparing shaders', fraction: 0.42, message: '1,204 of 2,861 pipelines' } })); await shot('launching')
  await page.evaluate(() => window.PUSH({ launch: null, page: 'setup1' })); await shot('setup1')
  await page.evaluate(() => window.PUSH({ page: 'setup2' })); await shot('setup2')
  await page.evaluate(() => window.PUSH({ page: 'native', native: window.NATIVE })); await shot('native')
  await page.evaluate(() => window.PUSH({ native: { ...window.NATIVE, phase: 'fresh', running: false, stages: window.DUMP.native.stages, action: { do: 'nativeStart', label: 'Prepare to play' }, packsText: 'Nothing made yet' } })); await shot('native-start')
  await page.evaluate(() => window.PUSH({ page: 'home', smartOffer: true, native: null })); await page.waitForSelector('dialog[open]'); await shot('smart')
  // The question of an installation with its shaders in Local.
  await page.addInitScript(() => { window.DUMP_SHADER = { portable: false, custom: false, size: '3.2 GB', dir: 'C:\\Users\\Player\\AppData\\Local\\larp-more-better\\cache-v07' } })
  await page.reload(); await page.waitForSelector('#nav .nv')
  await page.evaluate(() => window.PUSH({ page: 'home', shader: { ...window.DUMP.state.shader, ...window.DUMP_SHADER } }))
  await page.waitForSelector('dialog[open]', { timeout: 9000 }); await shot('home-folder')
  await browser.close(); server.close()
  console.log(errors.length ? 'PROBLEMS\n' + [...new Set(errors)].join('\n') : 'no page errors')
  process.exitCode = errors.length ? 1 : 0
})()
