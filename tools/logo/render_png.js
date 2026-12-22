// PNG files from the SVG files of make_logo.py. Run: node tools/logo/render_png.js <out>
'use strict';
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const OUT = process.argv[2];
if (!OUT) { console.error('usage: render_png.js <out>'); process.exit(1); }
const FILES = [
  ['apple-touch-icon.png', 'apple-touch-icon.svg', 180], // iOS rounds the corners itself
  ['icon-192.png', 'icon.svg', 192],
  ['icon-512.png', 'icon.svg', 512],
  ['icon-maskable-512.png', 'icon-maskable.svg', 512],
];

(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    for (const [png, svg, size] of FILES) {
      const source = fs.readFileSync(path.join(OUT, svg)).toString('base64');
      await page.setViewportSize({ width: size, height: size });
      await page.setContent(`<body style="margin:0"><img width="${size}" height="${size}" style="display:block" ` +
        `src="data:image/svg+xml;base64,${source}">`);
      await page.evaluate(() => document.images[0].decode());
      await page.screenshot({ path: path.join(OUT, png), omitBackground: true });
      console.log('wrote', png);
    }
  } finally {
    await browser.close();
  }
})().catch((e) => { console.error(e.message); process.exit(1); });
