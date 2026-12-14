// Renders the LyraLine wordmark into a two-channel mask PNG:
//   red   = coverage of "Lyra" (Yellowtail, Apache-2.0)
//   green = coverage of "LINE" (Michroma, OFL-1.1)
// LyraLine tints and glows it with the active theme at runtime.
// usage: node scripts/logo/render-logo.mjs assets/logo/wordmark.png
// Needs Playwright + a local Chrome, and network access for Google Fonts.
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
let chromium;
try {
  ({ chromium } = require("playwright"));
} catch {
  ({ chromium } = require("/opt/homebrew/lib/node_modules/playwright"));
}

const out = process.argv[2] ?? "assets/logo/wordmark.png";
const html = `<!doctype html><html><head>
<link href="https://fonts.googleapis.com/css2?family=Yellowtail&family=Michroma&display=block" rel="stylesheet">
<style>
html,body{margin:0;background:#000}
#m{display:inline-flex;align-items:baseline;gap:14px;padding:24px 28px 30px 20px;line-height:1}
.a{font:240px Yellowtail;color:#f00;-webkit-text-stroke:3px #f00}
.b{font:96px Michroma;letter-spacing:22px;color:#0f0;-webkit-text-stroke:7px #0f0}
</style></head><body><div id="m"><span class="a">Lyra</span><span class="b">LINE</span></div></body></html>`;

const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ viewport: { width: 1600, height: 500 }, deviceScaleFactor: 1 });
await page.setContent(html);
await page.evaluate(() => document.fonts.ready);
await page.waitForTimeout(300);
await page.locator("#m").screenshot({ path: out, omitBackground: false });
await browser.close();
console.log("wrote", out);
