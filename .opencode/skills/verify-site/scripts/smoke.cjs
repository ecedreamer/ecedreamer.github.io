#!/usr/bin/env node
/*
 * Smoke test for the built portfolio site. Run against a local static server that
 * serves the generated output directory (see SKILL.md):
 *
 *   NODE_PATH=/tmp/opencode-pw/node_modules node smoke.cjs http://localhost:8080
 *
 * Requires `playwright-core` (in NODE_PATH or local node_modules). Chromium is taken from
 * CHROMIUM_PATH, a cached Playwright headless shell, or system Chrome.
 * Exits 0 when every check passes, 1 otherwise.
 */
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')

let chromium
try {
  ;({ chromium } = require('playwright-core'))
} catch {
  console.error('playwright-core not found. Install it into a temp dir and pass NODE_PATH (see SKILL.md).')
  process.exit(2)
}

const BASE = (process.argv[2] || process.env.BASE_URL || 'http://localhost:8080').replace(/\/$/, '')
const failures = []
const passes = []
function check(ok, label, detail = '') {
  if (ok) passes.push(label)
  else failures.push(detail ? `${label} — ${detail}` : label)
}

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

async function waitForApp(page, selector) {
  await page.waitForSelector(selector, { timeout: 20000 })
  await page.waitForTimeout(400)
  // If the post contains Mermaid blocks, wait until they are rendered or errored.
  const blocks = await page.evaluate(() => document.querySelectorAll('.post-body pre > code.language-mermaid, .post-body div.mermaid').length)
  if (blocks > 0) {
    await page
      .waitForFunction(() => {
        const boxes = [...document.querySelectorAll('.post-body div.mermaid')]
        return boxes.length > 0 && boxes.every((b) => b.classList.contains('is-rendered') || b.classList.contains('is-error'))
      }, { timeout: 25000 })
      .catch(() => {})
    await page.waitForTimeout(400)
  }
}

async function main() {
  const exe = findChromium()
  const browser = await chromium.launch(exe ? { executablePath: exe } : {})
  const viewports = [
    ['desktop', { width: 1440, height: 900 }],
    ['mobile', { width: 390, height: 844 }],
  ]

  // Discover real routes from the writings index (desktop first pass).
  let postRoutes = []
  {
    const ctx = await browser.newContext({ viewport: viewports[0][1] })
    const page = await ctx.newPage()
    const resp = await page.goto(BASE + '/writings', { waitUntil: 'networkidle' })
    await waitForApp(page, '.post-list')
    check(resp.status() === 200, 'GET /writings is 200', `got ${resp.status()}`)
    postRoutes = await page.evaluate(() => [...document.querySelectorAll('.post-row')].map((a) => a.getAttribute('href').split('#')[0]))
    await ctx.close()
  }
  if (!postRoutes.length) failures.push('no posts found in /writings list')

  const routes = [
    { path: '/', selector: '.hero-title', status: 200 },
    { path: '/experience', selector: '.company', status: 200, min: ['.company', 6] },
    { path: '/writings', selector: '.post-list', status: 200 },
    ...postRoutes.map((p) => ({ path: p, selector: '.post-title', status: 200 })),
    { path: '/does-not-exist', selector: '.notfound-title', status: 404 },
  ]

  for (const [vpName, viewport] of viewports) {
    const ctx = await browser.newContext({ viewport })
    for (const route of routes) {
      const page = await ctx.newPage()
      const errors = []
      page.on('pageerror', (e) => errors.push('pageerror: ' + String(e)))
      page.on('console', (m) => {
        if (m.type() !== 'error' && m.type() !== 'warning') return
        const text = `${m.type()}: ${m.text()}`
        // A 404 document response logs a console 404 in Chromium; expected on 404 routes only.
        if (route.status === 404 && /status of 404/.test(m.text())) return
        errors.push(text)
      })
      const tag = `[${vpName}] ${route.path}`
      let resp
      try {
        resp = await page.goto(BASE + route.path, { waitUntil: 'networkidle', timeout: 30000 })
        await waitForApp(page, route.selector)
      } catch (e) {
        failures.push(`${tag} did not load/render: ${String(e.message || e).slice(0, 120)}`)
        await page.close()
        continue
      }
      check(resp.status() === route.status, `${tag} HTTP ${route.status}`, `got ${resp.status()}`)
      const info = await page.evaluate(() => {
        const boxes = [...document.querySelectorAll('.post-body div.mermaid')]
        const imgs = [...document.querySelectorAll('.post-body img')]
        return {
          title: document.title,
          canonical: document.querySelector('link[rel="canonical"]')?.getAttribute('href') || '',
          robots: document.querySelector('meta[name="robots"]')?.getAttribute('content') || '',
          sw: document.documentElement.scrollWidth,
          iw: innerWidth,
          companies: document.querySelectorAll('.company').length,
          diagrams: boxes.filter((b) => b.classList.contains('is-rendered') && b.querySelector('svg')).length,
          diagramErrors: boxes.filter((b) => b.classList.contains('is-error')).length,
          mermaidCodeLeft: document.querySelectorAll('.post-body pre > code.language-mermaid').length,
          brokenImages: imgs.filter((i) => !(i.complete && i.naturalWidth > 0)).map((i) => i.getAttribute('src')),
        }
      })
      if (route.status === 200) {
        check(info.title.length > 0, `${tag} has a title`)
        check(info.canonical.length > 0, `${tag} has a canonical link`)
        check(info.sw <= info.iw + 1, `${tag} has no horizontal overflow`, `scrollWidth ${info.sw} > ${info.iw}`)
        check(info.diagramErrors === 0 && info.mermaidCodeLeft === 0, `${tag} Mermaid blocks rendered without errors`, `${info.diagramErrors} errors, ${info.mermaidCodeLeft} raw blocks`)
        if (info.diagrams > 0) check(info.diagrams > 0, `${tag} rendered ${info.diagrams} diagram(s)`)
        check(info.brokenImages.length === 0, `${tag} images loaded`, info.brokenImages.join(', '))
        if (route.min) check(info.companies >= route.min[1], `${tag} has at least ${route.min[1]} ${route.min[0]}`, `found ${info.companies}`)
      } else {
        check(info.robots.includes('noindex'), `${tag} is noindex`, info.robots || 'no robots meta')
        check(info.sw <= info.iw + 1, `${tag} has no horizontal overflow`, `scrollWidth ${info.sw} > ${info.iw}`)
      }
      check(errors.length === 0, `${tag} has no console errors`, errors.slice(0, 3).join(' | ').slice(0, 240))
      await page.close()
    }
    await ctx.close()
  }
  await browser.close()

  console.log(`PASS ${passes.length}  FAIL ${failures.length}`)
  if (failures.length) {
    console.log('\nFailures:')
    for (const f of failures) console.log('  ✗ ' + f)
    process.exit(1)
  }
  console.log('All smoke checks passed.')
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
