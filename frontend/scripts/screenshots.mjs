import { mkdir } from 'node:fs/promises'
import { resolve } from 'node:path'
import { createServer, preview } from 'vite'
import { chromium } from 'playwright'

const option = (name, fallback) => {
  const index = process.argv.indexOf(name)
  return index < 0 ? fallback : process.argv[index + 1]
}
const output = resolve(option('--out', '/tmp/pdfcraft-screenshots'))
const smoke = process.argv.includes('--smoke')
const widths = smoke ? [390, 1440] : [320, 390, 768, 1440]
const languages = smoke ? ['de'] : ['de', 'en']
const themes = smoke ? ['light'] : ['light', 'dark']
const routes = ['', 'invoice', 'credit-note', 'offer', 'order', 'delivery-note', 'letter', 'sender', 'documents', 'contacts', 'articles', 'more', 'viewer', 'data', 'buy', 'documents/screenshot-letter', 'documents/unknown']
const publicPages = [
  ['/', 'landing'],
  ['/zugferd-rechnung-erstellen/', 'zugferd'],
  ['/xrechnung-generator/', 'xrechnung'],
  ['/stornorechnung-gutschrift-e-rechnung/', 'stornorechnung'],
  ['/e-rechnungspflicht/', 'erechnungspflicht'],
  ['/zugferd-xrechnung-pruefen/', 'pruefen'],
  ['/impressum.html', 'impressum'],
  ['/datenschutz.html', 'datenschutz'],
  ['/agb.html', 'agb'],
  ['/widerruf.html', 'widerruf'],
  ['/vertrag-widerrufen/', 'vertrag-widerrufen'],
  ['/en/withdraw/', 'withdraw'],
  ['/api/', 'api'],
  ['/handbuch/', 'handbuch'],
  ['/handbuch/umsatzsteuer/', 'handbuch-umsatzsteuer'],
  ['/en/manual/', 'manual'],
  ['/en/manual/vat/', 'manual-vat'],
]

const stampImage =
  'iVBORw0KGgoAAAANSUhEUgAAAJQAAABQCAIAAABwJ8shAAAA50lEQVR42u3asRHDIBBFwatBNagJlaJA/edqAFUAQ4BgjlnPpX7B38w4zuN2SS9MAM8txXufq3al49P4us7YDjx4RoenAw+eseDpwNOBtz2eQbN04MEzOjwdePCMBU8Hng48eEaHpwMPnh+mvSoYHZ4OPHjGgqcDTwcePKPD04EHD152PIN6VTA6PB148IwOTweeDjx4RoenAw+esfxvU8ergg48eEaHpwMPHjx4RoenAw+eseDpzMEzqFcFo8PTgQfP6PB04OnAg2d0eDrw4BnL/zZ1vCrowINndHg6P+C5dAcPnltxH7OysiatHul+AAAAAElFTkSuQmCC'

const archive = [
  {
    id: 'screenshot-invoice',
    kind: 'invoice',
    number: '2026-001',
    date: '2026-11-01',
    recipient: 'Beispielkunde GmbH',
    total: 226,
    issuedAt: '2026-11-01T10:00:00.000Z',
    invoice: {
      number: '2026-001',
      date: '2026-11-01',
      recipient: { name: 'Beispielkunde GmbH', address: 'Beispielstraße 1', city: '10115 Berlin' },
      items: [{ description: 'Beratung', quantity: 2, unit: 'h', price: 95, taxRate: 19 }],
    },
  },
  {
    id: 'screenshot-offer',
    kind: 'offer',
    number: 'AN-2026-001',
    date: '2026-11-02',
    recipient: 'Beispielkunde GmbH',
    total: 119,
    issuedAt: '2026-11-02T10:00:00.000Z',
    doc: {
      number: 'AN-2026-001',
      date: '2026-11-02',
      recipient: { name: 'Beispielkunde GmbH', address: 'Beispielstraße 1', city: '10115 Berlin' },
      items: [{ description: 'Konzept', quantity: 1, unit: 'h', price: 100, taxRate: 19 }],
    },
  },
  {
    id: 'screenshot-letter',
    kind: 'letter',
    number: 'BR-2026-001',
    date: '2026-11-03',
    recipient: 'Beispielkunde GmbH',
    total: null,
    issuedAt: '2026-11-03T10:00:00.000Z',
    doc: {
      number: 'BR-2026-001',
      date: '2026-11-03',
      recipient: { name: 'Beispielkunde GmbH', address: 'Beispielstraße 1', city: '10115 Berlin' },
      items: [],
    },
    stamp: { voucherId: 'A0123456789', productName: 'Kompaktbrief', priceCents: 180, base64: stampImage },
  },
]

