// Draws docs/banner.png, kept as banner.webp: node docs/brand/make-banner.cjs (needs playwright). The three glasses are the editions' own icons.
const { chromium } = require('playwright')
const fs = require('fs')
const path = require('path')
const here = name => path.join(__dirname, name)
const font = fs.readFileSync(here('unbounded-latin.woff2')).toString('base64')
// Each icon has gradients of the same names, so each stands in a picture of its own.
const glass = name => `data:image/svg+xml;base64,${fs.readFileSync(here(name + '.svg')).toString('base64')}`
const editions = [['vodka', 'VODKA', '#e0325a'], ['larp', 'LARP', '#a45bff'], ['tequila', 'TEQUILA', '#3d9bff']]
const html = `<style>
  @font-face { font-family: U; src: url(data:font/woff2;base64,${font}); font-weight: 200 900 }
  * { margin: 0; box-sizing: border-box }
  body { width: 1280px; height: 400px; background: transparent; font-family: U, sans-serif }
  main { position: relative; display: flex; align-items: center; justify-content: space-between; width: 1280px; height: 400px; padding: 0 72px; overflow: hidden; border-radius: 28px;
    background: radial-gradient(520px 420px at 57% 118%, #8d123088, transparent), radial-gradient(520px 420px at 76% 118%, #6a26c988, transparent), radial-gradient(520px 420px at 95% 118%, #0b4fb899, transparent), linear-gradient(#0c0b12, #07070c) }
  h1 { color: #fff; font-size: 124px; font-weight: 800; line-height: 1; letter-spacing: .01em }
  p { margin-top: 18px; color: #b9b6c6; font-size: 21px; font-weight: 400 }
  div.all { display: flex; gap: 34px }
  figure { width: 158px; text-align: center }
  img { display: block; width: 158px; height: 159px; filter: drop-shadow(0 12px 34px var(--c)) }
  figcaption { display: inline-block; margin-top: 22px; padding: 9px 13px 8px; border-radius: 9px; background: color-mix(in srgb, var(--c) 28%, #0b0a10); box-shadow: inset 0 0 0 2px var(--c); color: #fff; font-size: 16px; font-weight: 800; letter-spacing: .05em }
</style><main><div><h1>AMER</h1><p>One launcher, three runners</p></div><div class="all">${editions.map(([name, label, colour]) =>
  `<figure style="--c:${colour}"><img src="${glass(name)}"><figcaption>${label}</figcaption></figure>`).join('')}</div></main>`
;(async () => {
  const browser = await chromium.launch()
  const page = await browser.newPage({ viewport: { width: 1280, height: 400 }, deviceScaleFactor: 2 })
  await page.setContent(html)
  await page.evaluate(() => document.fonts.ready)
  await page.screenshot({ path: path.join(__dirname, '../banner.png'), omitBackground: true })
  await browser.close()
})()
