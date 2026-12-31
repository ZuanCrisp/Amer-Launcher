// Draws Amer Tequila's pictures: the evening bay of Amer's launcher in blue, the wine glass and the wordmark.
//
//   node scripts/tequila/brand/make-art.cjs      writes app/ui/assets/*.jpg|png and app/src-tauri/icons/icon.ico
//
// The bay is Amer's own scene (branch vodka, launcher/src/scene.ts); the glass is scripts/amer/brand/icon.svg there.
// Needs playwright (npm i -g playwright && npx playwright install chromium).
const { chromium } = require('playwright')
const fs = require('fs')
const path = require('path')

const root = path.resolve(__dirname, '../../..')
const assets = path.join(root, 'app/ui/assets')
const icons = path.join(root, 'app/src-tauri/icons')
const glass = fs.readFileSync(path.join(__dirname, 'icon.svg'), 'utf8')

const C = {
  top: '#040a1c', mid: '#0b2a63', low: '#1f63c9', end: '#6fc3ff', sun: '#d6f0ff', cloud: '#2b62b8',
  town: '#0a1c40', lit: '#ffe0a3', seaFar: '#3f93e6', seaNear: '#07183a', night: '#050c1f', nearer: '#030816',
}
const fronds = 'M0 0C-30 -26 -74 -26 -104 4C-70 -8 -34 -4 0 0M0 0C-22 -44 -62 -62 -96 -50C-58 -42 -26 -22 0 0' +
  'M0 0C-4 -46 18 -78 52 -88C30 -58 14 -30 0 0M0 0C26 -34 66 -40 98 -20C62 -18 28 -10 0 0' +
  'M0 0C34 -8 70 8 84 40C58 14 28 6 0 0M0 0C-26 4 -56 24 -62 56C-44 26 -22 10 0 0'
const palm = (x, y, size, flip = 1) =>
  `<g transform="translate(${x} ${y}) scale(${size * flip} ${size})"><path d="M-6 0C-2 70 -14 150 -34 236H-8C6 150 10 70 6 0Z"/><path d="${fronds}"/></g>`
const towers = [[330, 64, 70], [398, 46, 112], [446, 58, 84], [508, 40, 138], [552, 66, 96], [622, 50, 64], [676, 74, 46]]
const shore = 352
const windows = towers.filter(([, , h]) => h > 60).flatMap(([x, , h]) => [0, 1, 2, 3, 4, 5].filter(at => (x + at) % 4)
  .map(at => `<rect x="${x + 9 + at % 3 * 13}" y="${shore - h + 12 + Math.floor(at / 3) * 16}" width="5" height="7"/>`)).join('')
const glints = [250, 190, 220, 130, 160, 84, 60]
  .map((w, at) => `<rect x="${560 - w / 2 + at % 2 * 16}" y="${shore + 10 + at * 15}" width="${w}" height="5" rx="2.5"/>`).join('')
const stars = Array.from({ length: 70 }, (_, i) => `<circle cx="${(i * 211) % 1300 - 130}" cy="${(i * 97) % 190 - 60}" r="${0.5 + i % 3 * 0.35}" opacity="${0.25 + i % 4 * 0.15}"/>`).join('')

const bay = (box, sun = true) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}" preserveAspectRatio="xMidYMax slice">
  <defs>
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.top}"/><stop offset=".46" stop-color="${C.mid}"/><stop offset=".8" stop-color="${C.low}"/><stop offset="1" stop-color="${C.end}"/></linearGradient>
    <linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.seaFar}"/><stop offset="1" stop-color="${C.seaNear}"/></linearGradient>
    <radialGradient id="halo"><stop offset="0" stop-color="#8fd0ff" stop-opacity=".75"/><stop offset="1" stop-color="#8fd0ff" stop-opacity="0"/></radialGradient>
    <linearGradient id="disc" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f2fbff"/><stop offset="1" stop-color="#8accff"/></linearGradient>
  </defs>
  <rect x="-900" y="-200" width="2840" height="552" fill="url(#sky)"/>
  <g fill="#e6f4ff">${stars}</g>
  ${sun ? `<circle cx="560" cy="290" r="300" fill="url(#halo)"/><circle cx="560" cy="290" r="126" fill="url(#disc)"/>` : ''}
  <path fill="${C.cloud}" opacity=".5" d="M0 118C120 96 210 128 340 112C300 134 160 146 0 142ZM700 84C820 64 930 92 1040 78V104C940 112 820 108 700 84ZM120 196C220 184 300 202 392 194C330 212 210 214 120 196Z"/>
  <g fill="${C.town}">${towers.map(([x, w, h]) => `<rect x="${x}" y="${shore - h}" width="${w}" height="${h}"/>`).join('')}
    <path d="M-900 352V326C-600 306 -300 330 0 318C110 300 210 322 330 330V352ZM750 352V326C850 306 950 320 1040 304C1300 322 1600 300 1940 326V352Z"/></g>
  <g fill="${C.lit}">${windows}</g>
  <rect fill="url(#sea)" x="-900" y="${shore}" width="2840" height="320"/>
  <g fill="#e2f4ff" opacity=".55">${glints}</g>
  <g fill="${C.night}">${palm(118, 168, 1.22)}${palm(938, 136, 1.35, -1)}${palm(-70, 210, 1)}${palm(1120, 190, 1.2)}</g><g fill="${C.nearer}">${palm(1006, 238, 0.95, -1)}</g>