const pdf = (text = 'PDFCraft screenshot') => {
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>',
    '<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
  ]
  const stream = `BT /F1 16 Tf 48 790 Td (${text}) Tj ET`
  objects.push(`<< /Length ${new TextEncoder().encode(stream).length} >>\nstream\n${stream}\nendstream`)
  let document = '%PDF-1.4\n'
  const offsets = [0]
  for (const [index, object] of objects.entries()) {
    offsets.push(new TextEncoder().encode(document).length)
    document += `${index + 1} 0 obj\n${object}\nendobj\n`
  }
  const xref = new TextEncoder().encode(document).length
  document += `xref\n0 ${offsets.length}\n0000000000 65535 f \n`
  document += offsets.slice(1).map((offset) => `${String(offset).padStart(10, '0')} 00000 n \n`).join('')
  document += `trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF`
  return document
}

const mockFetch = `
  const originalFetch = window.fetch.bind(window);
  window.fetch = async (input, init) => {
    const url = new URL(typeof input === 'string' ? input : input.url, location.href);
    if (!url.pathname.includes('/v1/')) return originalFetch(input, init);
    if (url.pathname.endsWith('/v1/checkout/offers')) return new Response(JSON.stringify({
      enabled: true, currency: 'EUR', offers: [{ plan: 'starter', days: 31, amount: '2.90', limitPerMinute: 30 }]
    }), { headers: { 'Content-Type': 'application/json' } });
    if (url.pathname.endsWith('/v1/free-token')) return new Response(JSON.stringify({
      token: 'pf_screenshot_example', expiresAt: Math.floor(Date.now() / 1000) + 3600
    }), { headers: { 'Content-Type': 'application/json' } });
    if (url.pathname.endsWith('/v1/token')) return new Response(JSON.stringify({
      kind: 'free', id: 'screenshot', plan: 'free', limitPerMinute: 5, bulkMax: 5, expiresAt: null, subscription: false
    }), { headers: { 'Content-Type': 'application/json' } });
    if (url.pathname.endsWith('/v1/checkout')) return new Response(JSON.stringify({
      checkoutUrl: location.href, order: 'screenshot-order'
    }), { headers: { 'Content-Type': 'application/json' } });
    if (url.pathname.endsWith('/v1/postage/products')) return new Response(JSON.stringify({
      products: [], sandbox: false, loginRequired: true
    }), { headers: { 'Content-Type': 'application/json' } });
    if (url.pathname.includes('/v1/invoices') || url.pathname.includes('/v1/documents')) {
      return new Response(${JSON.stringify(pdf())}, { headers: { 'Content-Type': 'application/pdf' } });
    }
    return new Response('{}', { headers: { 'Content-Type': 'application/json' } });
  };
`

await mkdir(output, { recursive: true })
// --production serves the built `dist/` (run `npm run build` first). The dev server orders and
// tree-shakes CSS differently, so only the built output shows missing or reordered stylesheets.
const production = process.argv.includes('--production')
const serverOptions = { host: '127.0.0.1', port: 0, strictPort: false }
const server = production
  ? await preview({ preview: serverOptions })
  : await createServer({ server: serverOptions, clearScreen: false })
let browser
const pageErrors = []
const watchErrors = (page) => page.on('pageerror', (error) => pageErrors.push(`${page.url()}: ${error.stack || error}`))

