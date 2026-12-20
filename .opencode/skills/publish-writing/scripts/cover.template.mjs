// Cover illustration template for a writings post (1200×630 PNG, editorial site style).
//
// How to use:
//   1. Copy this file into a directory where `playwright-core` is installed (the verify-site
//      skill shows how to install it into a temp folder). Run it from that directory:
//        node cover.mjs
//   2. Fonts are read from the repo's public/fonts/ folder via file paths, so no dev server is
//      needed. If your repo lives elsewhere set REPO_ROOT below (or pass it as env REPO_ROOT).
//   3. Edit CONFIG (output path, kicker, title lines, footer text), run, then open the PNG to
//      check it before committing it under public/writings/<slug>/cover.png.
//
// Keep the look consistent: paper #f4f1ea, ink #1b1a17, rust #a9431f, Newsreader serif title
// (italic rust accents for the "AI"/year highlight), DN monogram + name + role top-left,
// kicker top-right, mono uppercase footer between hairlines.

import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { chromium } from 'playwright-core'

// ── CONFIG ──────────────────────────────────────────────────────────────────
const REPO_ROOT = process.env.REPO_ROOT || '/Users/dni_mac/MyWorks/dipak_static_site'
const CONFIG = {
  out: `${REPO_ROOT}/public/writings/<slug>/cover.png`,
  kicker: 'Essay &nbsp;·&nbsp; December 2026',
  // Use <br/> for line breaks; wrap accents in <em>…</em> (italic rust) or <span class="accent">…</span>.
  titleHtml: `The Modern Way of<br/>
    Designing &amp; Developing<br/>
    Software in <span class="accent">2026/2027</span><br/>
    Using <em>AI</em>`,
  footerLeft: 'Design · Context · Verification · Security',
  footerRight: 'dipakniroula.com.np',
}
// ─────────────────────────────────────────────────────────────────────────────

function findChromium() {
  if (process.env.CHROMIUM_PATH) return process.env.CHROMIUM_PATH
  const base = path.join(os.homedir(), 'Library/Caches/ms-playwright')
  try {
    for (const dir of fs.readdirSync(base).filter((n) => n.startsWith('chromium_headless_shell-')).sort().reverse()) {
      const candidate = path.join(base, dir, 'chrome-headless-shell-mac-arm64', 'chrome-headless-shell')
      if (fs.existsSync(candidate)) return candidate
    }
  } catch {}
  for (const candidate of [
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ]) {
    if (fs.existsSync(candidate)) return candidate
  }
  return undefined
}

function fontData(name) {
  const file = path.join(REPO_ROOT, 'public/fonts', name)
  return `data:font/woff2;base64,${fs.readFileSync(file).toString('base64')}`
}

const html = `<!doctype html><html><head><style>
@font-face { font-family: 'Newsreader'; font-style: normal; font-weight: 200 800; src: url('${fontData('newsreader-latin-opsz-normal.woff2')}') format('woff2-variations'); }
@font-face { font-family: 'Newsreader'; font-style: italic; font-weight: 200 800; src: url('${fontData('newsreader-latin-opsz-italic.woff2')}') format('woff2-variations'); }
@font-face { font-family: 'Inter'; font-style: normal; font-weight: 100 900; src: url('${fontData('inter-latin-wght-normal.woff2')}') format('woff2-variations'); }
@font-face { font-family: 'JBMono'; font-style: normal; font-weight: 100 800; src: url('${fontData('jetbrains-mono-latin-wght-normal.woff2')}') format('woff2-variations'); }
* { box-sizing: border-box; margin: 0; padding: 0; }
body { width: 1200px; height: 630px; background: #f4f1ea; color: #1b1a17; font-family: 'Inter', sans-serif; overflow: hidden; }
.card { width: 1200px; height: 630px; padding: 52px 80px 44px; display: flex; flex-direction: column; justify-content: space-between; }
.top { display: flex; align-items: center; justify-content: space-between; }
.brand { display: flex; align-items: center; gap: 15px; }
.mark { width: 48px; height: 48px; border-radius: 5px; background: #1b1a17; color: #f4f1ea; display: grid; place-items: center; font-family: 'Newsreader', serif; font-style: italic; font-size: 22px; font-weight: 470; letter-spacing: -0.02em; }
.brand-copy { display: flex; flex-direction: column; gap: 6px; }
.brand-name { font-family: 'Newsreader', serif; font-size: 25px; font-weight: 530; letter-spacing: -0.015em; line-height: 1; }
.brand-role { font-family: 'JBMono', monospace; font-size: 10.5px; font-weight: 500; letter-spacing: 0.17em; text-transform: uppercase; color: #6b665c; line-height: 1; }
.kicker { font-family: 'JBMono', monospace; font-size: 12px; font-weight: 500; letter-spacing: 0.15em; text-transform: uppercase; color: #6b665c; }
h1 { font-family: 'Newsreader', serif; font-size: 84px; line-height: 0.98; font-weight: 440; letter-spacing: -0.036em; margin-left: -4px; }
h1 em { font-style: italic; color: #a9431f; font-weight: 390; }
h1 .accent { color: #a9431f; }
.bottom { display: flex; align-items: center; justify-content: space-between; padding-top: 16px; border-top: 1px solid #b3ac9b; font-family: 'JBMono', monospace; font-size: 12px; font-weight: 500; letter-spacing: 0.14em; text-transform: uppercase; color: #35322c; }
.bottom .dot { color: #a9431f; }
</style></head><body>
<div class="card">
  <div class="top">
    <div class="brand">
      <div class="mark">DN</div>
      <div class="brand-copy"><div class="brand-name">Dipak Niroula<span style="color:#a9431f">.</span></div><div class="brand-role">Software Engineer</div></div>
    </div>
    <div class="kicker">${CONFIG.kicker}</div>
  </div>
  <h1>${CONFIG.titleHtml}</h1>
  <div class="bottom">
    <span><span class="dot">●</span>&nbsp; ${CONFIG.footerLeft}</span>
    <span>${CONFIG.footerRight}</span>
  </div>
</div>
</body></html>`

const exe = findChromium()
const browser = await chromium.launch(exe ? { executablePath: exe } : {})
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 })
await page.setContent(html, { waitUntil: 'load' })
await page.evaluate(() => document.fonts.ready)
await page.waitForTimeout(300)
fs.mkdirSync(path.dirname(CONFIG.out), { recursive: true })
await page.screenshot({ path: CONFIG.out, type: 'png' })
await browser.close()
console.log(`cover written: ${CONFIG.out}`)