</svg>`

const font = fs.readFileSync(path.join(__dirname, 'unbounded-latin.woff2')).toString('base64')
const wordmark = `<style>@font-face{font-family:U;src:url(data:font/woff2;base64,${font});font-weight:200 900}
  .w{display:flex;align-items:center;gap:26px;width:1120px;height:300px;box-sizing:border-box;padding:0 10px}
  .w svg{width:236px;height:238px;flex:none;filter:drop-shadow(0 10px 26px rgb(0 20 70 / .55))}
  b{font:800 158px/1 U,sans-serif;letter-spacing:.01em;background:linear-gradient(#fff 24%,#cfe8ff 48%,#5aa9ff 82%);-webkit-background-clip:text;color:transparent;filter:drop-shadow(0 6px 18px rgb(0 20 70 / .6))}
  i{align-self:flex-start;margin:44px 0 0 -4px;font:800 30px/1 U,sans-serif;font-style:normal;letter-spacing:.06em;color:#eaf6ff;padding:13px 16px 12px;border-radius:13px;background:#0f3c86;box-shadow:inset 0 0 0 3px #3d9bff}</style>
  <div class="w">${glass}<div style="display:flex;flex-direction:column;align-items:flex-start;gap:16px"><b>AMER</b><i style="margin:0;align-self:flex-start">TEQUILA</i></div></div>`

;(async () => {
  fs.mkdirSync(assets, { recursive: true })
  fs.mkdirSync(icons, { recursive: true })
  const browser = await chromium.launch()
  const shot = async (html, width, height, options) => {
    const page = await browser.newPage({ viewport: { width, height } })
    await page.setContent(`<style>*{margin:0}html,body{background:transparent;overflow:hidden}svg{display:block}</style>${html}`)
    await page.evaluate(() => document.fonts.ready)
    await page.waitForTimeout(200)
    const image = await page.screenshot(options)
    await page.close()
    return image
  }
  const full = (box, sun) => `<style>body>svg{width:100vw;height:100vh}</style>${bay(box, sun)}`
  fs.writeFileSync(path.join(assets, 'cinema-stage.jpg'), await shot(full('0 -60 1040 585'), 1600, 900, { type: 'jpeg', quality: 88 }))
  fs.writeFileSync(path.join(assets, 'hero-banner.jpg'), await shot(full('0 120 1040 341'), 1280, 420, { type: 'jpeg', quality: 88 }))
  fs.writeFileSync(path.join(assets, 'amer-logo.png'), await shot(wordmark, 1120, 300, { omitBackground: true, clip: { x: 0, y: 0, width: 960, height: 300 } }))
  const sizes = [16, 24, 32, 48, 64, 128, 256]
  const png = []
  for (const size of sizes) png.push(await shot(`<style>svg{width:${size}px;height:${size}px}</style>${glass}`, size, size, { omitBackground: true }))
  await browser.close()
  // ICO: a 6-byte header, one 16-byte entry per size, then the PNG files.
  const head = Buffer.alloc(6 + 16 * sizes.length)
  head.writeUInt16LE(1, 2)
  head.writeUInt16LE(sizes.length, 4)
  let offset = head.length
  sizes.forEach((size, i) => {
    const at = 6 + 16 * i
    head[at] = head[at + 1] = size % 256
    head.writeUInt16LE(1, at + 4)
    head.writeUInt16LE(32, at + 6)
    head.writeUInt32LE(png[i].length, at + 8)
    head.writeUInt32LE(offset, at + 12)
    offset += png[i].length
  })
  fs.writeFileSync(path.join(icons, 'icon.ico'), Buffer.concat([head, ...png]))
  fs.writeFileSync(path.join(icons, 'icon.png'), png.at(-1)) // only a build on Linux asks for it
  fs.copyFileSync(path.join(__dirname, 'icon.svg'), path.join(assets, 'amer-icon.svg'))
})()