try {
  if (!production) await server.listen()
  const address = server.httpServer.address()
  if (!address || typeof address === 'string') throw new Error('Vite did not provide a local HTTP address')
  const baseUrl = `http://127.0.0.1:${address.port}`
  browser = await chromium.launch()

  for (const language of languages) {
    for (const theme of themes) {
      for (const width of widths) {
        const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: theme })
        await context.addInitScript(
          ({ language, theme, archive, mockFetch }) => {
            localStorage.setItem('pdfcraft.lang', language)
            localStorage.setItem('pdfcraft.theme', theme)
            localStorage.setItem('pdfcraft.archive', JSON.stringify(archive))
            localStorage.setItem('pdfcraft.masterData', JSON.stringify({
              masterDataVersion: 1,
              contacts: [{ id: 'screenshot-contact', name: 'Beispielkunde GmbH', address: 'Beispielstraße 1', city: '10115 Berlin', vatId: '', email: '', buyerReference: '' }],
              articles: [{ id: 'screenshot-article', description: 'Beratung', unit: 'h', price: 95, taxRate: 19 }],
            }))
            // oxlint-disable-next-line no-eval -- the mock is passed in as source text and has to run in the page
            ;(0, eval)(mockFetch)
          },
          { language, theme, archive, mockFetch },
        )
        const page = await context.newPage()
        watchErrors(page)
        for (const route of routes) {
          const routeName = route.replace('/', '-') || 'start'
          await page.goto(`${baseUrl}/app/?capture=${language}-${theme}-${width}-${routeName}#/${route}`, { waitUntil: 'networkidle' })
          await page.locator('.app-header').waitFor()
          if (route === 'invoice') {
            const style = await page.locator('.editor-footer-actions .btn').first().evaluate((button) => {
              const computed = getComputedStyle(button)
              return { radius: computed.borderRadius, expected: computed.getPropertyValue('--radius-full').trim() }
            })
            if (!style.expected || style.radius !== style.expected) throw new Error(`Editor base styles missing at ${language}/${theme}/${width}: ${JSON.stringify(style)}`)
          }
          if (route === 'documents/screenshot-letter') {
            // The issued PDF is rendered from the snapshot and the stamp card shows the stored image
            await page.locator('.doc-detail-preview canvas').first().waitFor()
            const stampLoaded = await page.locator('.doc-stamp-image').evaluate((image) => image.complete && image.naturalWidth > 0)
            if (!stampLoaded) throw new Error(`Stamp image missing on the detail page at ${language}/${theme}/${width}`)
          }
          if (route === 'documents/unknown') await page.locator('.ui-empty').waitFor()
          await page.waitForTimeout(100)
          const layout = await page.evaluate(() => {
            const header = document.querySelector('.app-header')
            const nav = document.querySelector('.header-nav')
            return {
              headerHeight: header?.getBoundingClientRect().height ?? 0,
              navOverflow: !!nav && nav.scrollWidth > nav.clientWidth + 1,
              headerOverflow: !!header && header.scrollWidth > header.clientWidth + 1,
              pageOverflow: document.documentElement.scrollWidth > document.documentElement.clientWidth + 1,
              listTop: (document.querySelector('.doc-row')?.getBoundingClientRect().top ?? 0) - (header?.getBoundingClientRect().height ?? 0),
              startBottom: Math.max(0, ...[...document.querySelectorAll('.start-primary, .start-tile')].map((element) => element.getBoundingClientRect().bottom)),
            }
          })
          const maxHeaderHeight = width < 840 ? 64 : 72
          if (layout.navOverflow || layout.headerOverflow || layout.pageOverflow || layout.headerHeight > maxHeaderHeight) {
            throw new Error(`Shell overflow at ${language}/${theme}/${width}/${routeName}: ${JSON.stringify(layout)}`)
          }
          if (route === '' && width < 840 && layout.startBottom > 844 - 64) {
            throw new Error(`Start page document types are below the first screen at ${language}/${theme}/${width}: ${layout.startBottom}px`)
          }
          if (route === 'documents' && width < 840 && layout.listTop > 200) {
            throw new Error(`Document list starts too low at ${language}/${theme}/${width}: ${layout.listTop}px below the top bar`)
          }
          // A height change would clamp the scroll position at the page end and toggle the nav in a loop.
          const heights = await page.evaluate(() => {
            const root = document.documentElement
            const shown = root.scrollHeight
            root.setAttribute('data-nav-hidden', '')
            const hidden = root.scrollHeight
            root.removeAttribute('data-nav-hidden')
            return { shown, hidden }
          })
          if (heights.shown !== heights.hidden) {
            throw new Error(`Hiding the bottom nav changes the page height at ${language}/${theme}/${width}/${routeName}: ${JSON.stringify(heights)}`)
          }
          if (route === 'more') {
            await page.locator('.header-overflow > summary').click()
            const languageWidth = await page.locator('.header-overflow-menu .language-selector').evaluate((element) => element.getBoundingClientRect().width)
            if (languageWidth > 160) throw new Error(`Language selector is too wide at ${width}px: ${languageWidth}px`)
            // "Hilfe und Anleitungen" opens the user manual in the UI language, in the same tab
            const help = await page.locator('.header-overflow-menu a.help-link').evaluate((link) => ({ href: link.getAttribute('href'), target: link.getAttribute('target') }))
            const manual = language === 'en' ? '/en/manual/' : '/handbuch/'
            if (help.href !== manual || help.target) throw new Error(`Help link at ${language}: ${JSON.stringify(help)}`)
            await page.screenshot({ path: resolve(output, `${language}-${theme}-${width}-menu.png`) })
            await page.locator('.header-overflow > summary').click()
          }
          await page.screenshot({ path: resolve(output, `${language}-${theme}-${width}-${routeName}.png`), fullPage: true })
        }
        await context.close()
      }
    }
  }
  for (const theme of themes) {
    for (const width of widths) {
      const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: theme })
      const page = await context.newPage()
      watchErrors(page)
      for (const [path, name] of publicPages) {
        await page.goto(`${baseUrl}${path}`, { waitUntil: 'networkidle' })
        const layout = await page.evaluate(() => ({
          theme: document.documentElement.dataset.theme,
          overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth + 1,
          background: getComputedStyle(document.body).backgroundColor,
          headerHeight: document.querySelector('.site-header-inner')?.getBoundingClientRect().height ?? 0,
        }))
        const expectedBackground = theme === 'dark' ? 'rgb(20, 18, 26)' : 'rgb(253, 248, 255)'
        if (layout.theme !== theme || layout.overflow || layout.headerHeight < 1 || layout.headerHeight > 64 || layout.background !== expectedBackground) {
          throw new Error(`Public page layout/theme failed at ${name}/${theme}/${width}px: ${JSON.stringify(layout)}`)
        }
        await page.screenshot({ path: resolve(output, `${name}-${theme}-${width}.png`), fullPage: true })
      }
      await context.close()
    }
  }
  const overrideContext = await browser.newContext({ viewport: { width: 390, height: 900 }, colorScheme: 'light' })
  await overrideContext.addInitScript(() => localStorage.setItem('pdfcraft.theme', 'dark'))
  const overridePage = await overrideContext.newPage()
  watchErrors(overridePage)
  for (const [path, name] of publicPages) {
    await overridePage.goto(`${baseUrl}${path}`, { waitUntil: 'networkidle' })
    const theme = await overridePage.locator('html').getAttribute('data-theme')
    if (theme !== 'dark') throw new Error(`${name} did not honor the saved dark theme override`)
  }
  await overrideContext.close()
  if (pageErrors.length) throw new Error(`Uncaught page errors:\n${pageErrors.join('\n')}`)
  console.log(`Saved ${languages.length * themes.length * widths.length * (routes.length + 1) + themes.length * widths.length * publicPages.length} screenshots to ${output}`)
} catch (error) {
  if (String(error).includes('Executable doesn’t exist') || String(error).includes('Executable doesn\'t exist')) {
    console.error('Chromium is not installed. Run `npx playwright install chromium` from frontend/.')
  }
  throw error
} finally {
  await browser?.close()
  await server.close()
}
