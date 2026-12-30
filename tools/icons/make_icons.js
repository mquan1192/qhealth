// Draws the PNG icons and the picture for shared links from the favicon.
// Run from the repository root with Playwright installed: node tools/icons/make_icons.js
const { chromium } = require("playwright");
const fs = require("fs");

const svg = fs.readFileSync("web/static/favicon.svg", "utf8");
const src = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const shot = async (name, width, height, body, clear) => {
    await page.setViewportSize({ width, height });
    await page.setContent(`<style>*{margin:0;box-sizing:border-box}body{font-family:"Noto Sans",sans-serif}</style>${body}`);
    await page.waitForLoadState("networkidle");
    await page.screenshot({ path: `web/static/${name}`, omitBackground: clear });
  };
  for (const n of [192, 512]) await shot(`icon-${n}.png`, n, n, `<img src="${src}" width="${n}" height="${n}" style="display:block">`, true);
  // iPhones round the corners themselves and paint transparency black.
  await shot("icon-180.png", 180, 180, `<div style="background:#052F7E;width:180px;height:180px"><img src="${src}" width="180" height="180" style="display:block"></div>`, false);
  await shot("chia-se.png", 1200, 630, `
    <div style="width:1200px;height:630px;background:#f6f4ee;color:#18231f;display:flex;align-items:center;gap:64px;padding:0 90px">
      <img src="${src}" width="280" height="280">
      <div><div style="font-size:104px;font-weight:800;letter-spacing:-3px">QHealth</div>
      <div style="font-size:42px;color:#56625d;line-height:1.4;margin-top:8px">Sổ tay sức khỏe gia đình,<br>mọi điều đều có nguồn</div></div>
    </div>`, false);
  await browser.close();
})();
