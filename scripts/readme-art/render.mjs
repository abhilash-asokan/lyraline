// Turn captured LyraLine ANSI output into framed terminal-window PNGs.
// usage: node render.mjs <out.png> <title> <in.ansi> [width-cols]
// Needs Playwright + a local Chrome (uses channel "chrome").
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

const [out, title, input, cols = "100", winBg = "#13111c"] = process.argv.slice(2);
const ansi = readFileSync(input, "utf8").replaceAll("%{", "").replaceAll("%}", "");

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
let html = "", fg = null, bg = null, bold = false, last = 0;
const flush = (t) => {
  if (!t) return;
  const st = [];
  if (fg) st.push(`color:rgb(${fg})`);
  if (bg) st.push(`background:rgb(${bg})`);
  if (bold) st.push("font-weight:700");
  html += st.length ? `<span style="${st.join(";")}">${esc(t)}</span>` : esc(t);
};
for (const m of ansi.matchAll(/\x1b\[([0-9;]*)m/g)) {
  flush(ansi.slice(last, m.index));
  const c = m[1] ? m[1].split(";") : ["0"];
  for (let i = 0; i < c.length; i++) {
    if (c[i] === "0" || c[i] === "") { fg = bg = null; bold = false; }
    else if (c[i] === "1") bold = true;
    else if (c[i] === "2") fg = "120,115,140";
    else if (c[i] === "38") { fg = c.slice(i + 2, i + 5).join(","); i += 4; }
    else if (c[i] === "48") { bg = c.slice(i + 2, i + 5).join(","); i += 4; }
  }
  last = m.index + m[0].length;
}
flush(ansi.slice(last));

const page_html = `<!doctype html><html><head><style>
  body { margin:0; background:transparent; }
  .stage { display:inline-block; padding:36px;
    background: radial-gradient(120% 140% at 0% 0%, #ff79c633 0%, transparent 55%),
                radial-gradient(120% 140% at 100% 100%, #8be9fd2e 0%, transparent 55%), #0b0a12; }
  .win { border-radius:14px; overflow:hidden; background:${winBg};
    box-shadow: 0 0 0 1px #ffffff14, 0 24px 60px #000a, 0 0 80px #ff79c622; }
  .bar { height:34px; display:flex; align-items:center; gap:8px; padding:0 14px;
    background:#1c1929; border-bottom:1px solid #ffffff10; position:relative; }
  .dot { width:12px; height:12px; border-radius:50%; }
  .t { position:absolute; left:0; right:0; text-align:center; color:#8a84a3;
    font: 600 12.5px -apple-system, "SF Pro Text", sans-serif; letter-spacing:.3px; }
  pre { margin:0; padding:18px 22px 22px; color:#f8f8f2; width:${cols}ch;
    font: 15px/1.17 "MesloLGS NF", "JetBrainsMono Nerd Font", monospace; }
</style></head><body><div class="stage"><div class="win">
  <div class="bar"><span class="dot" style="background:#ff5f57"></span><span class="dot" style="background:#febc2e"></span><span class="dot" style="background:#28c840"></span><div class="t">${esc(title)}</div></div>
  <pre>${html}</pre></div></div></body></html>`;

const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 1600, height: 1200 } });
await page.setContent(page_html);
await page.evaluate(() => document.fonts.ready);
await page.locator(".stage").screenshot({ path: out });
await browser.close();
console.log("wrote", out);
