// Renders icon.svg to the launcher's icons: node make-icons.cjs <launcher/src-tauri/icons>
// Needs playwright (npm i -g playwright && npx playwright install chromium).
const { chromium } = require('playwright')
const fs = require('fs')
const path = require('path')
;(async () => {
  const out = process.argv[2]
  if (!out) throw new Error('usage: node make-icons.cjs <launcher/src-tauri/icons>')
  const svg = fs.readFileSync(path.join(__dirname, 'icon.svg'), 'utf8')
  const browser = await chromium.launch()
  const sizes = [16, 24, 32, 48, 64, 128, 256]
  const png = []
  for (const size of sizes) {
    const page = await browser.newPage({ viewport: { width: size, height: size } })
    await page.setContent(`<style>*{margin:0}svg{display:block;width:${size}px;height:${size}px}</style>` + svg)
    png.push(await page.screenshot({ omitBackground: true }))
    await page.close()
  }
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
  fs.writeFileSync(path.join(out, 'icon.ico'), Buffer.concat([head, ...png]))
  fs.writeFileSync(path.join(out, 'icon.png'), png.at(-1))
})()
